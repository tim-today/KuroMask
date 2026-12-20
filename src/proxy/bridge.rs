use crate::config::ProxyConfig;
use crate::proxy::ssh_tunnel::SshTunnelPool;
use anyhow::{anyhow, Context, Result};
use base64::Engine;
use rustls::pki_types::ServerName;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio_rustls::TlsConnector;

/// 纯传输层本地透明认证转发桥（仅绑定 127.0.0.1:<ephemeral_port>）。
/// 严禁任何 TLS MITM，完整保留 Chromium 原生 BoringSSL TLS（JA3/JA4）与 HTTP/2 指纹。
pub struct ProxyBridge {
    addr: SocketAddr,
    shutdown_tx: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
    ssh_pool: Option<Arc<SshTunnelPool>>,
}

impl ProxyBridge {
    pub async fn start(mut upstream: ProxyConfig) -> Result<Self> {
        if !upstream.tls_mitm_forbidden {
            return Err(anyhow!("refusing to start bridge without tls_mitm_forbidden=true"));
        }
        if upstream.enabled && upstream.protocol.eq_ignore_ascii_case("ssh") && upstream.port == 0 {
            upstream.port = 22;
        }
        if upstream.enabled && (upstream.host.trim().is_empty() || upstream.port == 0) {
            return Err(anyhow!("upstream proxy host and port are required"));
        }

        if upstream.protocol.eq_ignore_ascii_case("https") && !upstream.tls_cert_sha256.is_empty() {
            parse_cert_pin(&upstream.tls_cert_sha256)?;
        }
        let ssh_pool = if upstream.enabled && upstream.protocol.eq_ignore_ascii_case("ssh") {
            let pool = Arc::new(SshTunnelPool::new(upstream.clone()));
            pool.connect_check().await?;
            Some(pool)
        } else {
            None
        };

        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .context("bind local loopback proxy bridge")?;
        let addr = listener.local_addr()?;
        let (tx, mut rx) = oneshot::channel::<()>();
        let upstream = Arc::new(upstream);
        let ssh_for_loop = ssh_pool.clone();

        let task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut rx => break,
                    res = listener.accept() => {
                        match res {
                            Ok((stream, _)) => {
                                let up = Arc::clone(&upstream);
                                let sp = ssh_for_loop.clone();
                                tokio::spawn(async move {
                                    let _ = handle_client(stream, up, sp).await;
                                });
                            }
                            Err(_) => break,
                        }
                    }
                }
            }
        });

        Ok(Self {
            addr,
            shutdown_tx: Some(tx),
            task: Some(task),
            ssh_pool,
        })
    }

    pub fn addr_string(&self) -> String {
        self.addr.to_string()
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.task.take() {
            handle.abort();
        }
        if let Some(pool) = self.ssh_pool.take() {
            if let Ok(rt) = tokio::runtime::Handle::try_current() {
                rt.spawn(async move {
                    pool.close().await;
                });
            }
        }
    }
}

impl Drop for ProxyBridge {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn handle_client(
    stream: TcpStream,
    upstream: Arc<ProxyConfig>,
    ssh_pool: Option<Arc<SshTunnelPool>>,
) -> Result<()> {
    let _ = stream.set_nodelay(true);
    let peer_port = stream.peer_addr().map(|a| a.port()).unwrap_or(54321);
    let mut peek = [0u8; 1];
    if stream.peek(&mut peek).await? == 0 {
        return Ok(());
    }
    if peek[0] == 0x05 {
        handle_local_socks5(stream, peer_port, &upstream, ssh_pool.as_deref()).await
    } else {
        handle_local_http(stream, peer_port, &upstream, ssh_pool.as_deref()).await
    }
}

async fn handle_local_socks5(
    mut client: TcpStream,
    peer_port: u16,
    upstream: &ProxyConfig,
    ssh_pool: Option<&SshTunnelPool>,
) -> Result<()> {
    let mut hdr = [0u8; 2];
    client.read_exact(&mut hdr).await?;
    if hdr[0] != 0x05 {
        return Ok(());
    }
    let mut methods = vec![0u8; hdr[1] as usize];
    client.read_exact(&mut methods).await?;
    // 仅绑定 127.0.0.1，本地无密握手
    client.write_all(&[0x05, 0x00]).await?;

    let mut req = [0u8; 4];
    client.read_exact(&mut req).await?;
    if req[0] != 0x05 || req[1] != 0x01 {
        let _ = client
            .write_all(&[0x05, 0x07, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
            .await;
        return Ok(());
    }

    let target_host = match req[3] {
        0x01 => {
            let mut ip = [0u8; 4];
            client.read_exact(&mut ip).await?;
            IpAddr::from(ip).to_string()
        }
        0x03 => {
            let len = client.read_u8().await? as usize;
            let mut domain = vec![0u8; len];
            client.read_exact(&mut domain).await?;
            String::from_utf8_lossy(&domain).to_string()
        }
        0x04 => {
            let mut ip = [0u8; 16];
            client.read_exact(&mut ip).await?;
            IpAddr::from(ip).to_string()
        }
        _ => {
            let _ = client
                .write_all(&[0x05, 0x08, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
                .await;
            return Ok(());
        }
    };
    let target_port = client.read_u16().await?;

    let mut up_stream = match dial_upstream_with_ssh(upstream, ssh_pool, &target_host, target_port, peer_port).await {
        Ok(s) => s,
        Err(_) => {
            let _ = client
                .write_all(&[0x05, 0x05, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
                .await;
            return Ok(());
        }
    };

    client
        .write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0])
        .await?;
    let _ = tokio::io::copy_bidirectional(&mut client, &mut up_stream).await;
    Ok(())
}

async fn handle_local_http(
    client: TcpStream,
    peer_port: u16,
    upstream: &ProxyConfig,
    ssh_pool: Option<&SshTunnelPool>,
) -> Result<()> {
    let mut reader = BufReader::new(client);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).await? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = req_line.split_whitespace().collect();
    if parts.len() < 3 {
        return Ok(());
    }
    let method = parts[0];
    let target = parts[1];

    let mut header_lines = Vec::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).await?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        header_lines.push(line);
    }

    if method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = split_host_port(target, 443)?;
        let mut up_stream = match dial_upstream_with_ssh(upstream, ssh_pool, &host, port, peer_port).await {
            Ok(s) => s,
            Err(_) => {
                let mut c = reader.into_inner();
                let _ = c.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n").await;
                return Ok(());
            }
        };
        let mut c = reader.into_inner();
        c.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .await?;
        let _ = tokio::io::copy_bidirectional(&mut c, &mut up_stream).await;
        return Ok(());
    }

    // 明文 HTTP 请求转发（强制 Connection: close，避免同连接复用到不同 Host）
    let parsed_url = reqwest::Url::parse(target).context("parse plain http proxy target")?;
    let host = parsed_url
        .host_str()
        .ok_or_else(|| anyhow!("missing host"))?
        .to_string();
    let port = parsed_url.port_or_known_default().unwrap_or(80);

    // 关键修复：当上游是 HTTP / HTTPS 代理时，明文 HTTP 请求应直接按标准代理格式转发（GET http://... + Proxy-Authorization），
    // 绝不使用 `CONNECT host:80`（众多商用代理与跨境链路会拦截/拒绝 80 端口 CONNECT，导致浏览器输入 google.com 返回空响应）。
    let use_upstream_http_forward = upstream.enabled
        && (upstream.protocol.eq_ignore_ascii_case("http")
            || upstream.protocol.eq_ignore_ascii_case("https"));

    let (mut up_stream, req_target): (Box<dyn AsyncStream>, String) = if use_upstream_http_forward {
        let s: Box<dyn AsyncStream> = if upstream.protocol.eq_ignore_ascii_case("https") {
            connect_upstream_https_stream(upstream).await?
        } else {
            let tcp = TcpStream::connect((upstream.host.as_str(), upstream.port))
                .await
                .with_context(|| format!("dial http proxy {}:{}", upstream.host, upstream.port))?;
            let _ = tcp.set_nodelay(true);
            Box::new(tcp)
        };
        (s, target.to_string())
    } else {
        let s = dial_upstream_with_ssh(upstream, ssh_pool, &host, port, peer_port).await?;
        let path_q = match parsed_url.query() {
            Some(q) => format!("{}?{}", parsed_url.path(), q),
            None => parsed_url.path().to_string(),
        };
        (s, path_q)
    };

    let mut forward = format!("{} {} HTTP/1.1\r\n", method, req_target);
    for h in header_lines {
        let hl = h.to_ascii_lowercase();
        if hl.starts_with("proxy-connection:")
            || hl.starts_with("proxy-authorization:")
            || hl.starts_with("connection:")
        {
            continue;
        }
        forward.push_str(&h);
    }
    if use_upstream_http_forward && (!upstream.username.is_empty() || !upstream.password.is_empty()) {
        let cred = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", upstream.username, upstream.password).as_bytes());
        forward.push_str(&format!("Proxy-Authorization: Basic {}\r\n", cred));
    }
    forward.push_str("Connection: close\r\n\r\n");
    up_stream.write_all(forward.as_bytes()).await?;
    let buffered = reader.buffer().to_vec();
    if !buffered.is_empty() {
        up_stream.write_all(&buffered).await?;
    }

    let mut client = reader.into_inner();
    let _ = tokio::io::copy_bidirectional(&mut client, &mut up_stream).await;
    Ok(())
}

pub trait AsyncStream: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> AsyncStream for T {}

pub async fn dial_upstream(
    px: &ProxyConfig,
    target_host: &str,
    target_port: u16,
) -> Result<Box<dyn AsyncStream>> {
    dial_upstream_with_ssh(px, None, target_host, target_port, 54321).await
}

async fn dial_upstream_with_ssh(
    px: &ProxyConfig,
    ssh_pool: Option<&SshTunnelPool>,
    target_host: &str,
    target_port: u16,
    originator_port: u16,
) -> Result<Box<dyn AsyncStream>> {
    if !px.enabled || px.protocol.is_empty() || px.protocol.eq_ignore_ascii_case("direct") {
        let s = TcpStream::connect((target_host, target_port)).await?;
        let _ = s.set_nodelay(true);
        return Ok(Box::new(s));
    }

    match px.protocol.to_ascii_lowercase().as_str() {
        "ssh" => {
            if let Some(pool) = ssh_pool {
                pool.open_direct_tcpip(target_host, target_port, originator_port)
                    .await
            } else {
                let pool = SshTunnelPool::new(px.clone());
                pool.open_direct_tcpip(target_host, target_port, originator_port)
                    .await
            }
        }
        "socks5" => {
            let s = dial_upstream_socks5(
                &px.host,
                px.port,
                &px.username,
                &px.password,
                target_host,
                target_port,
            )
            .await?;
            Ok(Box::new(s))
        }
        "http" => {
            let s = dial_upstream_http_connect(
                &px.host,
                px.port,
                &px.username,
                &px.password,
                target_host,
                target_port,
            )
            .await?;
            Ok(Box::new(s))
        }
        "https" => {
            dial_upstream_https_connect(px, target_host, target_port)
            .await
        }
        other => Err(anyhow!("unsupported upstream proxy protocol: {}", other)),
    }
}

async fn dial_upstream_socks5(
    proxy_host: &str,
    proxy_port: u16,
    user: &str,
    pass: &str,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream> {
    let mut conn = TcpStream::connect((proxy_host, proxy_port))
        .await
        .with_context(|| format!("dial socks5 {}:{}", proxy_host, proxy_port))?;
    let _ = conn.set_nodelay(true);

    if !user.is_empty() || !pass.is_empty() {
        conn.write_all(&[0x05, 0x02, 0x00, 0x02]).await?;
    } else {
        conn.write_all(&[0x05, 0x01, 0x00]).await?;
    }
    let mut greeting = [0u8; 2];
    conn.read_exact(&mut greeting).await?;
    if greeting[0] != 0x05 {
        return Err(anyhow!("invalid socks5 version: {}", greeting[0]));
    }
    match greeting[1] {
        0x00 => {}
        0x02 => {
            if user.len() > 255 || pass.len() > 255 {
                return Err(anyhow!("socks5 credentials too long"));
            }
            let mut auth = Vec::with_capacity(3 + user.len() + pass.len());
            auth.push(0x01);
            auth.push(user.len() as u8);
            auth.extend_from_slice(user.as_bytes());
            auth.push(pass.len() as u8);
            auth.extend_from_slice(pass.as_bytes());
            conn.write_all(&auth).await?;
            let mut auth_resp = [0u8; 2];
            conn.read_exact(&mut auth_resp).await?;
            if auth_resp[1] != 0x00 {
                return Err(anyhow!("socks5 authentication rejected"));
            }
        }
        other => return Err(anyhow!("unsupported socks5 auth method 0x{:02x}", other)),
    }

    // 域名优先使用 ATYP=0x03 确保远端 DNS 解析
    let mut req = vec![0x05, 0x01, 0x00];
    if let Ok(ip) = target_host.parse::<IpAddr>() {
        match ip {
            IpAddr::V4(v4) => {
                req.push(0x01);
                req.extend_from_slice(&v4.octets());
            }
            IpAddr::V6(v6) => {
                req.push(0x04);
                req.extend_from_slice(&v6.octets());
            }
        }
    } else {
        if target_host.len() > 255 {
            return Err(anyhow!("target domain exceeds 255 bytes"));
        }
        req.push(0x03);
        req.push(target_host.len() as u8);
        req.extend_from_slice(target_host.as_bytes());
    }
    req.extend_from_slice(&target_port.to_be_bytes());
    conn.write_all(&req).await?;

    let mut rep = [0u8; 4];
    conn.read_exact(&mut rep).await?;
    if rep[0] != 0x05 || rep[1] != 0x00 {
        return Err(anyhow!("socks5 connect failed code 0x{:02x}", rep[1]));
    }
    match rep[3] {
        0x01 => {
            let mut skip = [0u8; 6];
            conn.read_exact(&mut skip).await?;
        }
        0x03 => {
            let l = conn.read_u8().await? as usize;
            let mut skip = vec![0u8; l + 2];
            conn.read_exact(&mut skip).await?;
        }
        0x04 => {
            let mut skip = [0u8; 18];
            conn.read_exact(&mut skip).await?;
        }
        other => return Err(anyhow!("invalid socks5 reply atyp 0x{:02x}", other)),
    }
    Ok(conn)
}

async fn dial_upstream_http_connect(
    proxy_host: &str,
    proxy_port: u16,
    user: &str,
    pass: &str,
    target_host: &str,
    target_port: u16,
) -> Result<TcpStream> {
    let mut conn = TcpStream::connect((proxy_host, proxy_port))
        .await
        .with_context(|| format!("dial http proxy {}:{}", proxy_host, proxy_port))?;
    let _ = conn.set_nodelay(true);
    http_connect_handshake(&mut conn, user, pass, target_host, target_port).await?;
    Ok(conn)
}

#[derive(Debug)]
struct ProxyTunnelTlsVerifier {
    pin: [u8; 32],
    algorithms: rustls::crypto::WebPkiSupportedAlgorithms,
}

fn parse_cert_pin(pin: &str) -> Result<[u8; 32]> {
    let mut sha256 = [0; 32];
    hex::decode_to_slice(pin, &mut sha256)
        .context("Proxy certificate SHA-256 must contain 64 hexadecimal digits")?;
    Ok(sha256)
}

impl rustls::client::danger::ServerCertVerifier for ProxyTunnelTlsVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> std::result::Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        let actual = ring::digest::digest(&ring::digest::SHA256, end_entity.as_ref());
        if actual.as_ref() != self.pin {
            return Err(rustls::Error::General(
                "Proxy certificate changed. Verify through SSH before updating the pin".into(),
            ));
        }
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message, cert, dss,
            &self.algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &rustls::pki_types::CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> std::result::Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message, cert, dss,
            &self.algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

pub(super) async fn connect_upstream_https_stream(px: &ProxyConfig) -> Result<Box<dyn AsyncStream>> {
    let proxy_host = px.host.as_str();
    let proxy_port = px.port;
    let raw = TcpStream::connect((proxy_host, proxy_port))
        .await
        .with_context(|| format!("dial https proxy {}:{}", proxy_host, proxy_port))?;
    let _ = raw.set_nodelay(true);

    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    // A pin authenticates the exact leaf certificate. Without it IPs and DNS names
    // both require a trusted chain and a matching subject alternative name.
    let tls_cfg = if !px.tls_cert_sha256.is_empty() {
        let verifier = ProxyTunnelTlsVerifier {
            pin: parse_cert_pin(&px.tls_cert_sha256)?,
            algorithms: provider.signature_verification_algorithms,
        };
        rustls::ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth()
    } else {
        let mut root_store = rustls::RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        rustls::ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()?
            .with_root_certificates(root_store)
            .with_no_client_auth()
    };
    let connector = TlsConnector::from(Arc::new(tls_cfg));
    let server_name = if let Ok(ip) = proxy_host.parse::<IpAddr>() {
        ServerName::IpAddress(ip.into())
    } else {
        ServerName::try_from(proxy_host.to_string())
            .map_err(|_| anyhow!("invalid https proxy server name"))?
    };
    let tls_stream = connector.connect(server_name, raw).await
        .map_err(|e| anyhow!("HTTPS proxy TLS handshake failed: {e}. For self-signed proxies verify and refresh the SHA-256 pin via SSH."))?;
    Ok(Box::new(tls_stream))
}

async fn dial_upstream_https_connect(
    px: &ProxyConfig,
    target_host: &str,
    target_port: u16,
) -> Result<Box<dyn AsyncStream>> {
    let mut tls_stream = connect_upstream_https_stream(px).await?;
    http_connect_handshake(&mut tls_stream, &px.username, &px.password, target_host, target_port).await?;
    Ok(tls_stream)
}

async fn http_connect_handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    user: &str,
    pass: &str,
    target_host: &str,
    target_port: u16,
) -> Result<()> {
    let target = format!("{}:{}", target_host, target_port);
    let mut req = format!(
        "CONNECT {} HTTP/1.1\r\nHost: {}\r\nProxy-Connection: Keep-Alive\r\n",
        target, target
    );
    if !user.is_empty() || !pass.is_empty() {
        let cred = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", user, pass).as_bytes());
        req.push_str(&format!("Proxy-Authorization: Basic {}\r\n", cred));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).await?;

    let mut buf = Vec::with_capacity(256);
    let mut b = [0u8; 1];
    while buf.len() < 8192 {
        stream.read_exact(&mut b).await?;
        buf.push(b[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let header_str = String::from_utf8_lossy(&buf);
    let first_line = header_str.lines().next().unwrap_or("").trim();
    if !(first_line.contains(" 200 ") || first_line.ends_with(" 200")) {
        return Err(anyhow!("upstream HTTP CONNECT rejected: {}", first_line));
    }
    Ok(())
}

fn split_host_port(target: &str, default_port: u16) -> Result<(String, u16)> {
    if let Some((h, p)) = target.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return Ok((h.trim_matches(|c| c == '[' || c == ']').to_string(), port));
        }
    }
    Ok((target.to_string(), default_port))
}

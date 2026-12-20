use crate::config::ProxyConfig;
use crate::proxy::bridge::AsyncStream;
use anyhow::{anyhow, Context, Result};
use russh::client::{self, AuthResult, KeyboardInteractiveAuthResponse};
use russh::keys::{load_secret_key, PrivateKeyWithHashAlg};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

pub(crate) struct SshClientHandler {
    host: String,
    port: u16,
}

impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &russh::keys::PublicKeyOrCertificate,
    ) -> std::result::Result<bool, Self::Error> {
        Ok(russh::keys::check_known_hosts(
            &self.host,
            self.port,
            &server_public_key.public_key(),
        ).unwrap_or(false))
    }
}

/// 纯 Rust 异步 SSH2 复用隧道池（零外部 ssh CLI / 零 sshpass / 零 MITM）。
/// 支持密码认证、PAM keyboard-interactive 认证与 OpenSSH/PEM 私钥认证（含 passphrase）。
pub struct SshTunnelPool {
    cfg: ProxyConfig,
    handle: Mutex<Option<Arc<client::Handle<SshClientHandler>>>>,
}

impl SshTunnelPool {
    pub fn new(cfg: ProxyConfig) -> Self {
        Self {
            cfg,
            handle: Mutex::new(None),
        }
    }

    /// 预建立 SSH 会话，提前校验主机连通性与认证凭据。
    pub async fn connect_check(&self) -> Result<()> {
        let _ = self.ensure_connected().await?;
        Ok(())
    }

    async fn ensure_connected(&self) -> Result<Arc<client::Handle<SshClientHandler>>> {
        let mut guard = self.handle.lock().await;
        if let Some(ref existing) = *guard {
            if !existing.is_closed() {
                return Ok(Arc::clone(existing));
            }
        }
        let fresh = Arc::new(connect_and_authenticate(&self.cfg).await?);
        *guard = Some(Arc::clone(&fresh));
        Ok(fresh)
    }

    async fn invalidate_if_same(&self, failed: &Arc<client::Handle<SshClientHandler>>) {
        let mut guard = self.handle.lock().await;
        if let Some(ref existing) = *guard {
            if Arc::ptr_eq(existing, failed) {
                *guard = None;
            }
        }
    }

    /// 通过复用 SSH 会话打开 direct-tcpip 通道（域名由远端 SSH 服务器解析，零本地 DNS 泄露）。
    /// 关键修复：单个目标返回 ChannelOpenFailure 时绝不销毁健康的共享 SSH 会话，避免打断并发 HTTPS/TLS 握手。
    pub async fn open_direct_tcpip(
        &self,
        target_host: &str,
        target_port: u16,
        originator_port: u16,
    ) -> Result<Box<dyn AsyncStream>> {
        let orig_port = if originator_port == 0 {
            54321u32
        } else {
            originator_port as u32
        };

        let first = self.ensure_connected().await?;
        let open_res = tokio::time::timeout(
            Duration::from_secs(15),
            first.channel_open_direct_tcpip(target_host, target_port as u32, "127.0.0.1", orig_port),
        )
        .await;

        match open_res {
            Ok(Ok(ch)) => Ok(Box::new(ch.into_stream())),
            Ok(Err(russh::Error::ChannelOpenFailure(reason))) => {
                // 目标站点不可达/被拒属于单通道失败，共享 SSH 会话仍然健康，直接报错不重建会话
                Err(anyhow!(
                    "SSH direct-tcpip rejected for {}:{} ({:?})",
                    target_host,
                    target_port,
                    reason
                ))
            }
            Ok(Err(_)) | Err(_) => {
                // 仅当底层 SSH 传输断开或会话超时卡死时，按指针原子替换并重连一次
                self.invalidate_if_same(&first).await;
                let retry = self.ensure_connected().await?;
                let ch = tokio::time::timeout(
                    Duration::from_secs(15),
                    retry.channel_open_direct_tcpip(
                        target_host,
                        target_port as u32,
                        "127.0.0.1",
                        orig_port,
                    ),
                )
                .await
                .map_err(|_| {
                    anyhow!(
                        "SSH direct-tcpip timed out for {}:{} via {}:{}",
                        target_host,
                        target_port,
                        self.cfg.host,
                        self.cfg.port
                    )
                })?
                .with_context(|| {
                    format!(
                        "SSH direct-tcpip failed for {}:{} via {}:{}",
                        target_host, target_port, self.cfg.host, self.cfg.port
                    )
                })?;
                Ok(Box::new(ch.into_stream()))
            }
        }
    }

    pub async fn close(&self) {
        let maybe = self.handle.lock().await.take();
        if let Some(h) = maybe {
            let _ = h
                .disconnect(russh::Disconnect::ByApplication, "KuroMask stopped", "en")
                .await;
        }
    }
}

pub(crate) async fn connect_and_authenticate(
    cfg: &ProxyConfig,
) -> Result<client::Handle<SshClientHandler>> {
    let host = cfg.host.trim();
    if host.is_empty() {
        return Err(anyhow!("SSH host is required"));
    }
    let port = if cfg.port == 0 { 22 } else { cfg.port };
    let user = cfg.username.trim();
    if user.is_empty() {
        return Err(anyhow!("SSH username is required"));
    }

    let ssh_cfg = Arc::new(client::Config {
        inactivity_timeout: None,
        keepalive_interval: Some(Duration::from_secs(20)),
        keepalive_max: 5,
        window_size: 4 * 1024 * 1024,
        maximum_packet_size: 32768,
        channel_buffer_size: 256,
        nodelay: true,
        ..Default::default()
    });

    let mut session = tokio::time::timeout(
        Duration::from_secs(15),
        client::connect(ssh_cfg, (host, port), SshClientHandler { host: host.into(), port }),
    )
    .await
    .map_err(|_| anyhow!("SSH connection timed out ({}:{})", host, port))?
    .with_context(|| format!("SSH connect failed ({}:{}). Verify the server host key in ~/.ssh/known_hosts", host, port))?;

    // 1. 优先尝试用户显式指定的私钥文件
    let key_path = cfg.ssh_private_key_path.trim();
    if !key_path.is_empty() {
        let passphrase = if cfg.password.is_empty() {
            None
        } else {
            Some(cfg.password.as_str())
        };
        let key = load_secret_key(expand_tilde(key_path), passphrase)
            .with_context(|| format!("load SSH private key {:?}", key_path))?;
        if try_publickey_auth(&mut session, user, key).await? {
            return Ok(session);
        }
        return Err(anyhow!(
            "SSH public key authentication rejected for {}@{}:{}",
            user,
            host,
            port
        ));
    }

    // 2. 尝试密码认证（同时兼容 Linux PAM keyboard-interactive）
    if !cfg.password.is_empty() {
        let auth = session
            .authenticate_password(user, &cfg.password)
            .await
            .context("SSH password auth error")?;
        if matches!(auth, AuthResult::Success) {
            return Ok(session);
        }
        if try_keyboard_interactive(&mut session, user, &cfg.password).await? {
            return Ok(session);
        }
        return Err(anyhow!(
            "SSH password authentication rejected for {}@{}:{}",
            user,
            host,
            port
        ));
    }

    // 3. 若未填密码也未填私钥，自动尝试本机常见默认私钥（~/.ssh/id_ed25519 / id_rsa）
    for default_rel in ["~/.ssh/id_ed25519", "~/.ssh/id_rsa"] {
        let p = expand_tilde(default_rel);
        if p.is_file() {
            if let Ok(key) = load_secret_key(&p, None) {
                if try_publickey_auth(&mut session, user, key).await.unwrap_or(false) {
                    return Ok(session);
                }
            }
        }
    }

    Err(anyhow!(
        "SSH authentication failed for {}@{}:{}: provide password or private key path",
        user,
        host,
        port
    ))
}

async fn try_publickey_auth(
    session: &mut client::Handle<SshClientHandler>,
    user: &str,
    key: russh::keys::PrivateKey,
) -> Result<bool> {
    let best_hash = session.best_supported_rsa_hash().await?.flatten();
    let pk = PrivateKeyWithHashAlg::new(Arc::new(key), best_hash);
    let res = session.authenticate_publickey(user, pk).await?;
    Ok(matches!(res, AuthResult::Success))
}

async fn try_keyboard_interactive(
    session: &mut client::Handle<SshClientHandler>,
    user: &str,
    password: &str,
) -> Result<bool> {
    let mut resp = session
        .authenticate_keyboard_interactive_start(user, None)
        .await?;
    for _ in 0..4 {
        match resp {
            KeyboardInteractiveAuthResponse::Success => return Ok(true),
            KeyboardInteractiveAuthResponse::Failure { .. } => return Ok(false),
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                let answers: Vec<String> = prompts.iter().map(|_| password.to_string()).collect();
                resp = session
                    .authenticate_keyboard_interactive_respond(answers)
                    .await?;
            }
        }
    }
    Ok(false)
}

fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(path)
}

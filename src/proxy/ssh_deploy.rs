use crate::config::ProxyConfig;
use crate::proxy::preflight::{run_preflight, PreflightResult};
use crate::proxy::ssh_tunnel::connect_and_authenticate;
use anyhow::{anyhow, Context, Result};
use base64::Engine;
use rand::Rng;
use russh::ChannelMsg;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Deserialize)]
pub struct SshInspectRequest {
    pub ssh: ProxyConfig,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstalledRemoteProxy {
    pub service_name: String,
    pub port: u16,
    pub protocol: String,
    pub engine: String,
    pub service_manager: String,
    pub active: bool,
    pub kuromask_managed: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub username: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SshInspectResult {
    pub ok: bool,
    pub host: String,
    pub os_info: String,
    pub arch: String,
    pub is_privileged: bool,
    pub has_systemd: bool,
    pub gost_installed: bool,
    pub suggested_ports: Vec<u16>,
    pub installed_proxies: Vec<InstalledRemoteProxy>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeployProxyRequest {
    pub ssh: ProxyConfig,
    /// 目标代理协议：`"http"`（推荐，原生 HTTP CONNECT）或 `"socks5"`
    #[serde(default = "default_target_protocol")]
    pub target_protocol: String,
    /// 可选自定义端口；为 0 或 None 时由远端服务器自动探测一个未占用的高位端口（20000~55000）
    #[serde(default)]
    pub proxy_port: Option<u16>,
    /// 可选代理用户名；留空自动生成随机账号
    #[serde(default)]
    pub proxy_username: Option<String>,
    /// 可选代理密码；留空自动生成 20 位强随机密码
    #[serde(default)]
    pub proxy_password: Option<String>,
    /// 当服务器已存在运行中的 KuroMask 代理时，是否允许强制再新建一个独立端口（默认 false 防重复部署）
    #[serde(default)]
    pub force_create_new: bool,
}

fn default_target_protocol() -> String {
    "https".to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct DeployProxyResult {
    pub ok: bool,
    pub proxy: ProxyConfig,
    pub engine: String,
    pub service_manager: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preflight: Option<PreflightResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preflight_error: Option<String>,
    pub logs: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UninstallProxyRequest {
    pub ssh: ProxyConfig,
    /// 指定卸载某个端口的 KuroMask 代理；为 None 或 0 时卸载全部 KuroMask 代理实例
    #[serde(default)]
    pub port: Option<u16>,
    /// 是否同时删除远端 `/usr/local/bin/kuromask-*` 与 `$HOME/.local/bin/kuromask-*` 二进制/脚本文件
    #[serde(default)]
    pub remove_binaries: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UninstallProxyResult {
    pub ok: bool,
    pub removed_ports: Vec<u16>,
    pub removed_binaries: bool,
    pub logs: String,
}

/// 生成强随机代理账号密码（仅使用 URL/Shell 安全字母数字字符，杜绝转义问题）。
fn generate_credentials() -> (String, String) {
    const ALNUM: &[u8] = b"abcdefghjkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    let user_suffix: String = (0..8)
        .map(|_| ALNUM[rng.gen_range(0..ALNUM.len())] as char)
        .collect();
    let password: String = (0..20)
        .map(|_| ALNUM[rng.gen_range(0..ALNUM.len())] as char)
        .collect();
    (format!("km_{}", user_suffix.to_lowercase()), password)
}

fn sanitize_cred(s: &str, label: &str) -> Result<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("{} cannot be empty", label));
    }
    if trimmed
        .chars()
        .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')))
    {
        return Err(anyhow!(
            "{} may only contain ASCII letters, digits, '_', '-', '.'",
            label
        ));
    }
    Ok(trimmed.to_string())
}

fn normalize_ssh_cfg(raw: &ProxyConfig) -> Result<ProxyConfig> {
    let mut ssh_cfg = raw.clone();
    ssh_cfg.host = ssh_cfg.host.trim().to_string();
    ssh_cfg.username = ssh_cfg.username.trim().to_string();
    ssh_cfg.ssh_private_key_path = ssh_cfg.ssh_private_key_path.trim().to_string();
    if ssh_cfg.port == 0 {
        ssh_cfg.port = 22;
    }
    if ssh_cfg.host.is_empty() {
        return Err(anyhow!("SSH host is required"));
    }
    if ssh_cfg.username.is_empty() {
        return Err(anyhow!("SSH username is required"));
    }
    Ok(ssh_cfg)
}

/// 构建只读探测脚本：检测远端系统架构、权限、systemd、已安装的 KuroMask 代理实例，并筛选 5 个确认未被占用的空闲 TCP 端口。
pub fn build_remote_inspect_script(candidate_ports: &[u16]) -> String {
    let candidates_str = candidate_ports
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r#"#!/bin/sh
set -u

OS_NAME="$(uname -s) $(uname -r)"
if [ -r /etc/os-release ]; then
  PRETTY="$(grep -E '^PRETTY_NAME=' /etc/os-release | head -n 1 | cut -d= -f2- | tr -d '\"')"
  if [ -n "$PRETTY" ]; then
    OS_NAME="$PRETTY"
  fi
fi

ARCH="$(uname -m)"
IS_PRIV=0
if [ "$(id -u)" -eq 0 ]; then
  IS_PRIV=1
elif command -v sudo >/dev/null 2>&1 && sudo -n true >/dev/null 2>&1; then
  IS_PRIV=1
fi

HAS_SYSTEMD=0
if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
  HAS_SYSTEMD=1
fi

GOST_INSTALLED=0
if [ -x /usr/local/bin/kuromask-gost ] || [ -x "$HOME/.local/bin/kuromask-gost" ]; then
  GOST_INSTALLED=1
fi

USED_PORTS=""
if command -v ss >/dev/null 2>&1; then
  USED_PORTS="$(ss -tlnH 2>/dev/null | awk '{{print $4}}' | awk -F: '{{print $NF}}' | tr '\n' ' ')"
elif command -v netstat >/dev/null 2>&1; then
  USED_PORTS="$(netstat -tln 2>/dev/null | awk 'NR>2 {{print $4}}' | awk -F: '{{print $NF}}' | tr '\n' ' ')"
fi

is_port_free() {{
  P="$1"
  case " $USED_PORTS " in
    *" $P "*) return 1 ;;
  esac
  if command -v python3 >/dev/null 2>&1; then
    python3 -c "import socket,sys; s=socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(('0.0.0.0', int(sys.argv[1]))); s.close()" "$P" 2>/dev/null
    return $?
  fi
  return 0
}}

FREE_LIST=""
FREE_CNT=0
for P in {candidates_str}; do
  if is_port_free "$P"; then
    if [ -z "$FREE_LIST" ]; then
      FREE_LIST="$P"
    else
      FREE_LIST="$FREE_LIST,$P"
    fi
    FREE_CNT=$((FREE_CNT + 1))
    if [ "$FREE_CNT" -ge 5 ]; then
      break
    fi
  fi
done

echo "KM_INSPECT_OS=$OS_NAME"
echo "KM_INSPECT_ARCH=$ARCH"
echo "KM_INSPECT_PRIV=$IS_PRIV"
echo "KM_INSPECT_SYSTEMD=$HAS_SYSTEMD"
echo "KM_INSPECT_GOST=$GOST_INSTALLED"
echo "KM_INSPECT_FREE_PORTS=$FREE_LIST"

# 枚举已安装的 systemd KuroMask 代理实例（含可复用账密）
SEEN_PORTS=" "
for SF in /etc/systemd/system/kuromask-proxy-*.service; do
  [ -f "$SF" ] || continue
  BASE="$(basename "$SF" .service)"
  P="${{BASE#kuromask-proxy-}}"
  PROTO="http"
  ENGINE="gost"
  U_VAL=""
  PW_VAL=""
  EXEC_LINE="$(grep -E '^ExecStart=' "$SF" 2>/dev/null | head -n 1 | cut -d= -f2-)"
  if echo "$EXEC_LINE" | grep -q "kuromask-pyproxy.py"; then
    ENGINE="pyproxy"
    if echo "$EXEC_LINE" | grep -q -- "--protocol socks5"; then
      PROTO="socks5"
    fi
    U_VAL="$(echo "$EXEC_LINE" | sed -n 's/.*--user \([^ ]*\).*/\1/p')"
    PW_VAL="$(echo "$EXEC_LINE" | sed -n 's/.*--pass \([^ ]*\).*/\1/p')"
  else
    if echo "$EXEC_LINE" | grep -q "http+tls://"; then
      PROTO="https"
    elif echo "$EXEC_LINE" | grep -q "socks5://"; then
      PROTO="socks5"
    fi
    CRED_PART="$(echo "$EXEC_LINE" | sed -n 's|.*://\([^@]*\)@:.*|\1|p')"
    U_VAL="${{CRED_PART%%:*}}"
    PW_VAL="${{CRED_PART#*:}}"
    if [ "$U_VAL" = "$CRED_PART" ]; then
      U_VAL=""
      PW_VAL=""
    fi
  fi
  ACTIVE=0
  if [ "$HAS_SYSTEMD" -eq 1 ] && systemctl is-active --quiet "${{BASE}}.service" 2>/dev/null; then
    ACTIVE=1
  fi
  MGR_LABEL="systemd"
  if [ -f "/etc/systemd/system/kuromask-watchdog-${{P}}.timer" ]; then
    MGR_LABEL="systemd+watchdog"
  fi
  SEEN_PORTS="${{SEEN_PORTS}}${{P}} "
  echo "KM_INSPECT_SVC=${{BASE}}|${{P}}|${{PROTO}}|${{ENGINE}}|${{MGR_LABEL}}|${{ACTIVE}}|1|${{U_VAL}}|${{PW_VAL}}"
done

# 枚举非 systemd (nohup) 运行中的 KuroMask 代理进程
if command -v ps >/dev/null 2>&1; then
  ps -ax -o args= 2>/dev/null | grep -E "kuromask-gost|kuromask-pyproxy\.py" | grep -v grep | while IFS= read -r LINE; do
    PROTO="http"
    ENGINE="gost"
    P=""
    U_VAL=""
    PW_VAL=""
    if echo "$LINE" | grep -q "kuromask-pyproxy.py"; then
      ENGINE="pyproxy"
      if echo "$LINE" | grep -q -- "--protocol socks5"; then
        PROTO="socks5"
      fi
      P="$(echo "$LINE" | sed -n 's/.*--port \([0-9][0-9]*\).*/\1/p')"
      U_VAL="$(echo "$LINE" | sed -n 's/.*--user \([^ ]*\).*/\1/p')"
      PW_VAL="$(echo "$LINE" | sed -n 's/.*--pass \([^ ]*\).*/\1/p')"
    else
      if echo "$LINE" | grep -q "http+tls://"; then
        PROTO="https"
      elif echo "$LINE" | grep -q "socks5://"; then
        PROTO="socks5"
      fi
      P="$(echo "$LINE" | sed -n 's/.*@:\([0-9][0-9]*\).*/\1/p')"
      CRED_PART="$(echo "$LINE" | sed -n 's|.*://\([^@]*\)@:.*|\1|p')"
      U_VAL="${{CRED_PART%%:*}}"
      PW_VAL="${{CRED_PART#*:}}"
      if [ "$U_VAL" = "$CRED_PART" ]; then
        U_VAL=""
        PW_VAL=""
      fi
    fi
    if [ -n "$P" ]; then
      case "$SEEN_PORTS" in
        *" $P "*) continue ;;
      esac
      MGR_LABEL="nohup"
      if [ -f "$HOME/.local/bin/kuromask-keepalive-${{P}}.sh" ] || [ -f "/usr/local/bin/kuromask-keepalive-${{P}}.sh" ]; then
        MGR_LABEL="cron+keepalive"
      fi
      echo "KM_INSPECT_SVC=kuromask-proxy-${{P}}|${{P}}|${{PROTO}}|${{ENGINE}}|${{MGR_LABEL}}|1|1|${{U_VAL}}|${{PW_VAL}}"
    fi
  done
fi

# 探测服务器上已运行的其他常见本项目支持代理服务（squid / tinyproxy / privoxy / 3proxy / danted / microsocks / gost / glider）
if command -v ss >/dev/null 2>&1; then
  SS_OUT="$(ss -tlnpH 2>/dev/null || true)"
  if [ -n "$SS_OUT" ]; then
    echo "$SS_OUT" | while IFS= read -r SLINE; do
      PROC_LOWER="$(echo "$SLINE" | tr '[:upper:]' '[:lower:]')"
      EXT_ENGINE=""
      EXT_PROTO="http"
      case "$PROC_LOWER" in
        *kuromask-gost*|*kuromask-pyproxy*) continue ;;
        *squid*) EXT_ENGINE="squid"; EXT_PROTO="http" ;;
        *tinyproxy*) EXT_ENGINE="tinyproxy"; EXT_PROTO="http" ;;
        *privoxy*) EXT_ENGINE="privoxy"; EXT_PROTO="http" ;;
        *3proxy*) EXT_ENGINE="3proxy"; EXT_PROTO="http" ;;
        *danted*|*sockd*) EXT_ENGINE="danted"; EXT_PROTO="socks5" ;;
        *microsocks*) EXT_ENGINE="microsocks"; EXT_PROTO="socks5" ;;
        *gost*) EXT_ENGINE="gost"; EXT_PROTO="http" ;;
        *glider*) EXT_ENGINE="glider"; EXT_PROTO="http" ;;
        *) continue ;;
      esac
      LADDR="$(echo "$SLINE" | awk '{{print $4}}')"
      # 跳过仅监听 127.0.0.1 / ::1 的纯本机端口（外网不可连）
      case "$LADDR" in
        127.*|"[::1]"*|"::1:"*) continue ;;
      esac
      P="$(echo "$LADDR" | awk -F: '{{print $NF}}')"
      case "$P" in
        ""|*[!0-9]*) continue ;;
      esac
      case "$SEEN_PORTS" in
        *" $P "*) continue ;;
      esac
      echo "KM_INSPECT_SVC=existing-${{EXT_ENGINE}}-${{P}}|${{P}}|${{EXT_PROTO}}|${{EXT_ENGINE}}|external|1|0||"
    done
  fi
fi

echo "KM_INSPECT_OK=1"
"#
    )
}

/// 通过 SSH 探测远端服务器环境、空闲端口与已部署的 KuroMask 代理实例。
pub async fn inspect_remote_ssh_server(req: &SshInspectRequest) -> Result<SshInspectResult> {
    let ssh_cfg = normalize_ssh_cfg(&req.ssh)?;

    let candidates = {
        let mut rng = rand::thread_rng();
        let mut v = Vec::with_capacity(24);
        while v.len() < 24 {
            let p = rng.gen_range(20000..=55000);
            if !v.contains(&p) {
                v.push(p);
            }
        }
        v
    };

    let session = connect_and_authenticate(&ssh_cfg).await?;
    let script = build_remote_inspect_script(&candidates);
    let script_b64 = base64::engine::general_purpose::STANDARD.encode(script.as_bytes());
    let remote_cmd = format!("sh -c 'printf %s \"{}\" | base64 -d | sh'", script_b64);

    let (exit_code, stdout, stderr) =
        exec_remote_command(&session, &remote_cmd, Duration::from_secs(25))
            .await
            .context("inspect remote SSH server")?;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "KuroMask inspect done", "en")
        .await;

    if exit_code != 0 || !stdout.contains("KM_INSPECT_OK=1") {
        let detail = stderr.trim();
        return Err(anyhow!(
            "Remote SSH inspection failed (exit {}): {}",
            exit_code,
            if detail.is_empty() { "unknown error" } else { detail }
        ));
    }

    let get_val = |prefix: &str| {
        stdout
            .lines()
            .find_map(|l| l.strip_prefix(prefix))
            .unwrap_or("")
            .trim()
            .to_string()
    };

    let os_info = get_val("KM_INSPECT_OS=");
    let arch = get_val("KM_INSPECT_ARCH=");
    let is_privileged = get_val("KM_INSPECT_PRIV=") == "1";
    let has_systemd = get_val("KM_INSPECT_SYSTEMD=") == "1";
    let gost_installed = get_val("KM_INSPECT_GOST=") == "1";
    let suggested_ports: Vec<u16> = get_val("KM_INSPECT_FREE_PORTS=")
        .split(',')
        .filter_map(|s| s.trim().parse::<u16>().ok())
        .collect();

    let mut installed_proxies = Vec::new();
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("KM_INSPECT_SVC=") {
            let parts: Vec<&str> = rest.trim().split('|').collect();
            if parts.len() >= 6 {
                if let Ok(port) = parts[1].parse::<u16>() {
                    if !installed_proxies.iter().any(|x: &InstalledRemoteProxy| x.port == port) {
                        let kuromask_managed = parts.get(6).map(|v| *v == "1").unwrap_or(true);
                        let username = parts.get(7).copied().unwrap_or("").to_string();
                        let password = parts.get(8).copied().unwrap_or("").to_string();
                        installed_proxies.push(InstalledRemoteProxy {
                            service_name: parts[0].to_string(),
                            port,
                            protocol: parts[2].to_string(),
                            engine: parts[3].to_string(),
                            service_manager: parts[4].to_string(),
                            active: parts[5] == "1",
                            kuromask_managed,
                            username,
                            password,
                        });
                    }
                }
            }
        }
    }

    Ok(SshInspectResult {
        ok: true,
        host: ssh_cfg.host,
        os_info,
        arch,
        is_privileged,
        has_systemd,
        gost_installed,
        suggested_ports,
        installed_proxies,
    })
}

/// 构建幂等、无交互、兼容 root / sudo / 普通用户的远端 Linux 代理部署脚本。
/// - 当 `port == 0` 时，脚本在远端自动挑选一个确认未被占用的高位 TCP 端口；
/// - 当 `port > 0` 时，先检测是否被非 KuroMask 进程占用，若已被占用则直接报错拒绝覆盖。
pub fn build_remote_deploy_script(
    protocol: &str,
    port: u16,
    username: &str,
    password: &str,
) -> String {
    let gost_scheme = match protocol {
        "https" => "http+tls",
        "socks5" => "socks5",
        _ => "http",
    };
    let py_proto = if protocol == "socks5" { "socks5" } else { "http" };
    let py_fallback_b64 = base64::engine::general_purpose::STANDARD.encode(PY_FALLBACK_PROXY);
    let mut rng = rand::thread_rng();
    let mut fallback_candidates = Vec::with_capacity(20);
    while fallback_candidates.len() < 20 {
        let p = rng.gen_range(20000..=55000);
        if !fallback_candidates.contains(&p) {
            fallback_candidates.push(p);
        }
    }
    let cand_str = fallback_candidates
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r##"#!/bin/sh
set -eu

REQ_PORT="{port}"
PROTO="{gost_scheme}"
PY_PROTO="{py_proto}"
PUSER="{username}"
PPASS="{password}"
PY_B64="{py_fallback_b64}"
CAND_PORTS="{cand_str}"

SUDO=""
if [ "$(id -u)" -eq 0 ]; then
  SUDO=""
elif command -v sudo >/dev/null 2>&1 && sudo -n true >/dev/null 2>&1; then
  SUDO="sudo -n"
fi

if [ -n "$SUDO" ] || [ "$(id -u)" -eq 0 ]; then
  BIN_DIR="/usr/local/bin"
  IS_PRIV=1
else
  BIN_DIR="$HOME/.local/bin"
  mkdir -p "$BIN_DIR"
  IS_PRIV=0
fi

is_port_listening() {{
  P="$1"
  if command -v ss >/dev/null 2>&1; then
    if ss -tlnH 2>/dev/null | awk '{{print $4}}' | awk -F: '{{print $NF}}' | grep -qx "$P"; then
      return 0
    fi
  elif command -v netstat >/dev/null 2>&1; then
    if netstat -tln 2>/dev/null | awk 'NR>2 {{print $4}}' | awk -F: '{{print $NF}}' | grep -qx "$P"; then
      return 0
    fi
  fi
  return 1
}}

is_kuromask_owning_port() {{
  P="$1"
  if [ -f "/etc/systemd/system/kuromask-proxy-${{P}}.service" ]; then
    return 0
  fi
  if command -v ps >/dev/null 2>&1 && ps -ax -o args= 2>/dev/null | grep -E "kuromask-gost.*:${{P}}([[:space:]]|$)|kuromask-pyproxy\.py.*--port ${{P}}([[:space:]]|$)" | grep -qv grep; then
    return 0
  fi
  return 1
}}

PORT="$REQ_PORT"
if [ "$PORT" -eq 0 ]; then
  for CP in $CAND_PORTS; do
    if ! is_port_listening "$CP"; then
      PORT="$CP"
      break
    fi
  done
  if [ "$PORT" -eq 0 ]; then
    echo "KM_DEPLOY_ERR=No free TCP port found in 20000..55000 on remote server" >&2
    exit 1
  fi
else
  if is_port_listening "$PORT" && ! is_kuromask_owning_port "$PORT"; then
    echo "KM_DEPLOY_ERR=Port ${{PORT}} is already in use by another process on remote server. Pick another free port." >&2
    exit 1
  fi
fi

GOST_BIN="$BIN_DIR/kuromask-gost"
PY_SCRIPT="$BIN_DIR/kuromask-pyproxy.py"

ARCH_RAW="$(uname -m)"
case "$ARCH_RAW" in
  x86_64|amd64) GOST_ARCH="amd64" ;;
  aarch64|arm64) GOST_ARCH="arm64" ;;
  armv7l|armv7) GOST_ARCH="armv7" ;;
  *) GOST_ARCH="" ;;
esac

dl_file() {{
  URL="$1"
  OUT="$2"
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --connect-timeout 10 --max-time 45 "$URL" -o "$OUT"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -T 25 -O "$OUT" "$URL"
  else
    return 1
  fi
}}

ENGINE=""
if [ -x "$GOST_BIN" ]; then
  ENGINE="gost"
elif [ -n "$GOST_ARCH" ] && command -v tar >/dev/null 2>&1; then
  TMPD="$(mktemp -d /tmp/km_gost.XXXXXX)"
  TAR_FILE="$TMPD/gost.tar.gz"
  GOST_VER="3.0.0"
  URLS="https://github.com/go-gost/gost/releases/download/v${{GOST_VER}}/gost_${{GOST_VER}}_linux_${{GOST_ARCH}}.tar.gz https://ghfast.top/https://github.com/go-gost/gost/releases/download/v${{GOST_VER}}/gost_${{GOST_VER}}_linux_${{GOST_ARCH}}.tar.gz"
  for U in $URLS; do
    if dl_file "$U" "$TAR_FILE" 2>/dev/null; then
      if tar -xzf "$TAR_FILE" -C "$TMPD" gost 2>/dev/null && [ -f "$TMPD/gost" ]; then
        $SUDO install -m 0755 "$TMPD/gost" "$GOST_BIN" 2>/dev/null || cp "$TMPD/gost" "$GOST_BIN"
        $SUDO chmod +x "$GOST_BIN" 2>/dev/null || chmod +x "$GOST_BIN"
        if [ -x "$GOST_BIN" ]; then
          ENGINE="gost"
          break
        fi
      fi
    fi
  done
  rm -rf "$TMPD"
fi

if [ -z "$ENGINE" ]; then
  if command -v python3 >/dev/null 2>&1; then
    if [ "$IS_PRIV" -eq 1 ]; then
      printf '%s' "$PY_B64" | base64 -d | $SUDO tee "$PY_SCRIPT" >/dev/null
      $SUDO chmod 0755 "$PY_SCRIPT"
    else
      printf '%s' "$PY_B64" | base64 -d > "$PY_SCRIPT"
      chmod 0755 "$PY_SCRIPT"
    fi
    ENGINE="pyproxy"
  else
    echo "KM_DEPLOY_ERR=Unable to download gost and python3 is unavailable" >&2
    exit 1
  fi
fi

if [ "$ENGINE" = "gost" ]; then
  EXEC_CMD="$GOST_BIN -L ${{PROTO}}://${{PUSER}}:${{PPASS}}@:${{PORT}}"
else
  EXEC_CMD="$(command -v python3) $PY_SCRIPT --protocol ${{PY_PROTO}} --port ${{PORT}} --user ${{PUSER}} --pass ${{PPASS}}"
fi

SVC_NAME="kuromask-proxy-${{PORT}}"
SVC_MGR="keepalive"
HC_SCRIPT="$BIN_DIR/kuromask-healthcheck.sh"

# 写入通用端口保活探测脚本（检测进程存活 + 本地 TCP 端口真实可连，卡死也会自动拉起）
HC_CONTENT='#!/bin/sh
PORT="$1"
SVC="$2"
OK=0
if command -v python3 >/dev/null 2>&1; then
  python3 -c "import socket,sys; s=socket.create_connection((\"127.0.0.1\", int(sys.argv[1])), 3); s.close()" "$PORT" 2>/dev/null && OK=1
elif command -v ss >/dev/null 2>&1; then
  ss -tlnH 2>/dev/null | awk "{{print \$4}}" | awk -F: "{{print \$NF}}" | grep -qx "$PORT" && OK=1
elif command -v netstat >/dev/null 2>&1; then
  netstat -tln 2>/dev/null | awk "NR>2 {{print \$4}}" | awk -F: "{{print \$NF}}" | grep -qx "$PORT" && OK=1
else
  OK=1
fi
if [ "$OK" -ne 1 ] || ! systemctl is-active --quiet "${{SVC}}.service" 2>/dev/null; then
  systemctl restart "${{SVC}}.service" >/dev/null 2>&1 || true
fi
'

if [ "$IS_PRIV" -eq 1 ] && [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
  SVC_FILE="/etc/systemd/system/${{SVC_NAME}}.service"
  $SUDO tee "$SVC_FILE" >/dev/null <<EOF
[Unit]
Description=KuroMask Remote Proxy (${{PROTO}} :${{PORT}})
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=0

[Service]
Type=simple
ExecStart=${{EXEC_CMD}}
Restart=always
RestartSec=2
OOMScoreAdjust=-500
LimitNOFILE=65535
TimeoutStopSec=10
KillMode=process
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
EOF

  printf '%s' "$HC_CONTENT" | $SUDO tee "$HC_SCRIPT" >/dev/null
  $SUDO chmod 0755 "$HC_SCRIPT"

  WD_SVC="/etc/systemd/system/kuromask-watchdog-${{PORT}}.service"
  WD_TMR="/etc/systemd/system/kuromask-watchdog-${{PORT}}.timer"
  $SUDO tee "$WD_SVC" >/dev/null <<EOF
[Unit]
Description=KuroMask Proxy Healthcheck Watchdog (:${{PORT}})
After=network-online.target

[Service]
Type=oneshot
ExecStart=${{HC_SCRIPT}} ${{PORT}} ${{SVC_NAME}}
EOF
  $SUDO tee "$WD_TMR" >/dev/null <<EOF
[Unit]
Description=KuroMask Proxy Healthcheck Timer (:${{PORT}})

[Timer]
OnBootSec=45s
OnUnitActiveSec=60s
AccuracySec=10s
Persistent=true

[Install]
WantedBy=timers.target
EOF

  $SUDO systemctl daemon-reload
  $SUDO systemctl enable "${{SVC_NAME}}.service" >/dev/null 2>&1 || true
  $SUDO systemctl restart "${{SVC_NAME}}.service"
  $SUDO systemctl enable --now "kuromask-watchdog-${{PORT}}.timer" >/dev/null 2>&1 || true
  SVC_MGR="systemd+watchdog"
else
  # 非 systemd / 非 root 环境：自愈守护循环脚本 + crontab @reboot 与每分钟保活巡检
  KEEPALIVE_SH="$BIN_DIR/kuromask-keepalive-${{PORT}}.sh"
  cat > "$KEEPALIVE_SH" <<EOF
#!/bin/sh
while true; do
  ${{EXEC_CMD}}
  sleep 2
done
EOF
  chmod 0755 "$KEEPALIVE_SH"

  if command -v pkill >/dev/null 2>&1; then
    pkill -f "kuromask-keepalive-${{PORT}}\.sh" 2>/dev/null || true
    pkill -f "kuromask-gost.*:${{PORT}}" 2>/dev/null || true
    pkill -f "kuromask-pyproxy.py.*--port ${{PORT}}" 2>/dev/null || true
  fi
  sleep 1
  nohup "$KEEPALIVE_SH" >/tmp/${{SVC_NAME}}.log 2>&1 </dev/null &

  if command -v crontab >/dev/null 2>&1; then
    CRON_TAG="# kuromask-proxy-${{PORT}}"
    CRON_REBOOT="@reboot nohup $KEEPALIVE_SH >/tmp/${{SVC_NAME}}.log 2>&1 </dev/null & $CRON_TAG"
    CRON_WATCH="* * * * * ps -ax -o args= 2>/dev/null | grep -F 'kuromask-keepalive-${{PORT}}.sh' | grep -qv grep || (nohup $KEEPALIVE_SH >/tmp/${{SVC_NAME}}.log 2>&1 </dev/null &) $CRON_TAG"
    (crontab -l 2>/dev/null | grep -Fv "$CRON_TAG" || true; printf '%s\n%s\n' "$CRON_REBOOT" "$CRON_WATCH") | crontab - 2>/dev/null || true
    SVC_MGR="cron+keepalive"
  else
    SVC_MGR="keepalive"
  fi
fi

# 尽力放行主机防火墙并持久化（确保服务器重启后端口依然开放）
if [ "$IS_PRIV" -eq 1 ]; then
  if command -v ufw >/dev/null 2>&1 && $SUDO ufw status 2>/dev/null | grep -qi "Status: active"; then
    $SUDO ufw allow "${{PORT}}/tcp" >/dev/null 2>&1 || true
  fi
  if command -v firewall-cmd >/dev/null 2>&1 && $SUDO firewall-cmd --state >/dev/null 2>&1; then
    $SUDO firewall-cmd --permanent --add-port="${{PORT}}/tcp" >/dev/null 2>&1 || true
    $SUDO firewall-cmd --reload >/dev/null 2>&1 || true
  fi
  if command -v iptables >/dev/null 2>&1; then
    if ! $SUDO iptables -C INPUT -p tcp --dport "${{PORT}}" -j ACCEPT >/dev/null 2>&1; then
      if $SUDO iptables -S INPUT 2>/dev/null | grep -qE -- "-P INPUT (DROP|REJECT)"; then
        $SUDO iptables -I INPUT -p tcp --dport "${{PORT}}" -j ACCEPT >/dev/null 2>&1 || true
        if command -v netfilter-persistent >/dev/null 2>&1; then
          $SUDO netfilter-persistent save >/dev/null 2>&1 || true
        elif command -v service >/dev/null 2>&1; then
          $SUDO service iptables save >/dev/null 2>&1 || true
        fi
      fi
    fi
  fi
fi

# 等待 1 秒并校验端口确实在监听
sleep 1
LISTEN_OK=0
if is_port_listening "$PORT"; then
  LISTEN_OK=1
elif command -v python3 >/dev/null 2>&1; then
  if python3 -c "import socket; s=socket.create_connection(('127.0.0.1', ${{PORT}}), 2); s.close()" 2>/dev/null; then
    LISTEN_OK=1
  fi
else
  LISTEN_OK=1
fi

if [ "$LISTEN_OK" -ne 1 ]; then
  echo "KM_DEPLOY_ERR=Proxy process failed to bind port ${{PORT}}" >&2
  case "$SVC_MGR" in
    systemd*) $SUDO journalctl -u "${{SVC_NAME}}.service" -n 15 --no-pager >&2 || true ;;
    *) [ -f "/tmp/${{SVC_NAME}}.log" ] && tail -n 15 "/tmp/${{SVC_NAME}}.log" >&2 || true ;;
  esac
  exit 1
fi

echo "KM_DEPLOY_ENGINE=${{ENGINE}}"
echo "KM_DEPLOY_SVC=${{SVC_MGR}}"
echo "KM_DEPLOY_PORT=${{PORT}}"
echo "KM_DEPLOY_OK=1"
"##
    )
}

/// 构建远端一键卸载脚本：停止并删除指定端口（或全部）KuroMask 代理服务、回收防火墙规则，并可选清理二进制文件。
pub fn build_remote_uninstall_script(port: Option<u16>, remove_binaries: bool) -> String {
    let target_port = port.unwrap_or(0);
    let rm_bins = if remove_binaries { 1 } else { 0 };
    format!(
        r##"#!/bin/sh
set -u

TARGET_PORT="{target_port}"
RM_BINS="{rm_bins}"

SUDO=""
if [ "$(id -u)" -eq 0 ]; then
  SUDO=""
elif command -v sudo >/dev/null 2>&1 && sudo -n true >/dev/null 2>&1; then
  SUDO="sudo -n"
fi

IS_PRIV=0
if [ -n "$SUDO" ] || [ "$(id -u)" -eq 0 ]; then
  IS_PRIV=1
fi

HAS_SYSTEMD=0
if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
  HAS_SYSTEMD=1
fi

close_fw_port() {{
  P="$1"
  if [ "$IS_PRIV" -ne 1 ]; then
    return 0
  fi
  if command -v ufw >/dev/null 2>&1 && $SUDO ufw status 2>/dev/null | grep -qi "Status: active"; then
    $SUDO ufw delete allow "${{P}}/tcp" >/dev/null 2>&1 || true
  fi
  if command -v firewall-cmd >/dev/null 2>&1 && $SUDO firewall-cmd --state >/dev/null 2>&1; then
    $SUDO firewall-cmd --permanent --remove-port="${{P}}/tcp" >/dev/null 2>&1 || true
    $SUDO firewall-cmd --reload >/dev/null 2>&1 || true
  fi
  if command -v iptables >/dev/null 2>&1; then
    while $SUDO iptables -C INPUT -p tcp --dport "${{P}}" -j ACCEPT >/dev/null 2>&1; do
      $SUDO iptables -D INPUT -p tcp --dport "${{P}}" -j ACCEPT >/dev/null 2>&1 || break
    done
  fi
}}

remove_one_port() {{
  P="$1"
  SVC="kuromask-proxy-${{P}}"
  # 先清理 crontab 保活/自启项，防止卸载瞬间被 cron 重新拉起
  if command -v crontab >/dev/null 2>&1; then
    CRON_TAG="# kuromask-proxy-${{P}}"
    (crontab -l 2>/dev/null | grep -Fv "$CRON_TAG" || true) | crontab - 2>/dev/null || true
  fi
  if [ "$IS_PRIV" -eq 1 ] && [ "$HAS_SYSTEMD" -eq 1 ]; then
    $SUDO systemctl stop "kuromask-watchdog-${{P}}.timer" >/dev/null 2>&1 || true
    $SUDO systemctl disable "kuromask-watchdog-${{P}}.timer" >/dev/null 2>&1 || true
    $SUDO systemctl stop "kuromask-watchdog-${{P}}.service" >/dev/null 2>&1 || true
    $SUDO rm -f "/etc/systemd/system/kuromask-watchdog-${{P}}.timer" "/etc/systemd/system/kuromask-watchdog-${{P}}.service" >/dev/null 2>&1 || true
    $SUDO systemctl stop "${{SVC}}.service" >/dev/null 2>&1 || true
    $SUDO systemctl disable "${{SVC}}.service" >/dev/null 2>&1 || true
    $SUDO rm -f "/etc/systemd/system/${{SVC}}.service" >/dev/null 2>&1 || true
  fi
  # 先停掉自愈守护循环脚本，再停代理进程
  if command -v pkill >/dev/null 2>&1; then
    $SUDO pkill -f "kuromask-keepalive-${{P}}\.sh" 2>/dev/null || pkill -f "kuromask-keepalive-${{P}}\.sh" 2>/dev/null || true
    $SUDO pkill -f "kuromask-gost.*:${{P}}([[:space:]]|$)" 2>/dev/null || pkill -f "kuromask-gost.*:${{P}}([[:space:]]|$)" 2>/dev/null || true
    $SUDO pkill -f "kuromask-pyproxy.py.*--port ${{P}}([[:space:]]|$)" 2>/dev/null || pkill -f "kuromask-pyproxy.py.*--port ${{P}}([[:space:]]|$)" 2>/dev/null || true
  fi
  if [ "$IS_PRIV" -eq 1 ]; then
    $SUDO rm -f "/usr/local/bin/kuromask-keepalive-${{P}}.sh" >/dev/null 2>&1 || true
  fi
  rm -f "$HOME/.local/bin/kuromask-keepalive-${{P}}.sh" "/tmp/${{SVC}}.log" 2>/dev/null || true
  close_fw_port "$P"
  if [ "$IS_PRIV" -eq 1 ] && command -v netfilter-persistent >/dev/null 2>&1; then
    $SUDO netfilter-persistent save >/dev/null 2>&1 || true
  fi
  echo "KM_UNINSTALL_PORT=${{P}}"
}}

if [ "$TARGET_PORT" -gt 0 ]; then
  remove_one_port "$TARGET_PORT"
else
  PORTS_FOUND=""
  for SF in /etc/systemd/system/kuromask-proxy-*.service; do
    [ -f "$SF" ] || continue
    BASE="$(basename "$SF" .service)"
    P="${{BASE#kuromask-proxy-}}"
    PORTS_FOUND="$PORTS_FOUND $P"
  done
  if command -v ps >/dev/null 2>&1; then
    for P in $(ps -ax -o args= 2>/dev/null | grep -E "kuromask-gost|kuromask-pyproxy\.py" | grep -v grep | sed -n -e 's/.*--port \([0-9][0-9]*\).*/\1/p' -e 's/.*@:\([0-9][0-9]*\).*/\1/p'); do
      PORTS_FOUND="$PORTS_FOUND $P"
    done
  fi
  SEEN=" "
  for P in $PORTS_FOUND; do
    case "$SEEN" in
      *" $P "*) continue ;;
    esac
    SEEN="${{SEEN}}${{P}} "
    remove_one_port "$P"
  done
  # 兜底确保无残留进程与保活任务
  if command -v crontab >/dev/null 2>&1; then
    (crontab -l 2>/dev/null | grep -Fv "# kuromask-proxy-" || true) | crontab - 2>/dev/null || true
  fi
  if command -v pkill >/dev/null 2>&1; then
    $SUDO pkill -f "kuromask-keepalive-" 2>/dev/null || pkill -f "kuromask-keepalive-" 2>/dev/null || true
    $SUDO pkill -f "kuromask-gost" 2>/dev/null || pkill -f "kuromask-gost" 2>/dev/null || true
    $SUDO pkill -f "kuromask-pyproxy.py" 2>/dev/null || pkill -f "kuromask-pyproxy.py" 2>/dev/null || true
  fi
fi

if [ "$IS_PRIV" -eq 1 ] && [ "$HAS_SYSTEMD" -eq 1 ]; then
  $SUDO systemctl daemon-reload >/dev/null 2>&1 || true
fi

if [ "$RM_BINS" -eq 1 ]; then
  if [ "$IS_PRIV" -eq 1 ]; then
    $SUDO rm -f /usr/local/bin/kuromask-gost /usr/local/bin/kuromask-pyproxy.py /usr/local/bin/kuromask-healthcheck.sh /usr/local/bin/kuromask-keepalive-*.sh >/dev/null 2>&1 || true
  fi
  rm -f "$HOME/.local/bin/kuromask-gost" "$HOME/.local/bin/kuromask-pyproxy.py" "$HOME/.local/bin/kuromask-healthcheck.sh" "$HOME/.local/bin/kuromask-keepalive-*.sh" 2>/dev/null || true
  echo "KM_UNINSTALL_BINS=1"
fi

echo "KM_UNINSTALL_OK=1"
"##
    )
}

/// 零外部依赖 Python 3 asyncio 认证代理（仅当目标机无法下载 GOST 二进制时自动兜底），
/// 同时支持 HTTP CONNECT (HTTPS)、明文 HTTP 代理与 SOCKS5 (RFC1928 + RFC1929)。
const PY_FALLBACK_PROXY: &str = r#"#!/usr/bin/env python3
import argparse
import asyncio
import base64
import ipaddress
import socket
import struct
from urllib.parse import urlsplit

async def pipe(reader, writer):
    try:
        while True:
            data = await reader.read(65536)
            if not data:
                break
            writer.write(data)
            await writer.drain()
    except Exception:
        pass
    finally:
        try:
            writer.close()
        except Exception:
            pass

def set_nodelay(writer):
    sock = writer.get_extra_info("socket")
    if sock is not None:
        try:
            sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_KEEPALIVE, 1)
        except Exception:
            pass

async def handle_http(reader, writer, expected_auth):
    set_nodelay(writer)
    try:
        line = await asyncio.wait_for(reader.readline(), timeout=15)
        if not line:
            writer.close()
            return
        req_line = line.decode("latin1").strip()
        parts = req_line.split()
        if len(parts) < 3:
            writer.close()
            return
        method, target, version = parts[0], parts[1], parts[2]
        headers = []
        authed = False
        while True:
            h = await asyncio.wait_for(reader.readline(), timeout=15)
            if not h or h in (b"\r\n", b"\n"):
                break
            hs = h.decode("latin1")
            low = hs.lower()
            if low.startswith("proxy-authorization:"):
                val = hs.split(":", 1)[1].strip()
                if val == expected_auth:
                    authed = True
                continue
            if low.startswith("proxy-connection:"):
                continue
            headers.append(h)
        if not authed:
            writer.write(
                b"HTTP/1.1 407 Proxy Authentication Required\r\n"
                b"Proxy-Authenticate: Basic realm=\"KuroMask\"\r\n"
                b"Content-Length: 0\r\nConnection: close\r\n\r\n"
            )
            await writer.drain()
            writer.close()
            return
        if method.upper() == "CONNECT":
            if ":" in target:
                host, p = target.rsplit(":", 1)
                port = int(p)
            else:
                host, port = target, 443
            host = host.strip("[]")
            r2, w2 = await asyncio.wait_for(asyncio.open_connection(host, port), timeout=15)
            set_nodelay(w2)
            writer.write(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            await writer.drain()
            await asyncio.gather(pipe(reader, w2), pipe(r2, writer))
        else:
            u = urlsplit(target)
            host = u.hostname
            port = u.port or 80
            path = u.path or "/"
            if u.query:
                path += "?" + u.query
            r2, w2 = await asyncio.wait_for(asyncio.open_connection(host, port), timeout=15)
            set_nodelay(w2)
            w2.write(f"{method} {path} {version}\r\n".encode("latin1"))
            for h in headers:
                w2.write(h)
            w2.write(b"\r\n")
            await w2.drain()
            await asyncio.gather(pipe(reader, w2), pipe(r2, writer))
    except Exception:
        try:
            writer.close()
        except Exception:
            pass

async def handle_socks5(reader, writer, user, pwd):
    set_nodelay(writer)
    try:
        hdr = await asyncio.wait_for(reader.readexactly(2), timeout=15)
        if hdr[0] != 5:
            writer.close()
            return
        methods = await asyncio.wait_for(reader.readexactly(hdr[1]), timeout=15)
        if 2 not in methods:
            writer.write(b"\x05\xff")
            await writer.drain()
            writer.close()
            return
        writer.write(b"\x05\x02")
        await writer.drain()
        ver = (await asyncio.wait_for(reader.readexactly(1), timeout=15))[0]
        ulen = (await reader.readexactly(1))[0]
        u = (await reader.readexactly(ulen)).decode("utf-8", "ignore")
        plen = (await reader.readexactly(1))[0]
        p = (await reader.readexactly(plen)).decode("utf-8", "ignore")
        if ver != 1 or u != user or p != pwd:
            writer.write(b"\x01\x01")
            await writer.drain()
            writer.close()
            return
        writer.write(b"\x01\x00")
        await writer.drain()
        req = await asyncio.wait_for(reader.readexactly(4), timeout=15)
        if req[0] != 5 or req[1] != 1:
            writer.write(b"\x05\x07\x00\x01\x00\x00\x00\x00\x00\x00")
            await writer.drain()
            writer.close()
            return
        atyp = req[3]
        if atyp == 1:
            host = str(ipaddress.IPv4Address(await reader.readexactly(4)))
        elif atyp == 3:
            dlen = (await reader.readexactly(1))[0]
            host = (await reader.readexactly(dlen)).decode("utf-8", "ignore")
        elif atyp == 4:
            host = str(ipaddress.IPv6Address(await reader.readexactly(16)))
        else:
            writer.close()
            return
        port = struct.unpack("!H", await reader.readexactly(2))[0]
        r2, w2 = await asyncio.wait_for(asyncio.open_connection(host, port), timeout=15)
        set_nodelay(w2)
        writer.write(b"\x05\x00\x00\x01\x00\x00\x00\x00\x00\x00")
        await writer.drain()
        await asyncio.gather(pipe(reader, w2), pipe(r2, writer))
    except Exception:
        try:
            writer.write(b"\x05\x05\x00\x01\x00\x00\x00\x00\x00\x00")
            await writer.drain()
        except Exception:
            pass
        try:
            writer.close()
        except Exception:
            pass

async def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--protocol", default="http")
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--user", required=True)
    ap.add_argument("--pass", dest="pwd", required=True)
    args = ap.parse_args()
    expected = "Basic " + base64.b64encode(f"{args.user}:{args.pwd}".encode()).decode()
    if args.protocol == "socks5":
        handler = lambda r, w: handle_socks5(r, w, args.user, args.pwd)
    else:
        handler = lambda r, w: handle_http(r, w, expected)
    srv = await asyncio.start_server(handler, "0.0.0.0", args.port, reuse_address=True)
    async with srv:
        await srv.serve_forever()

if __name__ == "__main__":
    asyncio.run(main())
"#;

/// 通过 SSH 连接远端服务器，自动部署带强鉴权的原生 HTTP CONNECT 或 SOCKS5 代理服务并即时校验出口连通性。
pub async fn deploy_remote_proxy_over_ssh(
    req: &DeployProxyRequest,
    probe_endpoints: &[String],
    preflight_timeout_sec: u64,
) -> Result<DeployProxyResult> {
    let ssh_cfg = normalize_ssh_cfg(&req.ssh)?;

    let proto = req.target_protocol.trim().to_ascii_lowercase();
    let target_proto = match proto.as_str() {
        "" | "https" => "https".to_string(),
        "http" => "http".to_string(),
        "socks5" => "socks5".to_string(),
        other => {
            return Err(anyhow!(
                "Unsupported target protocol {:?}: choose \"https\", \"http\" or \"socks5\"",
                other
            ))
        }
    };

    let req_port = match req.proxy_port {
        Some(p) if p >= 1024 => p,
        Some(p) if p > 0 => {
            return Err(anyhow!(
                "Proxy port must be >= 1024 (got {}) to avoid privileged port conflicts",
                p
            ))
        }
        _ => 0, // 0 表示由远端脚本自动探测一个未占用的空闲端口
    };

    // 防重复部署保护：若未显式允许 force_create_new，先检测服务器上是否已有运行中的可用代理服务
    if !req.force_create_new {
        if let Ok(inspect) = inspect_remote_ssh_server(&SshInspectRequest {
            ssh: ssh_cfg.clone(),
        })
        .await
        {
            if let Some(existing) = inspect
                .installed_proxies
                .iter()
                .find(|p| p.active && (req_port == 0 || p.port != req_port))
            {
                return Err(anyhow!(
                    "Duplicate proxy prevented: server {} already has an active {} proxy on port {} ({}). Reuse the existing service or enable force_create_new to create another instance.",
                    ssh_cfg.host,
                    existing.protocol.to_ascii_uppercase(),
                    existing.port,
                    existing.engine
                ));
            }
        }
    }

    let (gen_user, gen_pass) = generate_credentials();
    let proxy_user = match req.proxy_username.as_deref().map(str::trim) {
        Some(u) if !u.is_empty() => sanitize_cred(u, "proxy_username")?,
        _ => gen_user,
    };
    let proxy_pass = match req.proxy_password.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() => sanitize_cred(p, "proxy_password")?,
        _ => gen_pass,
    };

    let session = connect_and_authenticate(&ssh_cfg).await?;
    let script = build_remote_deploy_script(&target_proto, req_port, &proxy_user, &proxy_pass);
    let script_b64 = base64::engine::general_purpose::STANDARD.encode(script.as_bytes());
    let remote_cmd = format!("sh -c 'printf %s \"{}\" | base64 -d | sh'", script_b64);

    let (exit_code, stdout, stderr) =
        exec_remote_command(&session, &remote_cmd, Duration::from_secs(90))
            .await
            .context("execute remote proxy deployment over SSH")?;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "KuroMask deploy done", "en")
        .await;

    let redact = |s: &str| {
        let mut out = s.to_string();
        if !proxy_pass.is_empty() {
            out = out.replace(&proxy_pass, "***");
        }
        if !ssh_cfg.password.is_empty() {
            out = out.replace(&ssh_cfg.password, "***");
        }
        out
    };
    let combined_logs = redact(&format!("{}\n{}", stdout.trim(), stderr.trim()))
        .trim()
        .to_string();

    if exit_code != 0 || !stdout.contains("KM_DEPLOY_OK=1") {
        let err_detail = stderr
            .lines()
            .chain(stdout.lines())
            .find(|l| l.contains("KM_DEPLOY_ERR="))
            .and_then(|l| l.split_once("KM_DEPLOY_ERR="))
            .map(|(_, m)| m.trim().to_string())
            .unwrap_or_else(|| {
                if combined_logs.is_empty() {
                    format!("remote deploy exited with status {}", exit_code)
                } else {
                    combined_logs
                        .lines()
                        .rev()
                        .take(4)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join(" | ")
                }
            });
        return Err(anyhow!("Remote proxy deployment failed: {}", redact(&err_detail)));
    }

    let engine = stdout
        .lines()
        .find_map(|l| l.strip_prefix("KM_DEPLOY_ENGINE="))
        .unwrap_or("gost")
        .trim()
        .to_string();
    let service_manager = stdout
        .lines()
        .find_map(|l| l.strip_prefix("KM_DEPLOY_SVC="))
        .unwrap_or("systemd")
        .trim()
        .to_string();
    let actual_port = stdout
        .lines()
        .find_map(|l| l.strip_prefix("KM_DEPLOY_PORT="))
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|&p| p > 0)
        .unwrap_or(req_port);

    if actual_port == 0 {
        return Err(anyhow!("Remote deployment did not report a valid listening port"));
    }

    let actual_proto = if engine == "pyproxy" && target_proto == "https" {
        "http".to_string()
    } else {
        target_proto
    };

    let deployed_proxy = ProxyConfig {
        enabled: true,
        protocol: actual_proto,
        host: ssh_cfg.host.clone(),
        port: actual_port,
        username: proxy_user,
        password: proxy_pass,
        ssh_private_key_path: String::new(),
        local_bridge_enabled: true,
        tls_mitm_forbidden: true,
        remote_dns: true,
    };

    let (preflight, preflight_error) = match run_preflight(
        &deployed_proxy,
        probe_endpoints,
        preflight_timeout_sec.max(10),
    )
    .await
    {
        Ok(pf) => (Some(pf), None),
        Err(e) => (
            None,
            Some(format!(
                "Proxy started on {}:{} ({} / {}), but external verification failed ({}). Check your VPS cloud security group / firewall allows TCP {}.",
                deployed_proxy.host, deployed_proxy.port, engine, service_manager, e, deployed_proxy.port
            )),
        ),
    };

    Ok(DeployProxyResult {
        ok: true,
        proxy: deployed_proxy,
        engine,
        service_manager,
        preflight,
        preflight_error,
        logs: combined_logs,
    })
}

/// 通过 SSH 一键卸载远端指定端口或全部 KuroMask 代理服务，并可选删除远端二进制与防火墙规则。
pub async fn uninstall_remote_proxy_over_ssh(
    req: &UninstallProxyRequest,
) -> Result<UninstallProxyResult> {
    let ssh_cfg = normalize_ssh_cfg(&req.ssh)?;
    let port = req.port.filter(|&p| p > 0);

    let session = connect_and_authenticate(&ssh_cfg).await?;
    let script = build_remote_uninstall_script(port, req.remove_binaries);
    let script_b64 = base64::engine::general_purpose::STANDARD.encode(script.as_bytes());
    let remote_cmd = format!("sh -c 'printf %s \"{}\" | base64 -d | sh'", script_b64);

    let (exit_code, stdout, stderr) =
        exec_remote_command(&session, &remote_cmd, Duration::from_secs(45))
            .await
            .context("uninstall remote proxy over SSH")?;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "KuroMask uninstall done", "en")
        .await;

    let combined_logs = format!("{}\n{}", stdout.trim(), stderr.trim())
        .trim()
        .to_string();

    if exit_code != 0 || !stdout.contains("KM_UNINSTALL_OK=1") {
        return Err(anyhow!(
            "Remote proxy uninstall failed (exit {}): {}",
            exit_code,
            combined_logs
        ));
    }

    let removed_ports: Vec<u16> = stdout
        .lines()
        .filter_map(|l| l.strip_prefix("KM_UNINSTALL_PORT="))
        .filter_map(|s| s.trim().parse::<u16>().ok())
        .collect();
    let removed_binaries = stdout.contains("KM_UNINSTALL_BINS=1");

    Ok(UninstallProxyResult {
        ok: true,
        removed_ports,
        removed_binaries,
        logs: combined_logs,
    })
}

async fn exec_remote_command(
    session: &russh::client::Handle<crate::proxy::ssh_tunnel::SshClientHandler>,
    command: &str,
    timeout: Duration,
) -> Result<(u32, String, String)> {
    let mut channel = tokio::time::timeout(Duration::from_secs(15), session.channel_open_session())
        .await
        .map_err(|_| anyhow!("SSH open session channel timed out"))?
        .context("SSH open session channel failed")?;

    channel
        .exec(true, command)
        .await
        .context("SSH exec failed")?;

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut exit_code: Option<u32> = None;

    let read_fut = async {
        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { data } => stdout.extend_from_slice(&data),
                ChannelMsg::ExtendedData { data, .. } => stderr.extend_from_slice(&data),
                ChannelMsg::ExitStatus { exit_status } => exit_code = Some(exit_status),
                ChannelMsg::Eof => {}
                ChannelMsg::Close => break,
                _ => {}
            }
        }
    };

    tokio::time::timeout(timeout, read_fut)
        .await
        .map_err(|_| anyhow!("Remote SSH command timed out after {}s", timeout.as_secs()))?;

    Ok((
        exit_code.unwrap_or(0),
        String::from_utf8_lossy(&stdout).to_string(),
        String::from_utf8_lossy(&stderr).to_string(),
    ))
}

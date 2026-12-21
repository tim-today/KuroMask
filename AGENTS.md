# KuroMask — AI Agent Operating Guide (`AGENTS.md`)

> **Audience**: Autonomous AI Agents (Claude Code, Codex, Cursor, Antigravity, OpenClaw, MCP servers, and Python/Node automation agents) controlling **KuroMask** via its local HTTP Control Plane (`http://127.0.0.1:17980`).
> For full request/response schemas, CDP code snippets (`Patchright` / `nodriver`), and troubleshooting, read **[docs/AI_AGENT_GUIDE.md](docs/AI_AGENT_GUIDE.md)**.

---

## 1. What KuroMask Gives an AI Agent

KuroMask manages **strictly isolated, anti-detect Chromium browser workspaces** on the local machine:
- **Zero-MITM Proxy Bridge**: Authenticated `http`, `https`, `socks5`, and pure-Rust `ssh` tunnels without TLS interception.
- **Multi-Version C++ Fingerprint Kernel (`fingerprint-chromium`, default)**: Real side-by-side Chromium versions (`152`, `150`, `148`, `144`, `142`, `139`, etc.) with native C++ CLI switches — zero `--load-extension`, zero JS hooks, 100% consistent across Pixelscan / BrowserScan / BrowserCheak / Cloudflare Turnstile.
- **On-Demand Local CDP**: Profiles default to **Pure Manual Mode** (`automation.enabled = false`, zero CDP flags). When a profile is explicitly created or updated with `automation.enabled = true`, starting it exposes a local-only `127.0.0.1:<cdp_port>` endpoint for `Patchright`, `nodriver`, `Zendriver`, or any CDP client.

---

## 2. Service Discovery & Startup

Base URL (loopback-only): `http://127.0.0.1:17980` (configurable via `--listen`).

1. **Probe whether KuroMask is already running**:
   ```bash
   curl -sf http://127.0.0.1:17980/api/v1/health
   ```
2. **If not running**, start headless daemon mode (no GUI window required):
   ```bash
   ./kuromask --headless --listen 127.0.0.1:17980
   # Optional flags: --data-dir <path>  --chromium <path>
   ```
   Wait until `GET /api/v1/health` returns `{"status":"ok", ...}`.
3. **Verify a C++ Fingerprint Kernel is installed**:
   Check `chromium_detected: true` and `installed_fp_kernels_count >= 1` in `/api/v1/health`.
   If `installed_fp_kernels_count == 0`, install one before launching:
   - List available versions: `GET /api/v1/chromium/kernels/remote`
   - Install (async download, poll progress): `POST /api/v1/chromium/install-fp` with `{}` (latest) or `{"version":"152.0.7977.84","activate":true}`
   - Poll progress: `GET /api/v1/chromium/install-progress`

---

## 3. Standard 5-Step Agent Workflow

Always follow this exact lifecycle when automating a browser session:

1. **Create (or reuse) an isolated profile** with automation enabled:
   ```bash
   curl -sf -X POST http://127.0.0.1:17980/api/v1/profiles \
     -H 'Content-Type: application/json' \
     -d '{
       "name": "agent-task-01",
       "group": "ai-agents",
       "browser_mode": "inherit",
       "kernel_version": "auto",
       "automation_enabled": true,
       "automation_engine": "patchright",
       "proxy": {
         "enabled": false,
         "protocol": "direct"
       }
     }'
   ```
   Save `profile.profile_id` from the `201 Created` response.
   - Use `"kernel_version": "auto"` to load-balance across installed C++ kernel versions.
   - Omit `target_os` (or match host OS from `/api/v1/health.os`) — never spoof cross-OS.
   - If using a proxy, test it first via `POST /api/v1/proxy/test`.

2. **Start the profile** (runs mandatory exit-IP preflight automatically to align timezone/geo/locale before browser launch):
   ```bash
   curl -sf -X POST http://127.0.0.1:17980/api/v1/profiles/<profile_id>/start \
     -H 'Content-Type: application/json' -d '{}'
   ```
   Extract `cdp_endpoint` (e.g. `http://127.0.0.1:19222`) and `cdp_port` from the `200 OK` JSON response.
   - If the profile is already running, `POST /start` returns `409 Conflict` — call `GET /api/v1/profiles/<profile_id>/status` to read the existing `cdp_endpoint`.

3. **Drive the browser via CDP** (preferred) or built-in runner:
   - **Recommended**: Connect directly to `cdp_endpoint` using **Patchright** (`connect_over_cdp(cdp_endpoint)`) or **nodriver** (`host="127.0.0.1", port=cdp_port`).
   - **Alternative**: Call `POST /api/v1/profiles/<profile_id>/automation/run` with `{"action":"probe_stealth","url":"https://example.com","engine":"patchright","timeout_sec":30}`.

4. **Stop the profile cleanly when finished** (flushes cookies, localStorage, and saved tabs to disk):
   ```bash
   curl -sf -X POST http://127.0.0.1:17980/api/v1/profiles/<profile_id>/stop
   ```
   Always stop before exporting ZIP backups or uninstalling kernels.

5. **Optional cleanup or migration**:
   - Export full workspace backup (config + cookies + sessions): `GET /api/v1/profiles/<profile_id>/export` → `.zip`
   - Batch export: `POST /api/v1/profiles/export-batch` with `{"profile_ids":["..."]}`
   - Delete temporary profile: `DELETE /api/v1/profiles/<profile_id>` (pass `?force=true` to auto-stop first) or `POST /api/v1/profiles/batch-delete`.

---

## 4. Compact REST API Quick Reference

| Category | Method & Path | Purpose |
| :--- | :--- | :--- |
| **System** | `GET /api/v1/health` | Check daemon status, host OS/arch, active kernel, running count |
| **System** | `GET /api/v1/settings` / `PUT /api/v1/settings` | Read/update `chromium_path`, `locale`, probe endpoints |
| **Kernels** | `GET /api/v1/chromium/kernels` | List locally installed C++ fingerprint kernels |
| **Kernels** | `GET /api/v1/chromium/kernels/remote` | Fetch online catalog of downloadable kernel versions |
| **Kernels** | `POST /api/v1/chromium/install-fp` | Download & install a C++ kernel (`{version?, activate?}`) |
| **Kernels** | `GET /api/v1/chromium/install-progress` | Poll live download progress (`percent`, `speed_bps`, `eta_sec`) |
| **Profiles** | `GET /api/v1/profiles?group=&tag=&q=` | List profiles + live runtime status |
| **Profiles** | `POST /api/v1/profiles` | Create profile (`browser_mode`, `kernel_version`, `proxy`, `automation_enabled`) |
| **Profiles** | `GET / PUT / DELETE /api/v1/profiles/{id}` | Inspect, update, or delete (`?force=true`) a profile |
| **Profiles** | `POST /api/v1/profiles/{id}/clone` | Clone profile with a brand-new `fingerprint_seed` |
| **Profiles** | `POST /api/v1/profiles/{id}/validate` | Run `R01`–`R16` anti-association consistency audit |
| **Runtime** | `POST /api/v1/profiles/{id}/preflight` | Run exit-IP preflight & align timezone/geo/locale (`?apply=true`) |
| **Runtime** | `POST /api/v1/profiles/{id}/start` | Preflight + launch browser; returns `pid`, `cdp_port`, `cdp_endpoint` |
| **Runtime** | `POST /api/v1/profiles/{id}/stop` | Gracefully stop profile & flush session state |
| **Runtime** | `GET /api/v1/profiles/{id}/status` | Query running state, PID, active kernel, CDP endpoint |
| **Runtime** | `POST /api/v1/profiles/stop-all` | Stop all running profiles |
| **Automation** | `GET /api/v1/automation/engines` | Check availability of `patchright` / `nodriver` / `zendriver` runners |
| **Automation** | `POST /api/v1/profiles/{id}/automation/run` | Execute built-in automation runner action against running profile |
| **Proxy / SSH** | `POST /api/v1/proxy/test` | Live-test `http`/`https`/`socks5`/`ssh` proxy config before saving |
| **Proxy / SSH** | `POST /api/v1/profiles/batch-proxy` | Batch-assign proxy to multiple `profile_ids` |
| **Proxy / SSH** | `POST /api/v1/proxy/ssh-inspect` | Inspect remote SSH server for existing KuroMask proxies & free ports |
| **Proxy / SSH** | `POST /api/v1/proxy/ssh-deploy` | Deploy persistent `https` or `socks5` proxy over SSH (blocks duplicates) |
| **Proxy / SSH** | `POST /api/v1/proxy/ssh-uninstall` | Remove deployed proxy service & firewall rules over SSH |
| **Data** | `GET / POST /api/v1/profiles/{id}/cookies` | Export/import cookies (`?format=json|netscape`, `?replace=true|false`) |
| **Data** | `GET /api/v1/profiles/{id}/export` | Export single profile ZIP backup (must be stopped) |
| **Data** | `POST /api/v1/profiles/export-batch` | Export multi-profile migration bundle ZIP |
| **Data** | `POST /api/v1/profiles/import` | Import single or bundle ZIP (`?regenerate_seed=true|false`) |
| **Batch** | `POST /api/v1/profiles/batch-delete` | Stop & delete multiple profiles (`{"profile_ids":[...]}`) |

---

## 5. Mandatory Guardrails for AI Agents

1. **Loopback Only (`R15`)**: Never bind KuroMask to `0.0.0.0` or expose port `17980` / CDP ports outside `127.0.0.1` / `localhost` / `::1`.
2. **Respect Pure Manual Mode (`R14`)**: Never force CDP on a user's manual profile (`automation.enabled = false`). Create a dedicated agent profile or obtain explicit confirmation before toggling `automation.enabled = true`.
3. **Never Spoof Cross-OS (`R01`–`R03`)**: Keep `target_os` equal to the host OS (`macos` on macOS, `windows` on Windows, `linux` on Linux). Cross-OS spoofing causes fingerprint masking detection.
4. **Never Downgrade `kernel_version`**: Chromium SQLite databases (Cookies/Web Data) are forward-only. `PUT /api/v1/profiles/{id}` rejects kernel major-version downgrades.
5. **Do Not Bypass Preflight in Production**: `POST /start` automatically runs exit-IP preflight to keep timezone, geolocation, WebRTC IP, and locale aligned. Only pass `{"skip_preflight": true}` in offline/local-only tests.
6. **Never Bypass `R01`–`R16` Validation**: Do not append `?allow_invalid=true` when `422 Unprocessable Entity` is returned; read `validation.issues` and fix the conflicting fingerprint fields instead.
7. **Zero Credential Leakage**: Never echo, log, or commit proxy `password`, `ssh_private_key_path` contents, exported `cookies`, or user session ZIP archives.
8. **Avoid Native Dialog Endpoints**: Never call `/api/v1/dialog/*` from an AI agent — those routes open OS file pickers and return `501 Not Implemented` in `--headless` mode. Use the direct REST endpoints (`/export`, `/export-batch`, `/import`, `/cookies`) instead.

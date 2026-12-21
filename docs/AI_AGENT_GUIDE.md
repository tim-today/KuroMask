# KuroMask AI Agent Integration Guide

This guide explains how AI agents, orchestrators, MCP servers, and automation scripts control **KuroMask** programmatically through its local-only **L1 REST API** and **on-demand CDP endpoints**.

> Looking for a compact prompt/context file to drop directly into an AI coding agent? See **[AGENTS.md](../AGENTS.md)** at the repository root.

---

## Table of Contents

1. [Architecture Overview](#1-architecture-overview)
2. [Starting & Discovering KuroMask](#2-starting--discovering-kuromask)
3. [End-to-End Quickstart (curl)](#3-end-to-end-quickstart-curl)
4. [Attaching CDP Automation (Patchright / nodriver)](#4-attaching-cdp-automation-patchright--nodriver)
5. [Complete REST API Reference](#5-complete-rest-api-reference)
   - [Health, Settings & Updates](#51-health-settings--updates)
   - [Multi-Version C++ Fingerprint Kernel Library](#52-multi-version-c-fingerprint-kernel-library)
   - [Profiles CRUD & Validation](#53-profiles-crud--validation)
   - [Session Lifecycle & Preflight](#54-session-lifecycle--preflight)
   - [Built-in Automation Runner](#55-built-in-automation-runner)
   - [Proxy Testing, Batch Assignment & SSH Wizard](#56-proxy-testing-batch-assignment--ssh-wizard)
   - [Cookies & Cross-Machine ZIP Migration](#57-cookies--cross-machine-zip-migration)
6. [Designing AI Agent Tools / MCP Wrappers](#6-designing-ai-agent-tools--mcp-wrappers)
7. [Anti-Association Guardrails & Error Handling](#7-anti-association-guardrails--error-handling)

---

## 1. Architecture Overview

```text
┌────────────────────────────┐
│  AI Agent / MCP Server /   │
│  Patchright / nodriver     │
└─────────────┬──────────────┘
              │  1. Lifecycle & Fingerprint Control (HTTP JSON)
              │     http://127.0.0.1:17980/api/v1/*
              ▼
┌────────────────────────────┐       2. Local Zero-MITM Proxy Bridge
│   KuroMask Control Plane   │──────────────────┐
│  (GUI App or --headless)   │                  ▼
└─────────────┬──────────────┘       ┌─────────────────────┐
              │                      │ HTTP/HTTPS/SOCKS5/  │
              │  3. Spawns isolated  │ Pure-Rust SSH2      │
              │     C++ Kernel       └─────────────────────┘
              ▼
┌──────────────────────────────────────────────────────────┐
│  fingerprint-chromium (Isolated --user-data-dir)         │
│  • Unique deterministic C++ --fingerprint seed           │
│  • Auto-aligned Exit IP / Timezone / Geo / Locale        │
│  • On-demand 127.0.0.1:<cdp_port> (only if enabled)      │
└─────────────────────────────┬────────────────────────────┘
                              ▲
                              │  4. Direct CDP WebSocket / HTTP
                              │     (Patchright / nodriver / Zendriver)
```

Key design properties for AI agents:
- **Both GUI and `--headless` expose the exact same REST API** on `127.0.0.1:17980`. An agent can collaborate with a human viewing the desktop studio, or run completely headless on a workstation/server.
- **No extension injection**: In default `inherit` mode with `fingerprint-chromium`, KuroMask passes native C++ CLI flags (`--fingerprint`, `--fingerprint-platform`, `--fingerprint-hardware-concurrency`, etc.) with zero `--load-extension` and zero JS prototype patching.
- **Launch mutex**: Concurrent `POST /start` calls on the same `profile_id` are rejected with `409 Conflict` so parallel agent tool calls cannot corrupt a profile directory.

---

## 2. Starting & Discovering KuroMask

### Check if KuroMask is already running

```bash
curl -sf http://127.0.0.1:17980/api/v1/health
```

Example response:
```json
{
  "status": "ok",
  "version": "1.3.3",
  "os": "macos",
  "arch": "arm64",
  "listen_addr": "127.0.0.1:17980",
  "data_dir": "/Users/you/Library/Application Support/KuroMask",
  "locale": "en-US",
  "chromium_detected": true,
  "chromium_is_branded_chrome": false,
  "chromium_is_fp_chromium": true,
  "browser_engine_kind": "fingerprint_chromium",
  "active_kernel_version": "152.0.7977.84",
  "installed_fp_kernels_count": 2,
  "running_count": 0
}
```

### Start headless daemon (when not already running)

```bash
./kuromask --headless \
  --listen 127.0.0.1:17980 \
  --data-dir "$HOME/.kuromask-agent"
```

CLI options:
| Flag | Default | Description |
| :--- | :--- | :--- |
| `--headless` | `false` | Run local API + Web UI without opening a native desktop window |
| `--listen <addr>` | `127.0.0.1:17980` | Loopback bind address (`127.0.0.1`, `localhost`, or `::1` strictly enforced) |
| `--data-dir <path>` | OS app data dir | Directory storing profiles, kernels, cookies, and `app_config.json` |
| `--chromium <path>` | Auto-detected | Optional override for default browser binary |

> **Important**: Never call `/api/v1/dialog/*` routes from an AI agent. They trigger native OS file pickers and return `501 Not Implemented` in `--headless` mode.

---

## 3. End-to-End Quickstart (curl)

```bash
BASE="http://127.0.0.1:17980"

# 1. Verify health & kernel availability
curl -sf "$BASE/api/v1/health" | jq '{version, os, arch, browser_engine_kind, installed_fp_kernels_count}'

# 2. (Only if installed_fp_kernels_count == 0) Download latest C++ fingerprint kernel
curl -sf -X POST "$BASE/api/v1/chromium/install-fp" -H 'Content-Type: application/json' -d '{"activate":true}'

# 3. Create an automation-enabled profile with auto-rotated C++ kernel version
PROFILE_ID=$(curl -sf -X POST "$BASE/api/v1/profiles" \
  -H 'Content-Type: application/json' \
  -d '{
    "name": "research-agent-01",
    "group": "agents",
    "tags": ["automation", "ephemeral"],
    "browser_mode": "inherit",
    "kernel_version": "auto",
    "automation_enabled": true,
    "automation_engine": "patchright",
    "proxy": {
      "enabled": false,
      "protocol": "direct"
    }
  }' | jq -r '.profile.profile_id')

echo "Created profile: $PROFILE_ID"

# 4. Launch browser (automatically runs exit-IP preflight & aligns timezone/geo/locale)
START_RESP=$(curl -sf -X POST "$BASE/api/v1/profiles/$PROFILE_ID/start" \
  -H 'Content-Type: application/json' -d '{}')

CDP_ENDPOINT=$(echo "$START_RESP" | jq -r '.cdp_endpoint')
CDP_PORT=$(echo "$START_RESP" | jq -r '.cdp_port')
echo "Browser ready at $CDP_ENDPOINT (port $CDP_PORT)"

# 5. Inspect CDP targets directly
curl -sf "$CDP_ENDPOINT/json/version" | jq '{Browser, webSocketDebuggerUrl}'

# 6. Gracefully stop the profile (persists cookies & open tabs)
curl -sf -X POST "$BASE/api/v1/profiles/$PROFILE_ID/stop" | jq .
```

---

## 4. Attaching CDP Automation (Patchright / nodriver)

Once `POST /api/v1/profiles/{id}/start` returns `cdp_endpoint` and `cdp_port`, connect your agent's browser driver directly to that local endpoint.

### Option A: Python + Patchright (Recommended)

```python
import asyncio
import httpx
from patchright.async_api import async_playwright

BASE = "http://127.0.0.1:17980"

async def run_agent_task(profile_id: str, target_url: str):
    async with httpx.AsyncClient(timeout=60.0) as client:
        # 1. Start profile (runs preflight + spawns isolated fingerprint-chromium)
        resp = await client.post(f"{BASE}/api/v1/profiles/{profile_id}/start", json={})
        if resp.status_code == 409:
            status = (await client.get(f"{BASE}/api/v1/profiles/{profile_id}/status")).json()
        else:
            resp.raise_for_status()
            status = resp.json()

        cdp_endpoint = status["cdp_endpoint"]
        assert cdp_endpoint, "Enable automation.enabled=true on this profile first"

        # 2. Attach Patchright over local CDP (keeps KuroMask fingerprint, proxy & cookies)
        try:
            async with async_playwright() as p:
                browser = await p.chromium.connect_over_cdp(cdp_endpoint)
                context = browser.contexts[0] if browser.contexts else await browser.new_context()
                page = context.pages[0] if context.pages else await context.new_page()

                await page.goto(target_url, wait_until="domcontentloaded")
                title = await page.title()
                print(f"[{profile_id}] Title: {title}")

                # Disconnect client without killing browser prematurely; let KuroMask stop cleanly
                await browser.close()
        finally:
            # 3. Stop cleanly through KuroMask so tabs, cookies & proxy bridge shut down cleanly
            await client.post(f"{BASE}/api/v1/profiles/{profile_id}/stop")

asyncio.run(run_agent_task("<profile_id>", "https://example.com"))
```

### Option B: Python + nodriver

```python
import asyncio
import httpx
import nodriver as uc

BASE = "http://127.0.0.1:17980"

async def run_with_nodriver(profile_id: str, target_url: str):
    async with httpx.AsyncClient(timeout=60.0) as client:
        resp = await client.post(f"{BASE}/api/v1/profiles/{profile_id}/start", json={})
        resp.raise_for_status()
        cdp_port = resp.json()["cdp_port"]

        try:
            browser = await uc.start(host="127.0.0.1", port=cdp_port)
            tab = await browser.get(target_url)
            await tab.sleep(2)
            print(await tab.evaluate("document.title"))
        finally:
            await client.post(f"{BASE}/api/v1/profiles/{profile_id}/stop")

asyncio.run(run_with_nodriver("<profile_id>", "https://example.com"))
```

### Option C: Built-in Automation Runner API

If `patchright`, `nodriver`, or `zendriver` runner scripts are installed (check `GET /api/v1/automation/engines`), an agent can invoke actions without writing Python code:

```bash
curl -sf -X POST "http://127.0.0.1:17980/api/v1/profiles/$PROFILE_ID/automation/run" \
  -H 'Content-Type: application/json' \
  -d '{
    "engine": "patchright",
    "action": "probe_stealth",
    "url": "https://example.com",
    "timeout_sec": 30
  }'
```

---

## 5. Complete REST API Reference

All endpoints live under `http://127.0.0.1:17980` and return JSON (except ZIP/Netscape cookie downloads).

### 5.1 Health, Settings & Updates

| Endpoint | Method | Description |
| :--- | :--- | :--- |
| `/api/v1/health` | `GET` | Daemon status, version, host `os`/`arch`, active kernel version, installed kernel count, `running_count` |
| `/api/v1/settings` | `GET` | Current `AppConfig` (`listen_addr`, `data_dir`, `chromium_path`, `locale`, `probe_endpoints`, `preflight_timeout_sec`) |
| `/api/v1/settings` | `PUT` | Update `AppConfig` fields |
| `/api/v1/update/check` | `GET` | Check GitHub latest release (`?refresh=true` bypasses 30m cache) |
| `/api/v1/presets` | `GET` | List built-in hardware/OS fingerprint presets |
| `/api/v1/fingerprint/providers` | `GET` | List fingerprint generator providers |
| `/api/v1/fingerprint/generate` | `POST` | Preview a freshly generated profile config without saving (`{provider?, preset_id?, target_os?, name?, group?}`) |
| `/api/v1/fingerprint/seed` | `POST` | Generate a new unique hex `fingerprint_seed` |

### 5.2 Multi-Version C++ Fingerprint Kernel Library

| Endpoint | Method | Request Body | Description |
| :--- | :--- | :--- | :--- |
| `/api/v1/chromium/kernels` | `GET` | — | List all locally installed C++ kernels + `active_version` & `active_path` |
| `/api/v1/chromium/kernels/remote` | `GET` | Query: `?refresh=true` | Fetch online catalog of downloadable `fingerprint-chromium` releases for the host OS/arch |
| `/api/v1/chromium/install-fp` | `POST` | `{"version?":"152.0.7977.84","asset_name?":"...","direct_url?":"...","activate?":true}` | Download & install a C++ kernel version (empty `{}` installs latest) |
| `/api/v1/chromium/install-progress` | `GET` | — | Live progress snapshot (`active`, `stage`, `percent`, `downloaded_bytes`, `total_bytes`, `speed_bps`, `eta_sec`, `source`) |
| `/api/v1/chromium/kernels/activate` | `POST` | `{"version":"152.0.7977.84"}` | Set global default active C++ kernel |
| `/api/v1/chromium/kernels/uninstall` | `POST` | `{"version":"148.0.7778.215"}` | Uninstall a kernel version (returns `409` if any profile is running) |
| `/api/v1/chromium/kernels/register-custom` | `POST` | `{"version":"146.0.7680.153","path":"/path/to/Chromium"}` | Register an existing local C++ fingerprint Chromium binary |
| `/api/v1/chromium/detect` | `POST` | — | Auto-detect local Chromium/Chrome binaries |

### 5.3 Profiles CRUD & Validation

| Endpoint | Method | Description |
| :--- | :--- | :--- |
| `/api/v1/profiles` | `GET` | List profiles with live `status`. Supports `?group=`, `?tag=`, `?q=` |
| `/api/v1/profiles` | `POST` | Create a profile (returns `201 Created` or `422` if consistency validation blocks) |
| `/api/v1/profiles/{id}` | `GET` | Get full `profile`, live `status`, and `validation` report |
| `/api/v1/profiles/{id}` | `PUT` | Replace/update full `ProfileConfig` (enforces forward-only `kernel_version` guard) |
| `/api/v1/profiles/{id}` | `DELETE` | Delete profile (`?force=true` stops running browser before deleting) |
| `/api/v1/profiles/{id}/clone` | `POST` | Clone profile with a brand-new `fingerprint_seed` (`{"name?":"new-name"}`) |
| `/api/v1/profiles/{id}/validate` | `POST` | Run `R01`–`R16` consistency validator without mutating |
| `/api/v1/profiles/batch-delete` | `POST` | Stop & delete multiple profiles (`{"profile_ids":["id1","id2"]}`) |

**`POST /api/v1/profiles` shorthand payload**:
```json
{
  "name": "worker-us-01",
  "group": "research",
  "tags": ["us", "cdp"],
  "notes": "Created by AI agent",
  "browser_mode": "inherit",
  "kernel_version": "auto",
  "automation_enabled": true,
  "automation_engine": "patchright",
  "builtin_translate_enabled": false,
  "proxy": {
    "enabled": true,
    "protocol": "socks5",
    "host": "203.0.113.10",
    "port": 1080,
    "username": "user",
    "password": "secret",
    "local_bridge_enabled": true,
    "tls_mitm_forbidden": true,
    "remote_dns": true
  }
}
```
- `browser_mode`: `"inherit"` (default, C++ Fingerprint Kernel) or `"system_chrome"` (Official Google Chrome; no fingerprint diff, Cookie/Storage/IP isolation only).
- `kernel_version`: `""` (follow global active), `"auto"` (pick least-used installed version), or exact version string (e.g. `"152.0.7977.84"`).
- `proxy.protocol`: `"direct"`, `"http"`, `"https"`, `"socks5"`, or `"ssh"`. For HTTPS proxies with a self-signed certificate, set `tls_cert_sha256` to the leaf DER SHA-256 fingerprint. For SSH tunnels, set `username` and either `password` or `ssh_private_key_path`.

### 5.4 Session Lifecycle & Preflight

| Endpoint | Method | Request Body | Description |
| :--- | :--- | :--- | :--- |
| `/api/v1/profiles/{id}/preflight` | `POST` | Query: `?apply=true` (default) | Probe exit IP and optionally save aligned timezone/geo/locale to profile |
| `/api/v1/profiles/{id}/start` | `POST` | `{"skip_preflight": false}` | Run preflight + validation + launch browser; returns `SessionStatus` |
| `/api/v1/profiles/{id}/stop` | `POST` | — | Gracefully terminate browser & local proxy bridge |
| `/api/v1/profiles/{id}/status` | `GET` | — | Inspect `SessionStatus` (`running`, `starting`, `pid`, `launch_engine`, `launch_kernel_version`, `proxy_bridge_addr`, `cdp_port`, `cdp_endpoint`, `preflight`) |
| `/api/v1/profiles/{id}/test-google` | `POST` | — | Verify HTTPS reachability strictly through the running session's local proxy bridge |
| `/api/v1/profiles/stop-all` | `POST` | — | Stop every running browser session |

**Key `SessionStatus` fields returned by `POST /start` and `GET /status`**:
```json
{
  "profile_id": "prof_01abc...",
  "running": true,
  "starting": false,
  "pid": 48210,
  "started_at": "2026-12-21T18:30:00+08:00",
  "launch_engine": "fingerprint_chromium",
  "launch_kernel_version": "152.0.7977.84",
  "proxy_bridge_addr": "127.0.0.1:53120",
  "automation_mode": true,
  "automation_engine": "patchright",
  "cdp_port": 19222,
  "cdp_endpoint": "http://127.0.0.1:19222"
}
```

### 5.5 Built-in Automation Runner

| Endpoint | Method | Description |
| :--- | :--- | :--- |
| `/api/v1/automation/engines` | `GET` | List `patchright`, `nodriver`, `zendriver` runner script availability & install commands |
| `/api/v1/profiles/{id}/automation/run` | `POST` | Body: `{"action":"probe_stealth","url":"https://...","engine":"patchright","timeout_sec":30}` |

### 5.6 Proxy Testing, Batch Assignment & SSH Wizard

| Endpoint | Method | Description |
| :--- | :--- | :--- |
| `/api/v1/proxy/test` | `POST` | Test a `ProxyConfig` live before attaching to any profile (`{protocol, host, port, username?, password?, ssh_private_key_path?, tls_cert_sha256?}`) |
| `/api/v1/profiles/batch-proxy` | `POST` | Assign one `proxy` config to multiple profiles (`{"profile_ids":[...],"proxy":{...}}`); automatically clears stale exit-IP cache |
| `/api/v1/proxy/ssh-inspect` | `POST` | Inspect remote Linux server over SSH for existing KuroMask proxies & free TCP ports |
| `/api/v1/proxy/ssh-deploy` | `POST` | Deploy persistent `https` (`http+tls`) or `socks5` proxy over SSH (`systemd` + GOST v3); returns `409 Conflict` if a managed proxy already exists |
| `/api/v1/proxy/ssh-uninstall` | `POST` | Uninstall deployed proxy service(s) & clean firewall rules over SSH |

### 5.7 Cookies & Cross-Machine ZIP Migration

| Endpoint | Method | Description |
| :--- | :--- | :--- |
| `/api/v1/profiles/{id}/cookies` | `GET` | Export cookies (`?format=json` Cookie-Editor JSON or `?format=netscape`) |
| `/api/v1/profiles/{id}/cookies` | `POST` | Import raw JSON or Netscape cookie text (`?format=json\|netscape&replace=true\|false`) |
| `/api/v1/profiles/{id}/export` | `GET` | Download single-profile backup `.zip` (profile must be stopped) |
| `/api/v1/profiles/export-batch` | `POST` | Body: `{"profile_ids":[...]}` → returns multi-profile migration bundle `.zip` |
| `/api/v1/profiles/import` | `POST` | Body: raw `.zip` bytes (`?regenerate_seed=true\|false`) → imports single or multi-profile bundle |

---

## 6. Designing AI Agent Tools / MCP Wrappers

When exposing KuroMask to an LLM via Function Calling or an MCP Server, wrap the REST API into **8 high-level, idempotent tools** rather than exposing raw low-level endpoints:

1. `kuromask_health()` → Calls `GET /api/v1/health` + `GET /api/v1/chromium/kernels`. Verifies daemon & installed kernels.
2. `kuromask_list_profiles(group?, query?)` → Calls `GET /api/v1/profiles`. Returns compact summaries (`profile_id`, `name`, `kernel_version`, `running`, `automation_mode`, `last_country_code`).
3. `kuromask_create_profile(name, group?, proxy?, kernel_version="auto", automation_enabled=true)` → Optionally calls `POST /api/v1/proxy/test` first, then `POST /api/v1/profiles`.
4. `kuromask_start_session(profile_id)` → Calls `POST /api/v1/profiles/{id}/start`; on `409`, falls back to `GET /status` and returns `{cdp_endpoint, cdp_port, exit_ip, timezone}`.
5. `kuromask_stop_session(profile_id)` → Calls `POST /api/v1/profiles/{id}/stop`.
6. `kuromask_clone_profile(profile_id, new_name)` → Calls `POST /api/v1/profiles/{id}/clone` to branch an environment with a fresh fingerprint seed.
7. `kuromask_batch_proxy(profile_ids, proxy)` → Tests proxy first, then calls `POST /api/v1/profiles/batch-proxy`.
8. `kuromask_delete_profiles(profile_ids)` → Calls `POST /api/v1/profiles/batch-delete` (always require confirmation for non-ephemeral user profiles).

> **Tip**: Strip `password`, `ssh_private_key_path`, and cookie values from tool outputs returned to the LLM context window to prevent accidental secret leakage in transcripts or logs.

---

## 7. Anti-Association Guardrails & Error Handling

### HTTP Status Code Matrix

| Status | Meaning | Recommended Agent Action |
| :--- | :--- | :--- |
| `200` / `201` | Success | Proceed with returned `profile` / `SessionStatus` |
| `400 Bad Request` | Malformed JSON, missing `host`/`port`, or invalid format | Fix request payload fields and retry |
| `403 Forbidden` | `automation/run` called on a Pure Manual profile (`automation.enabled = false`) | Do not force-enable silently on user profiles; use an automation-enabled profile |
| `404 Not Found` | Unknown `profile_id` or uninstalled `kernel_version` | Re-list profiles (`GET /api/v1/profiles`) or kernels (`GET /api/v1/chromium/kernels`) |
| `409 Conflict` | Profile already running/starting, export/uninstall attempted while running, or duplicate SSH proxy | Query `GET /status` if starting; call `POST /stop` before export/delete; reuse existing SSH proxy |
| `422 Unprocessable Entity` | Blocked by `R01`–`R16` consistency validator (e.g. cross-OS mismatch, duplicate seed, WebRTC/proxy conflict) | Inspect `validation.issues[]` and resolve the conflicting config fields — never blindly pass `?allow_invalid=true` |
| `501 Not Implemented` | `/api/v1/dialog/*` called in `--headless` mode | Switch to direct REST endpoints (`/export`, `/import`, `/cookies`) |
| `502 Bad Gateway` | Proxy unreachable, exit-IP preflight timeout, or kernel download network failure | Test proxy (`POST /api/v1/proxy/test`), verify proxy credentials/network, or retry |

### Core Anti-Association Rules for Automated Agents

- **One persona = one persistent profile**: Reuse the same `profile_id` for recurring sessions to preserve cookies, storage, saved tabs, and deterministic fingerprint hashes.
- **Scale horizontally with multiple kernels**: Install 2–4 C++ fingerprint kernel versions (`GET /api/v1/chromium/kernels/remote` → `POST /install-fp`) and create profiles with `"kernel_version": "auto"` so parallel agent workers differ at the real Chromium C++/BoringSSL/V8 level.
- **Never downgrade a profile's kernel**: Upgrading a profile's `kernel_version` is supported; downgrading is blocked by `Store::update` to protect Chromium SQLite profile storage.
- **Always stop cleanly**: Use `POST /api/v1/profiles/{id}/stop` instead of `kill -9` so Chromium flushes session tabs and cookies cleanly and KuroMask releases the local proxy bridge port.

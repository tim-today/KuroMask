use crate::automation::{AutomationController, RunRequest};
use crate::config::{AppConfig, ProfileConfig, ProxyConfig};
use crate::fingerprint::validator::{validate, ValidationContext};
use crate::fingerprint::{GenerateOptions, Registry};
use crate::platform::PlatformAdapter;
use crate::proxy::{apply_preflight_to_profile, run_preflight};
use crate::runtime::{RuntimeManager, StartOptions};
use crate::storage::cookies::{
    format_cookie_editor_json, format_netscape_cookies, parse_cookie_editor_json,
    parse_netscape_cookies,
};
use crate::storage::{ListFilter, Store, StoreError};
use axum::body::Bytes;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct AppState {
    pub app_cfg: Arc<RwLock<AppConfig>>,
    pub adapter: Arc<dyn PlatformAdapter>,
    pub store: Arc<Store>,
    pub fp_reg: Arc<Registry>,
    pub rt_mgr: Arc<RuntimeManager>,
    pub auto_ctl: Arc<AutomationController>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/health", get(handle_health))
        .route("/api/v1/presets", get(handle_presets))
        .route("/api/v1/fingerprint/providers", get(handle_providers))
        .route("/api/v1/fingerprint/generate", post(handle_generate_fp))
        .route("/api/v1/automation/engines", get(handle_engines))
        .route(
            "/api/v1/profiles",
            get(handle_list_profiles).post(handle_create_profile),
        )
        .route("/api/v1/profiles/import", post(handle_import_zip))
        .route(
            "/api/v1/profiles/{id}",
            get(handle_get_profile)
                .put(handle_update_profile)
                .delete(handle_delete_profile),
        )
        .route("/api/v1/profiles/{id}/clone", post(handle_clone_profile))
        .route(
            "/api/v1/profiles/{id}/validate",
            post(handle_validate_profile),
        )
        .route(
            "/api/v1/profiles/{id}/preflight",
            post(handle_preflight_profile),
        )
        .route("/api/v1/profiles/{id}/start", post(handle_start_profile))
        .route("/api/v1/profiles/{id}/stop", post(handle_stop_profile))
        .route("/api/v1/profiles/{id}/status", get(handle_profile_status))
        .route(
            "/api/v1/profiles/{id}/automation/run",
            post(handle_run_automation),
        )
        .route("/api/v1/profiles/{id}/export", get(handle_export_zip))
        .route(
            "/api/v1/profiles/{id}/cookies",
            get(handle_export_cookies).post(handle_import_cookies),
        )
        .with_state(state)
}

async fn handle_health(State(st): State<AppState>) -> impl IntoResponse {
    let cfg = st.app_cfg.read().unwrap().clone();
    let chromium = st.rt_mgr.resolve_chromium_path();
    Json(json!({
        "status": "ok",
        "version": "1.0.0",
        "os": st.adapter.os_name(),
        "arch": st.adapter.arch_name(),
        "listen_addr": cfg.listen_addr,
        "data_dir": cfg.data_dir,
        "locale": cfg.locale,
        "host_cjk_fonts": st.adapter.host_cjk_fallback_fonts(),
        "chromium_detected": chromium.is_ok(),
        "chromium_path": chromium.map(|p| p.display().to_string()).unwrap_or_default(),
        "running_count": st.rt_mgr.running_count(),
    }))
}

async fn handle_presets(State(st): State<AppState>) -> impl IntoResponse {
    Json(json!({ "presets": st.fp_reg.list_presets() }))
}

async fn handle_providers(State(st): State<AppState>) -> impl IntoResponse {
    Json(json!({ "providers": st.fp_reg.list_providers() }))
}

async fn handle_engines(State(st): State<AppState>) -> impl IntoResponse {
    Json(json!({ "engines": st.auto_ctl.list_engines() }))
}

#[derive(Deserialize)]
struct GenerateFpReq {
    #[serde(default)]
    provider: String,
    #[serde(default)]
    preset_id: String,
    #[serde(default)]
    target_os: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    group: String,
}

async fn handle_generate_fp(
    State(st): State<AppState>,
    Json(req): Json<GenerateFpReq>,
) -> Response {
    let cjk = st.adapter.host_cjk_fallback_fonts();
    let opts = GenerateOptions {
        name: req.name,
        group: req.group,
        preset_id: req.preset_id,
        target_os: req.target_os,
        host_os: st.adapter.os_name().to_string(),
        host_cjk_fonts: cjk.clone(),
        ..Default::default()
    };
    match st.fp_reg.generate(&req.provider, &opts).await {
        Ok(cfg) => {
            let report = validate(
                &cfg,
                &ValidationContext {
                    host_os: st.adapter.os_name(),
                    host_cjk_fonts: &cjk,
                    ..Default::default()
                },
            );
            (
                StatusCode::OK,
                Json(json!({ "profile": cfg, "validation": report })),
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn handle_list_profiles(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let filter = ListFilter {
        group: q.get("group").cloned().unwrap_or_default(),
        tag: q.get("tag").cloned().unwrap_or_default(),
        query: q.get("q").cloned().unwrap_or_default(),
    };
    match st.store.list(&filter) {
        Ok(list) => {
            let items: Vec<Value> = list
                .into_iter()
                .map(|p| {
                    let status = st.rt_mgr.status(&p.profile_id);
                    json!({ "profile": p, "status": status })
                })
                .collect();
            (
                StatusCode::OK,
                Json(json!({ "total": items.len(), "items": items })),
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize)]
struct CreateProfileReq {
    #[serde(default)]
    provider: String,
    #[serde(default)]
    preset_id: String,
    #[serde(default)]
    target_os: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    group: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    notes: String,
    proxy: Option<ProxyConfig>,
    builtin_translate_enabled: Option<bool>,
    automation_enabled: Option<bool>,
    #[serde(default)]
    automation_engine: String,
    profile: Option<ProfileConfig>,
}

async fn handle_create_profile(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
    Json(raw): Json<Value>,
) -> Response {
    let cjk = st.adapter.host_cjk_fallback_fonts();
    let mut cfg: ProfileConfig = if raw.get("os_and_ua").is_some() {
        match serde_json::from_value(raw) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, format!("invalid profile json: {e}")),
        }
    } else {
        let req: CreateProfileReq = match serde_json::from_value(raw) {
            Ok(r) => r,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, format!("invalid request: {e}")),
        };
        let mut generated = if let Some(p) = req.profile {
            p
        } else {
            let opts = GenerateOptions {
                name: req.name,
                group: req.group,
                tags: req.tags,
                notes: req.notes,
                preset_id: req.preset_id,
                target_os: req.target_os,
                host_os: st.adapter.os_name().to_string(),
                host_cjk_fonts: cjk.clone(),
            };
            match st.fp_reg.generate(&req.provider, &opts).await {
                Ok(c) => c,
                Err(e) => return err_json(StatusCode::BAD_REQUEST, e.to_string()),
            }
        };
        if let Some(px) = req.proxy {
            generated.network_and_proxy.proxy = px;
        }
        if let Some(en) = req.builtin_translate_enabled {
            generated.extension_preset.builtin_translate.enabled = en;
        }
        if let Some(ae) = req.automation_enabled {
            generated.automation.enabled = ae;
        }
        if !req.automation_engine.is_empty() {
            generated.automation.engine = req.automation_engine;
        }
        generated
    };

    if let Err(e) = cfg.ensure_defaults(st.adapter.os_name(), &cjk) {
        return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let seeds = st.store.all_seeds(&cfg.profile_id).unwrap_or_default();
    let report = validate(
        &cfg,
        &ValidationContext {
            host_os: st.adapter.os_name(),
            host_cjk_fonts: &cjk,
            existing_seeds: Some(&seeds),
            ..Default::default()
        },
    );
    let allow_invalid = q.get("allow_invalid").map(|s| s == "true").unwrap_or(false);
    if report.blocked && !allow_invalid {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "error": "Profile failed anti-association consistency validation",
                "validation": report,
            })),
        )
            .into_response();
    }

    match st.store.create(&cfg) {
        Ok(created) => (
            StatusCode::CREATED,
            Json(json!({ "profile": created, "validation": report })),
        )
            .into_response(),
        Err(StoreError::AlreadyExists(id)) => {
            err_json(StatusCode::CONFLICT, format!("profile already exists: {id}"))
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_get_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    match st.store.get(&id) {
        Ok(cfg) => {
            let cjk = st.adapter.host_cjk_fallback_fonts();
            let seeds = st.store.all_seeds(&id).unwrap_or_default();
            let report = validate(
                &cfg,
                &ValidationContext {
                    host_os: st.adapter.os_name(),
                    host_cjk_fonts: &cjk,
                    existing_seeds: Some(&seeds),
                    ..Default::default()
                },
            );
            (
                StatusCode::OK,
                Json(json!({
                    "profile": cfg,
                    "status": st.rt_mgr.status(&id),
                    "validation": report,
                })),
            )
                .into_response()
        }
        Err(StoreError::NotFound(_)) => err_json(StatusCode::NOT_FOUND, "profile not found".into()),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_update_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
    Json(mut cfg): Json<ProfileConfig>,
) -> Response {
    cfg.profile_id = id.clone();
    let cjk = st.adapter.host_cjk_fallback_fonts();
    if let Err(e) = cfg.ensure_defaults(st.adapter.os_name(), &cjk) {
        return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    }
    let seeds = st.store.all_seeds(&id).unwrap_or_default();
    let report = validate(
        &cfg,
        &ValidationContext {
            host_os: st.adapter.os_name(),
            host_cjk_fonts: &cjk,
            existing_seeds: Some(&seeds),
            ..Default::default()
        },
    );
    let allow_invalid = q.get("allow_invalid").map(|s| s == "true").unwrap_or(false);
    if report.blocked && !allow_invalid {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "error": "Update blocked by consistency rules",
                "validation": report,
            })),
        )
            .into_response();
    }
    match st.store.update(&cfg) {
        Ok(updated) => (
            StatusCode::OK,
            Json(json!({ "profile": updated, "validation": report })),
        )
            .into_response(),
        Err(StoreError::NotFound(_)) => err_json(StatusCode::NOT_FOUND, "profile not found".into()),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_delete_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if st.rt_mgr.status(&id).running {
        if q.get("force").map(|s| s == "true").unwrap_or(false) {
            let _ = st.rt_mgr.stop(&id);
        } else {
            return err_json(
                StatusCode::CONFLICT,
                "profile is running; stop first or pass ?force=true".into(),
            );
        }
    }
    match st.store.delete(&id) {
        Ok(()) => (StatusCode::OK, Json(json!({ "deleted": id }))).into_response(),
        Err(StoreError::NotFound(_)) => err_json(StatusCode::NOT_FOUND, "profile not found".into()),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

#[derive(Deserialize, Default)]
struct CloneReq {
    #[serde(default)]
    name: String,
}

async fn handle_clone_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    body: Option<Json<CloneReq>>,
) -> Response {
    let name = body.map(|b| b.0.name).unwrap_or_default();
    match st
        .store
        .clone_profile(&id, if name.is_empty() { None } else { Some(&name) })
    {
        Ok(cloned) => (StatusCode::CREATED, Json(json!({ "profile": cloned }))).into_response(),
        Err(StoreError::NotFound(_)) => {
            err_json(StatusCode::NOT_FOUND, "source profile not found".into())
        }
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_validate_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let cfg = match st.store.get(&id) {
        Ok(c) => c,
        Err(StoreError::NotFound(_)) => {
            return err_json(StatusCode::NOT_FOUND, "profile not found".into())
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let cjk = st.adapter.host_cjk_fallback_fonts();
    let seeds = st.store.all_seeds(&id).unwrap_or_default();
    let report = validate(
        &cfg,
        &ValidationContext {
            host_os: st.adapter.os_name(),
            host_cjk_fonts: &cjk,
            existing_seeds: Some(&seeds),
            ..Default::default()
        },
    );
    (StatusCode::OK, Json(report)).into_response()
}

async fn handle_preflight_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let mut cfg = match st.store.get(&id) {
        Ok(c) => c,
        Err(StoreError::NotFound(_)) => {
            return err_json(StatusCode::NOT_FOUND, "profile not found".into())
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let (default_eps, timeout_sec) = {
        let ac = st.app_cfg.read().unwrap();
        (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
    };
    let eps = if cfg.network_and_proxy.ip_preflight.probe_endpoints.is_empty() {
        default_eps
    } else {
        cfg.network_and_proxy.ip_preflight.probe_endpoints.clone()
    };
    match run_preflight(&cfg.network_and_proxy.proxy, &eps, timeout_sec).await {
        Ok(mut res) => {
            if q.get("apply").map(|s| s != "false").unwrap_or(true) {
                apply_preflight_to_profile(&mut cfg, &mut res);
                let _ = st.store.update(&cfg);
            }
            (
                StatusCode::OK,
                Json(json!({ "preflight": res, "profile": cfg })),
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn handle_start_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    body: Option<Json<StartOptions>>,
) -> Response {
    let opts = body.map(|b| b.0).unwrap_or_default();
    match st.rt_mgr.start(&id, opts).await {
        Ok(status) => (StatusCode::OK, Json(status)).into_response(),
        Err((msg, status)) => {
            let code = if msg.contains("not found") {
                StatusCode::NOT_FOUND
            } else if msg.contains("already running") {
                StatusCode::CONFLICT
            } else if status
                .as_ref()
                .and_then(|s| s.validation.as_ref())
                .map(|v| v.blocked)
                .unwrap_or(false)
            {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::BAD_GATEWAY
            };
            (code, Json(json!({ "error": msg, "status": status }))).into_response()
        }
    }
}

async fn handle_stop_profile(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    match st.rt_mgr.stop(&id) {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "profile_id": id, "running": false })),
        )
            .into_response(),
        Err(e) => err_json(StatusCode::CONFLICT, e.to_string()),
    }
}

async fn handle_profile_status(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if st.store.get(&id).is_err() {
        return err_json(StatusCode::NOT_FOUND, "profile not found".into());
    }
    (StatusCode::OK, Json(st.rt_mgr.status(&id))).into_response()
}

async fn handle_run_automation(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    body: Option<Json<RunRequest>>,
) -> Response {
    let cfg = match st.store.get(&id) {
        Ok(c) => c,
        Err(StoreError::NotFound(_)) => {
            return err_json(StatusCode::NOT_FOUND, "profile not found".into())
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let status = st.rt_mgr.status(&id);
    let req = body.map(|b| b.0).unwrap_or_default();
    match st.auto_ctl.run(&cfg, &status, &req).await {
        Ok(res) if res.ok => (StatusCode::OK, Json(res)).into_response(),
        Ok(res) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": res.error, "result": res })),
        )
            .into_response(),
        Err(e) => {
            let code = if !cfg.automation.enabled {
                StatusCode::FORBIDDEN
            } else if !status.running {
                StatusCode::CONFLICT
            } else {
                StatusCode::BAD_GATEWAY
            };
            err_json(code, e.to_string())
        }
    }
}

async fn handle_export_zip(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    if st.rt_mgr.status(&id).running {
        return err_json(
            StatusCode::CONFLICT,
            "Stop the running profile before exporting ZIP backup".into(),
        );
    }
    match st.store.export_zip_bytes(&id) {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/zip".to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{}-backup.zip\"", id),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => err_json(StatusCode::NOT_FOUND, e.to_string()),
    }
}

async fn handle_import_zip(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    let regen = q
        .get("regenerate_seed")
        .map(|s| s == "true")
        .unwrap_or(false);
    match st.store.import_zip_bytes(&body, regen) {
        Ok(imported) => (StatusCode::CREATED, Json(json!({ "profile": imported }))).into_response(),
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn handle_export_cookies(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let cookies = match st.store.load_profile_cookies(&id) {
        Ok(c) => c,
        Err(StoreError::NotFound(_)) => {
            return err_json(StatusCode::NOT_FOUND, "profile not found".into())
        }
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    };
    let fmt = q
        .get("format")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "json".to_string());
    if fmt == "netscape" {
        let text = format_netscape_cookies(&cookies);
        return (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            text,
        )
            .into_response();
    }
    match format_cookie_editor_json(&cookies) {
        Ok(text) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
            text,
        )
            .into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_import_cookies(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    let raw = String::from_utf8_lossy(&body);
    let trimmed = raw.trim();
    let fmt = q
        .get("format")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| {
            if trimmed.starts_with('[') {
                "json".to_string()
            } else {
                "netscape".to_string()
            }
        });
    let parsed = match fmt.as_str() {
        "json" | "cookie-editor" => parse_cookie_editor_json(trimmed),
        "netscape" => parse_netscape_cookies(&raw),
        _ => return err_json(StatusCode::BAD_REQUEST, "format must be json or netscape".into()),
    };
    let entries = match parsed {
        Ok(v) => v,
        Err(e) => return err_json(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let imported = entries.len();
    let replace = q.get("replace").map(|s| s == "true").unwrap_or(false);
    match st.store.save_profile_cookies(&id, entries, replace) {
        Ok(total) => (
            StatusCode::OK,
            Json(json!({
                "profile_id": id,
                "imported": imported,
                "total": total,
                "format": fmt,
            })),
        )
            .into_response(),
        Err(StoreError::NotFound(_)) => err_json(StatusCode::NOT_FOUND, "profile not found".into()),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

fn err_json(code: StatusCode, msg: String) -> Response {
    (code, Json(json!({ "error": msg }))).into_response()
}

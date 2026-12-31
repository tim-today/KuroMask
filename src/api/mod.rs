use crate::automation::{AutomationController, RunRequest};
use crate::config::{generate_hex_seed, save_app_config, AppConfig, ProfileConfig, ProxyConfig};
use crate::fingerprint::validator::{validate, ValidationContext};
use crate::fingerprint::{GenerateOptions, Registry};
use crate::i18n::Locale;
use crate::platform::PlatformAdapter;
use crate::proxy::{
    apply_preflight_to_profile, deploy_remote_proxy_over_ssh, inspect_remote_ssh_server,
    run_preflight, uninstall_remote_proxy_over_ssh, DeployProxyRequest, SshInspectRequest,
    UninstallProxyRequest,
};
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
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, RwLock};
use tokio::sync::oneshot;

const UI_INDEX_HTML: &str = include_str!("../../assets/ui/index.html");
const UI_APP_CSS: &str = include_str!("../../assets/ui/app.css");
const UI_APP_JS: &str = include_str!("../../assets/ui/app.js");
const APP_ICON_64_PNG: &[u8] = include_bytes!("../../assets/icons/app_icon_64.png");

pub enum UiCommand {
    PickFile {
        title: String,
        filter_name: Option<String>,
        extensions: Vec<String>,
        reply: oneshot::Sender<Option<PathBuf>>,
    },
    SaveFile {
        title: String,
        file_name: String,
        filter_name: Option<String>,
        extensions: Vec<String>,
        reply: oneshot::Sender<Option<PathBuf>>,
    },
    LocaleChanged(Locale),
}

pub type UiBridgeFn = Arc<dyn Fn(UiCommand) + Send + Sync>;

#[derive(Clone)]
pub struct AppState {
    pub app_cfg: Arc<RwLock<AppConfig>>,
    pub adapter: Arc<dyn PlatformAdapter>,
    pub store: Arc<Store>,
    pub fp_reg: Arc<Registry>,
    pub rt_mgr: Arc<RuntimeManager>,
    pub auto_ctl: Arc<AutomationController>,
}

#[derive(Clone)]
struct RouterState {
    app: AppState,
    ui_bridge: Option<UiBridgeFn>,
}

impl axum::extract::FromRef<RouterState> for AppState {
    fn from_ref(input: &RouterState) -> Self {
        input.app.clone()
    }
}

pub fn build_router(state: AppState) -> Router {
    build_router_with_ui(state, None)
}

pub fn build_router_with_ui(state: AppState, ui_bridge: Option<UiBridgeFn>) -> Router {
    let rstate = RouterState {
        app: state,
        ui_bridge,
    };
    Router::new()
        .route("/", get(handle_ui_index))
        .route("/assets/app.css", get(handle_ui_css))
        .route("/assets/app.js", get(handle_ui_js))
        .route("/assets/app_icon.png", get(handle_ui_icon))
        .route("/api/v1/health", get(handle_health))
        .route("/api/v1/update/check", get(handle_check_update))
        .route(
            "/api/v1/settings",
            get(handle_get_settings).put(handle_update_settings),
        )
        .route("/api/v1/chromium/detect", post(handle_detect_chromium))
        .route("/api/v1/chromium/install-fp", post(handle_install_fp_chromium))
        .route(
            "/api/v1/chromium/install-progress",
            get(handle_chromium_install_progress),
        )
        .route("/api/v1/chromium/kernels", get(handle_list_fp_kernels))
        .route(
            "/api/v1/chromium/kernels/remote",
            get(handle_list_remote_fp_kernels),
        )
        .route(
            "/api/v1/chromium/kernels/activate",
            post(handle_activate_fp_kernel),
        )
        .route(
            "/api/v1/chromium/kernels/uninstall",
            post(handle_uninstall_fp_kernel),
        )
        .route(
            "/api/v1/chromium/kernels/register-custom",
            post(handle_register_custom_fp_kernel),
        )
        .route("/api/v1/open-url", post(handle_open_url))
        .route("/api/v1/presets", get(handle_presets))
        .route("/api/v1/fingerprint/providers", get(handle_providers))
        .route("/api/v1/fingerprint/generate", post(handle_generate_fp))
        .route("/api/v1/fingerprint/seed", post(handle_regen_seed))
        .route("/api/v1/automation/engines", get(handle_engines))
        .route(
            "/api/v1/profiles",
            get(handle_list_profiles).post(handle_create_profile),
        )
        .route("/api/v1/profiles/stop-all", post(handle_stop_all))
        .route("/api/v1/profiles/import", post(handle_import_zip))
        .route("/api/v1/profiles/export-batch", post(handle_export_batch_zip))
        .route("/api/v1/profiles/batch-proxy", post(handle_batch_proxy))
        .route("/api/v1/profiles/batch-delete", post(handle_batch_delete))
        .route("/api/v1/proxy/test", post(handle_test_proxy))
        .route("/api/v1/proxy/ssh-inspect", post(handle_ssh_inspect))
        .route("/api/v1/proxy/ssh-deploy", post(handle_ssh_deploy_proxy))
        .route("/api/v1/proxy/ssh-uninstall", post(handle_ssh_uninstall_proxy))
        .route("/api/v1/dialog/pick-chromium", post(handle_dialog_pick_chromium))
        .route("/api/v1/dialog/pick-ssh-key", post(handle_dialog_pick_ssh_key))
        .route("/api/v1/dialog/import-zip", post(handle_dialog_import_zip))
        .route("/api/v1/dialog/export-batch", post(handle_dialog_export_batch))
        .route(
            "/api/v1/dialog/export-zip/{id}",
            post(handle_dialog_export_zip),
        )
        .route(
            "/api/v1/dialog/export-cookies/{id}",
            post(handle_dialog_export_cookies),
        )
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
        .route("/api/v1/profiles/{id}/test-google", post(handle_test_google))
        .route(
            "/api/v1/profiles/{id}/automation/run",
            post(handle_run_automation),
        )
        .route("/api/v1/profiles/{id}/export", get(handle_export_zip))
        .route(
            "/api/v1/profiles/{id}/cookies",
            get(handle_export_cookies).post(handle_import_cookies),
        )
        .with_state(rstate)
}

async fn handle_ui_index() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        UI_INDEX_HTML.replace("__APP_VERSION__", env!("CARGO_PKG_VERSION")),
    )
}

async fn handle_ui_css() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        UI_APP_CSS,
    )
}

async fn handle_ui_js() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        UI_APP_JS,
    )
}

async fn handle_ui_icon() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/png")],
        APP_ICON_64_PNG,
    )
}

async fn handle_get_settings(State(rst): State<RouterState>) -> impl IntoResponse {
    let st = &rst.app;
    let cfg = st.app_cfg.read().unwrap().clone();
    let chromium = st.rt_mgr.resolve_chromium_path();
    let engine_kind = chromium
        .as_ref()
        .ok()
        .map(|p| crate::runtime::chromium_dl::classify_browser_engine_with_data_dir(&cfg.data_dir, p));
    let is_branded = matches!(
        engine_kind,
        Some(crate::runtime::chromium_dl::BrowserEngineKind::BrandedGoogleChrome)
    );
    let is_fp_chromium = matches!(
        engine_kind,
        Some(crate::runtime::chromium_dl::BrowserEngineKind::FingerprintChromium)
    );
    let fp_installed = crate::runtime::chromium_dl::expected_installed_fp_chromium(&cfg.data_dir);
    let fp_kernels = crate::runtime::chromium_dl::list_fp_kernels(&cfg.data_dir);
    let installed_fp_count = fp_kernels.iter().filter(|k| k.installed).count();
    let active_kernel_ver = chromium
        .as_ref()
        .ok()
        .and_then(|p| crate::runtime::chromium_dl::detect_kernel_version_for_path(&cfg.data_dir, p))
        .unwrap_or_default();
    Json(json!({
        "chromium_path": cfg.chromium_path,
        "detected_chromium": chromium.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
        "chromium_detected": chromium.is_ok(),
        "chromium_is_branded_chrome": is_branded,
        "chromium_is_fp_chromium": is_fp_chromium,
        "browser_engine_kind": engine_kind.map(|k| k.as_str()).unwrap_or("none"),
        "chromium_supports_fp_ext": chromium.is_ok() && !is_branded,
        "fp_chromium_installed": fp_installed.is_some(),
        "fp_chromium_path": fp_installed.map(|p| p.display().to_string()).unwrap_or_default(),
        "active_kernel_version": active_kernel_ver,
        "installed_fp_kernels_count": installed_fp_count,
        "fp_kernels": fp_kernels,
        "recommended_fp_chromium_version": crate::runtime::chromium_dl::recommended_fp_chromium_version(),
        "system_branded_chrome": crate::runtime::chromium_dl::detect_system_branded_chrome()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        "listen_addr": cfg.listen_addr,
        "data_dir": cfg.data_dir,
        "locale": cfg.locale,
        "preflight_timeout_sec": cfg.preflight_timeout_sec,
        "os": st.adapter.os_name(),
        "arch": st.adapter.arch_name(),
        "native_dialogs": rst.ui_bridge.is_some(),
    }))
}

#[derive(Deserialize)]
struct UpdateSettingsReq {
    chromium_path: Option<String>,
    locale: Option<String>,
}

async fn handle_update_settings(
    State(rst): State<RouterState>,
    Json(req): Json<UpdateSettingsReq>,
) -> Response {
    let st = &rst.app;
    let mut locale_changed = None;
    let saved_cfg = {
        let mut cfg = st.app_cfg.write().unwrap();
        if let Some(p) = req.chromium_path {
            cfg.chromium_path = p.trim().to_string();
        }
        if let Some(loc) = req.locale {
            let parsed = Locale::from_code(&loc);
            if cfg.locale != parsed.code() {
                cfg.locale = parsed.code().to_string();
                locale_changed = Some(parsed);
            }
        }
        if let Err(e) = save_app_config(&cfg) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
        }
        cfg.clone()
    };
    if let (Some(loc), Some(bridge)) = (locale_changed, &rst.ui_bridge) {
        bridge(UiCommand::LocaleChanged(loc));
    }
    let chromium = st.rt_mgr.resolve_chromium_path();
    (
        StatusCode::OK,
        Json(json!({
            "chromium_path": saved_cfg.chromium_path,
            "detected_chromium": chromium.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
            "chromium_detected": chromium.is_ok(),
            "locale": saved_cfg.locale,
        })),
    )
        .into_response()
}

async fn handle_detect_chromium(State(st): State<AppState>) -> Response {
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    match st.adapter.detect_chromium(&data_dir) {
        Ok(p) => (
            StatusCode::OK,
            Json(json!({
                "detected": true,
                "path": p.display().to_string(),
                "is_branded_chrome": crate::runtime::chromium_dl::is_branded_google_chrome(&p),
            })),
        )
            .into_response(),
        Err(e) => err_json(StatusCode::NOT_FOUND, e.to_string()),
    }
}

#[derive(Deserialize, Default)]
struct InstallFpReq {
    #[serde(default)]
    version: String,
    #[serde(default)]
    asset_name: String,
    #[serde(default)]
    direct_url: String,
    #[serde(default)]
    activate: Option<bool>,
}

async fn handle_install_fp_chromium(State(st): State<AppState>, body: Bytes) -> Response {
    let req: InstallFpReq = if body.is_empty() {
        InstallFpReq::default()
    } else {
        serde_json::from_slice(&body).unwrap_or_default()
    };
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    let ver_opt = if req.version.trim().is_empty() {
        None
    } else {
        Some(req.version.trim())
    };
    let asset_opt = if req.asset_name.trim().is_empty() {
        None
    } else {
        Some(req.asset_name.trim())
    };
    let url_opt = if req.direct_url.trim().is_empty() {
        None
    } else {
        Some(req.direct_url.trim())
    };
    match crate::runtime::chromium_dl::download_and_install_fp_chromium_with_override(
        &data_dir, ver_opt, asset_opt, url_opt,
    )
    .await
    {
        Ok(info) => {
            let path_str = info.executable_path.clone();
            let should_activate = req.activate.unwrap_or_else(|| {
                let cfg = st.app_cfg.read().unwrap();
                cfg.chromium_path.trim().is_empty()
                    || !matches!(
                        crate::runtime::chromium_dl::classify_browser_engine_with_data_dir(
                            &cfg.data_dir,
                            std::path::Path::new(&cfg.chromium_path)
                        ),
                        crate::runtime::chromium_dl::BrowserEngineKind::FingerprintChromium
                    )
            });
            if should_activate {
                let mut cfg = st.app_cfg.write().unwrap();
                cfg.chromium_path = path_str.clone();
                let _ = save_app_config(&cfg);
            }
            (
                StatusCode::OK,
                Json(json!({
                    "installed": true,
                    "activated": should_activate,
                    "path": path_str,
                    "version": info.version,
                    "major": info.major,
                    "kernel": info,
                    "engine_kind": "fingerprint_chromium",
                })),
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn handle_list_fp_kernels(State(st): State<AppState>) -> impl IntoResponse {
    let cfg = st.app_cfg.read().unwrap().clone();
    let chromium = st.rt_mgr.resolve_chromium_path();
    let active_path = chromium
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let active_version = chromium
        .as_ref()
        .ok()
        .and_then(|p| crate::runtime::chromium_dl::detect_kernel_version_for_path(&cfg.data_dir, p))
        .unwrap_or_default();
    let kernels = crate::runtime::chromium_dl::list_fp_kernels(&cfg.data_dir);
    let installed_count = kernels.iter().filter(|k| k.installed).count();
    Json(json!({
        "kernels": kernels,
        "installed_count": installed_count,
        "active_path": active_path,
        "active_version": active_version,
        "os": st.adapter.os_name(),
        "arch": st.adapter.arch_name(),
    }))
}

async fn handle_list_remote_fp_kernels(
    State(st): State<AppState>,
    Query(q): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    let force = q
        .get("refresh")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let items =
        crate::runtime::chromium_dl::fetch_remote_fp_kernel_catalog(&data_dir, force).await;
    Json(json!({
        "items": items,
        "os": st.adapter.os_name(),
        "arch": st.adapter.arch_name(),
    }))
}

#[derive(Deserialize)]
struct KernelVersionReq {
    version: String,
}

async fn handle_activate_fp_kernel(
    State(st): State<AppState>,
    Json(req): Json<KernelVersionReq>,
) -> Response {
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    let Some(bin) = crate::runtime::chromium_dl::resolve_fp_kernel_by_version(&data_dir, &req.version)
    else {
        return err_json(
            StatusCode::NOT_FOUND,
            format!("Kernel version {:?} is not installed", req.version),
        );
    };
    let path_str = bin.display().to_string();
    {
        let mut cfg = st.app_cfg.write().unwrap();
        cfg.chromium_path = path_str.clone();
        if let Err(e) = save_app_config(&cfg) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "activated": true,
            "version": req.version,
            "path": path_str,
        })),
    )
        .into_response()
}

async fn handle_uninstall_fp_kernel(
    State(st): State<AppState>,
    Json(req): Json<KernelVersionReq>,
) -> Response {
    if st.rt_mgr.running_count() > 0 {
        return err_json(
            StatusCode::CONFLICT,
            "Stop all running browser profiles before uninstalling a kernel version".into(),
        );
    }
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    let old_bin = crate::runtime::chromium_dl::resolve_fp_kernel_by_version(&data_dir, &req.version)
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    if let Err(e) =
        crate::runtime::chromium_dl::uninstall_fp_chromium_version(&data_dir, &req.version)
    {
        return err_json(StatusCode::BAD_REQUEST, e.to_string());
    }
    // 若全局默认路径正好指向刚卸载的版本，自动切到剩余已安装 C++ 内核或清空
    {
        let mut cfg = st.app_cfg.write().unwrap();
        if !old_bin.is_empty() && cfg.chromium_path == old_bin {
            cfg.chromium_path =
                crate::runtime::chromium_dl::expected_installed_fp_chromium(&data_dir)
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
            let _ = save_app_config(&cfg);
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "uninstalled": true,
            "version": req.version,
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct RegisterCustomKernelReq {
    version: String,
    path: String,
}

async fn handle_register_custom_fp_kernel(
    State(st): State<AppState>,
    Json(req): Json<RegisterCustomKernelReq>,
) -> Response {
    let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
    let p = PathBuf::from(req.path.trim());
    match crate::runtime::chromium_dl::register_custom_fp_kernel(&data_dir, &req.version, &p) {
        Ok(info) => (StatusCode::OK, Json(json!({ "kernel": info }))).into_response(),
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn handle_chromium_install_progress() -> impl IntoResponse {
    Json(crate::runtime::chromium_dl::current_download_progress())
}

async fn handle_regen_seed() -> impl IntoResponse {
    Json(json!({ "fingerprint_seed": generate_hex_seed() }))
}

async fn handle_stop_all(State(st): State<AppState>) -> impl IntoResponse {
    st.rt_mgr.stop_all();
    Json(json!({ "ok": true, "running_count": st.rt_mgr.running_count() }))
}

#[derive(Deserialize)]
struct OpenUrlReq {
    url: String,
}

async fn handle_open_url(Json(req): Json<OpenUrlReq>) -> Response {
    let url = req.url.trim();
    if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Only https:// or local 127.0.0.1 URLs are allowed".into(),
        );
    }
    let res = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(target_os = "windows") {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    match res {
        Ok(_) => (StatusCode::OK, Json(json!({ "opened": true }))).into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

async fn handle_dialog_pick_chromium(State(rst): State<RouterState>) -> Response {
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::PickFile {
        title: "Select Chromium / Chrome Executable".into(),
        filter_name: None,
        extensions: vec![],
        reply: tx,
    });
    match rx.await {
        Ok(Some(path)) => {
            let guessed =
                crate::runtime::chromium_dl::guess_version_from_binary_path(&path).unwrap_or_default();
            (
                StatusCode::OK,
                Json(json!({
                    "cancelled": false,
                    "path": path.display().to_string(),
                    "guessed_version": guessed,
                })),
            )
                .into_response()
        }
        Ok(None) => (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog cancelled".into()),
    }
}

async fn handle_dialog_import_zip(State(rst): State<RouterState>) -> Response {
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::PickFile {
        title: "Import KuroMask Profile ZIP".into(),
        filter_name: Some("ZIP Archive".into()),
        extensions: vec!["zip".into()],
        reply: tx,
    });
    let path = match rx.await {
        Ok(Some(p)) => p,
        Ok(None) => return (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog failed".into()),
    };
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => return err_json(StatusCode::BAD_REQUEST, e.to_string()),
    };
    match rst.app.store.import_zip_all_bytes(&bytes, false) {
        Ok(profiles) => {
            let first = profiles.first().cloned();
            (
                StatusCode::CREATED,
                Json(json!({
                    "cancelled": false,
                    "count": profiles.len(),
                    "profile": first,
                    "profiles": profiles,
                })),
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn handle_dialog_pick_ssh_key(State(rst): State<RouterState>) -> Response {
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::PickFile {
        title: "Select SSH Private Key File".into(),
        filter_name: None,
        extensions: vec![],
        reply: tx,
    });
    match rx.await {
        Ok(Some(path)) => {
            let guessed =
                crate::runtime::chromium_dl::guess_version_from_binary_path(&path).unwrap_or_default();
            (
                StatusCode::OK,
                Json(json!({
                    "cancelled": false,
                    "path": path.display().to_string(),
                    "guessed_version": guessed,
                })),
            )
                .into_response()
        }
        Ok(None) => (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog cancelled".into()),
    }
}

#[derive(Deserialize)]
struct BatchIdsReq {
    profile_ids: Vec<String>,
}

async fn handle_export_batch_zip(
    State(st): State<AppState>,
    Json(req): Json<BatchIdsReq>,
) -> Response {
    if req.profile_ids.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "No profiles selected".into());
    }
    for id in &req.profile_ids {
        if st.rt_mgr.status(id).running {
            return err_json(
                StatusCode::CONFLICT,
                format!("Stop running profile ({}) before exporting ZIP", id),
            );
        }
    }
    match st.store.export_bundle_zip_bytes(&req.profile_ids) {
        Ok(bytes) => {
            let fname = if req.profile_ids.len() == 1 {
                format!("{}-backup.zip", req.profile_ids[0])
            } else {
                format!("kuromask-bundle-{}-profiles.zip", req.profile_ids.len())
            };
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/zip".to_string()),
                    (
                        header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{}\"", fname),
                    ),
                ],
                bytes,
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn handle_dialog_export_batch(
    State(rst): State<RouterState>,
    Json(req): Json<BatchIdsReq>,
) -> Response {
    let st = &rst.app;
    if req.profile_ids.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "No profiles selected".into());
    }
    for id in &req.profile_ids {
        if st.rt_mgr.status(id).running {
            let name = st
                .store
                .get(id)
                .map(|p| p.name)
                .unwrap_or_else(|_| id.clone());
            return err_json(
                StatusCode::CONFLICT,
                format!("Stop running profile '{}' before exporting ZIP", name),
            );
        }
    }
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
    let default_name = if req.profile_ids.len() == 1 {
        let name = st
            .store
            .get(&req.profile_ids[0])
            .map(|p| p.name)
            .unwrap_or_else(|_| req.profile_ids[0].clone());
        let safe: String = name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        format!("{}-backup.zip", safe)
    } else {
        format!("kuromask-bundle-{}-profiles.zip", req.profile_ids.len())
    };
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::SaveFile {
        title: "Export Selected Profiles ZIP".into(),
        file_name: default_name,
        filter_name: Some("ZIP Archive".into()),
        extensions: vec!["zip".into()],
        reply: tx,
    });
    let dest = match rx.await {
        Ok(Some(p)) => p,
        Ok(None) => return (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog failed".into()),
    };
    match st.store.export_bundle_zip_bytes(&req.profile_ids) {
        Ok(bytes) => match fs::write(&dest, bytes) {
            Ok(()) => (
                StatusCode::OK,
                Json(json!({
                    "cancelled": false,
                    "count": req.profile_ids.len(),
                    "path": dest.display().to_string(),
                })),
            )
                .into_response(),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        },
        Err(e) => err_json(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

#[derive(Deserialize)]
struct BatchProxyReq {
    profile_ids: Vec<String>,
    proxy: ProxyConfig,
}

#[derive(Deserialize)]
struct BatchDeleteReq {
    profile_ids: Vec<String>,
}

async fn handle_batch_delete(
    State(st): State<AppState>,
    Json(req): Json<BatchDeleteReq>,
) -> Response {
    if req.profile_ids.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "No profiles selected".into());
    }
    let mut deleted: Vec<String> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    for id in req.profile_ids {
        let _ = st.rt_mgr.stop(&id);
        match st.store.delete(&id) {
            Ok(()) => deleted.push(id),
            Err(e) => failed.push(json!({ "profile_id": id, "error": e.to_string() })),
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "deleted": deleted,
            "deleted_count": deleted.len(),
            "failed": failed,
        })),
    )
        .into_response()
}

async fn handle_batch_proxy(
    State(st): State<AppState>,
    Json(mut req): Json<BatchProxyReq>,
) -> Response {
    if req.profile_ids.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "No profiles selected".into());
    }
    let proto = req.proxy.protocol.trim().to_ascii_lowercase();
    req.proxy.protocol = if proto.is_empty() {
        "direct".to_string()
    } else {
        proto
    };
    req.proxy.enabled = req.proxy.protocol != "direct";
    req.proxy.tls_mitm_forbidden = true;
    if req.proxy.protocol == "ssh" {
        if req.proxy.port == 0 {
            req.proxy.port = 22;
        }
        req.proxy.local_bridge_enabled = true;
        req.proxy.remote_dns = true;
    }

    if req.proxy.enabled && (req.proxy.host.trim().is_empty() || req.proxy.port == 0) {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Proxy host and port are required".into(),
        );
    }
    if req.proxy.protocol == "ssh" && req.proxy.username.trim().is_empty() {
        return err_json(
            StatusCode::BAD_REQUEST,
            "SSH username is required".into(),
        );
    }

    let mut updated = 0usize;
    let mut failed = Vec::new();
    for id in &req.profile_ids {
        match st.store.get(id) {
            Ok(mut cfg) => {
                cfg.network_and_proxy.proxy = req.proxy.clone();
                // 切换代理后清空旧出口 IP 缓存，避免显示陈旧归属地
                cfg.network_and_proxy.ip_preflight.last_exit_ip.clear();
                cfg.network_and_proxy.ip_preflight.last_country_code.clear();
                cfg.network_and_proxy.ip_preflight.last_region.clear();
                cfg.network_and_proxy.ip_preflight.last_city.clear();
                cfg.network_and_proxy.ip_preflight.last_isp.clear();
                cfg.network_and_proxy.ip_preflight.last_checked_at.clear();
                if let Err(e) = st.store.update(&cfg) {
                    failed.push(format!("{}: {}", id, e));
                } else {
                    updated += 1;
                }
            }
            Err(e) => failed.push(format!("{}: {}", id, e)),
        }
    }

    (
        StatusCode::OK,
        Json(json!({ "updated": updated, "failed": failed })),
    )
        .into_response()
}

async fn handle_test_proxy(
    State(st): State<AppState>,
    Json(mut proxy): Json<ProxyConfig>,
) -> Response {
    let proto = proxy.protocol.trim().to_ascii_lowercase();
    proxy.protocol = if proto.is_empty() {
        "direct".to_string()
    } else {
        proto
    };
    proxy.enabled = proxy.protocol != "direct";
    proxy.tls_mitm_forbidden = true;
    proxy.host = proxy.host.trim().to_string();
    proxy.username = proxy.username.trim().to_string();
    proxy.ssh_private_key_path = proxy.ssh_private_key_path.trim().to_string();
    if proxy.protocol == "ssh" {
        if proxy.port == 0 {
            proxy.port = 22;
        }
        proxy.local_bridge_enabled = true;
        proxy.remote_dns = true;
    }

    if proxy.enabled && (proxy.host.is_empty() || proxy.port == 0) {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Proxy host and port are required".into(),
        );
    }
    if proxy.protocol == "ssh" && proxy.username.is_empty() {
        return err_json(
            StatusCode::BAD_REQUEST,
            "SSH username is required".into(),
        );
    }

    let (default_eps, timeout_sec) = {
        let ac = st.app_cfg.read().unwrap();
        (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
    };
    match run_preflight(&proxy, &default_eps, timeout_sec).await {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({ "ok": true, "preflight": res })),
        )
            .into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn handle_ssh_inspect(Json(req): Json<SshInspectRequest>) -> Response {
    if req.ssh.host.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH host is required".into());
    }
    if req.ssh.username.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH username is required".into());
    }
    match inspect_remote_ssh_server(&req).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn handle_ssh_deploy_proxy(
    State(st): State<AppState>,
    Json(req): Json<DeployProxyRequest>,
) -> Response {
    if req.ssh.host.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH host is required".into());
    }
    if req.ssh.username.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH username is required".into());
    }
    let proto = req.target_protocol.trim().to_ascii_lowercase();
    if !proto.is_empty() && proto != "https" && proto != "socks5" {
        return err_json(
            StatusCode::BAD_REQUEST,
            "target_protocol must be 'https' or 'socks5'".into(),
        );
    }

    let (default_eps, timeout_sec) = {
        let ac = st.app_cfg.read().unwrap();
        (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
    };
    match deploy_remote_proxy_over_ssh(&req, &default_eps, timeout_sec).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => {
            let msg = e.to_string();
            let code = if msg.contains("Duplicate proxy prevented") {
                StatusCode::CONFLICT
            } else if msg.contains("required")
                || msg.contains("Unsupported")
                || msg.contains("must be")
                || msg.contains("only contain")
            {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::BAD_GATEWAY
            };
            err_json(code, msg)
        }
    }
}

async fn handle_ssh_uninstall_proxy(Json(req): Json<UninstallProxyRequest>) -> Response {
    if req.ssh.host.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH host is required".into());
    }
    if req.ssh.username.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "SSH username is required".into());
    }
    match uninstall_remote_proxy_over_ssh(&req).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, e.to_string()),
    }
}

async fn handle_dialog_export_zip(
    State(rst): State<RouterState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let st = &rst.app;
    if st.rt_mgr.status(&id).running {
        return err_json(
            StatusCode::CONFLICT,
            "Stop the running profile before exporting ZIP backup".into(),
        );
    }
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
    let profile_name = st
        .store
        .get(&id)
        .map(|p| p.name)
        .unwrap_or_else(|_| id.clone());
    let safe_name: String = profile_name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::SaveFile {
        title: "Export Profile Backup ZIP".into(),
        file_name: format!("{}-backup.zip", safe_name),
        filter_name: Some("ZIP Archive".into()),
        extensions: vec!["zip".into()],
        reply: tx,
    });
    let dest = match rx.await {
        Ok(Some(p)) => p,
        Ok(None) => return (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog failed".into()),
    };
    match st.store.export_zip_bytes(&id) {
        Ok(bytes) => match fs::write(&dest, bytes) {
            Ok(()) => (
                StatusCode::OK,
                Json(json!({ "cancelled": false, "path": dest.display().to_string() })),
            )
                .into_response(),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        },
        Err(e) => err_json(StatusCode::NOT_FOUND, e.to_string()),
    }
}

async fn handle_dialog_export_cookies(
    State(rst): State<RouterState>,
    AxumPath(id): AxumPath<String>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let st = &rst.app;
    let Some(bridge) = &rst.ui_bridge else {
        return err_json(
            StatusCode::NOT_IMPLEMENTED,
            "Native file dialog unavailable in headless mode".into(),
        );
    };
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
    let (ext, content) = if fmt == "netscape" {
        ("txt", format_netscape_cookies(&cookies))
    } else {
        match format_cookie_editor_json(&cookies) {
            Ok(txt) => ("json", txt),
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        }
    };
    let (tx, rx) = oneshot::channel();
    bridge(UiCommand::SaveFile {
        title: "Export Profile Cookies".into(),
        file_name: format!("{}-cookies.{}", id, ext),
        filter_name: Some(if ext == "txt" { "Netscape Cookies" } else { "JSON" }.into()),
        extensions: vec![ext.into()],
        reply: tx,
    });
    let dest = match rx.await {
        Ok(Some(p)) => p,
        Ok(None) => return (StatusCode::OK, Json(json!({ "cancelled": true }))).into_response(),
        Err(_) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, "Dialog failed".into()),
    };
    match fs::write(&dest, content) {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "cancelled": false, "path": dest.display().to_string() })),
        )
            .into_response(),
        Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// 比较语义化版本号（如 "v1.3.2" vs "1.3.1" 或 "1.10.0" vs "1.9.9"），若 latest > current 返回 true。
pub fn is_newer_semver(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        let core = s
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()
            .unwrap_or("");
        core.split('.')
            .filter_map(|p| p.parse::<u64>().ok())
            .collect()
    };
    let a = parse(latest);
    let b = parse(current);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let len = a.len().max(b.len());
    for i in 0..len {
        let va = *a.get(i).unwrap_or(&0);
        let vb = *b.get(i).unwrap_or(&0);
        if va != vb {
            return va > vb;
        }
    }
    false
}

#[derive(Clone, serde::Serialize)]
struct UpdateCheckInfo {
    current_version: String,
    latest_version: String,
    has_update: bool,
    release_url: String,
    release_name: String,
    published_at: String,
    repo_url: String,
    checked: bool,
}

fn update_check_cache() -> &'static RwLock<Option<(std::time::Instant, UpdateCheckInfo)>> {
    static CACHE: std::sync::OnceLock<RwLock<Option<(std::time::Instant, UpdateCheckInfo)>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(None))
}

async fn handle_check_update(Query(q): Query<HashMap<String, String>>) -> impl IntoResponse {
    const REPO_URL: &str = "https://github.com/tim-today/KuroMask";
    const RELEASES_URL: &str = "https://github.com/tim-today/KuroMask/releases";
    let current = env!("CARGO_PKG_VERSION").to_string();
    let force = q
        .get("refresh")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);

    if !force {
        if let Some((ts, cached)) = update_check_cache().read().unwrap().as_ref() {
            if ts.elapsed() < std::time::Duration::from_secs(1800) {
                return Json(cached.clone());
            }
        }
    }

    let mut info = UpdateCheckInfo {
        current_version: current.clone(),
        latest_version: current.clone(),
        has_update: false,
        release_url: RELEASES_URL.to_string(),
        release_name: String::new(),
        published_at: String::new(),
        repo_url: REPO_URL.to_string(),
        checked: false,
    };

    if let Ok(client) = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(4))
        .timeout(std::time::Duration::from_secs(6))
        .user_agent(format!("KuroMask/{}", current))
        .build()
    {
        if let Ok(resp) = client
            .get("https://api.github.com/repos/tim-today/KuroMask/releases/latest")
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>().await {
                    let tag = val
                        .get("tag_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    let clean = tag.trim_start_matches(['v', 'V']).to_string();
                    if !clean.is_empty() {
                        info.latest_version = clean.clone();
                        info.has_update = is_newer_semver(&clean, &current);
                        info.release_url = val
                            .get("html_url")
                            .and_then(|v| v.as_str())
                            .filter(|u| u.starts_with("https://github.com/"))
                            .unwrap_or(RELEASES_URL)
                            .to_string();
                        info.release_name = val
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or(tag)
                            .to_string();
                        info.published_at = val
                            .get("published_at")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .chars()
                            .take(10)
                            .collect();
                        info.checked = true;
                    }
                }
            }
        }
    }

    if info.checked {
        *update_check_cache().write().unwrap() = Some((std::time::Instant::now(), info.clone()));
    }
    Json(info)
}

async fn handle_health(State(st): State<AppState>) -> impl IntoResponse {
    let cfg = st.app_cfg.read().unwrap().clone();
    #[cfg(target_os = "android")]
    {
        return Json(json!({
            "status": "ok",
            "version": env!("CARGO_PKG_VERSION"),
            "os": st.adapter.os_name(),
            "arch": st.adapter.arch_name(),
            "listen_addr": cfg.listen_addr,
            "data_dir": cfg.data_dir,
            "locale": cfg.locale,
            "host_cjk_fonts": st.adapter.host_cjk_fallback_fonts(),
            "chromium_detected": true,
            "chromium_is_branded_chrome": false,
            "chromium_is_fp_chromium": false,
            "browser_engine_kind": "android_webview",
            "active_kernel_version": "Android Built-in",
            "installed_fp_kernels_count": 1,
            "chromium_supports_fp_ext": false,
            "chromium_path": "Android Built-in WebView",
            "running_count": st.rt_mgr.running_count(),
        }));
    }
    #[cfg(not(target_os = "android"))]
    {
        let chromium = st.rt_mgr.resolve_chromium_path();
        let engine_kind = chromium
            .as_ref()
            .ok()
            .map(|p| crate::runtime::chromium_dl::classify_browser_engine_with_data_dir(&cfg.data_dir, p));
        let is_branded = matches!(
            engine_kind,
            Some(crate::runtime::chromium_dl::BrowserEngineKind::BrandedGoogleChrome)
        );
        let is_fp_chromium = matches!(
            engine_kind,
            Some(crate::runtime::chromium_dl::BrowserEngineKind::FingerprintChromium)
        );
        let active_kernel_ver = chromium
            .as_ref()
            .ok()
            .and_then(|p| crate::runtime::chromium_dl::detect_kernel_version_for_path(&cfg.data_dir, p))
            .unwrap_or_default();
        let installed_fp_count = crate::runtime::chromium_dl::list_fp_kernels(&cfg.data_dir)
            .into_iter()
            .filter(|k| k.installed)
            .count();
        Json(json!({
            "status": "ok",
            "version": env!("CARGO_PKG_VERSION"),
            "os": st.adapter.os_name(),
            "arch": st.adapter.arch_name(),
            "listen_addr": cfg.listen_addr,
            "data_dir": cfg.data_dir,
            "locale": cfg.locale,
            "host_cjk_fonts": st.adapter.host_cjk_fallback_fonts(),
            "chromium_detected": chromium.is_ok(),
            "chromium_is_branded_chrome": is_branded,
            "chromium_is_fp_chromium": is_fp_chromium,
            "browser_engine_kind": engine_kind.map(|k| k.as_str()).unwrap_or("none"),
            "active_kernel_version": active_kernel_ver,
            "installed_fp_kernels_count": installed_fp_count,
            "chromium_supports_fp_ext": chromium.is_ok() && !is_branded,
            "chromium_path": chromium.map(|p| p.display().to_string()).unwrap_or_default(),
            "running_count": st.rt_mgr.running_count(),
        }))
    }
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
    browser_mode: Option<crate::config::BrowserMode>,
    #[serde(default)]
    kernel_version: String,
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
        if let Some(mode) = req.browser_mode {
            generated.browser_mode = mode;
        }
        if !req.kernel_version.trim().is_empty() {
            generated.kernel_version = req.kernel_version.trim().to_string();
        }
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

    if cfg.browser_mode == crate::config::BrowserMode::SystemChrome {
        cfg.kernel_version.clear();
    } else if cfg.kernel_version.trim().eq_ignore_ascii_case("auto") {
        // 多版本防关联自动轮换：从当前已安装的 C++ 指纹内核版本中挑选使用次数最少的版本绑定
        let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
        let installed: Vec<String> = crate::runtime::chromium_dl::list_fp_kernels(&data_dir)
            .into_iter()
            .filter(|k| k.installed)
            .map(|k| k.version)
            .collect();
        if installed.is_empty() {
            cfg.kernel_version.clear();
        } else {
            let existing = st.store.list(&ListFilter::default()).unwrap_or_default();
            let mut counts: HashMap<String, usize> =
                installed.iter().map(|v| (v.clone(), 0)).collect();
            for p in existing {
                if let Some(c) = counts.get_mut(p.kernel_version.trim()) {
                    *c += 1;
                }
            }
            let picked = installed
                .iter()
                .min_by_key(|v| counts.get(*v).copied().unwrap_or(0))
                .cloned()
                .unwrap_or_default();
            cfg.kernel_version = picked;
        }
    } else {
        cfg.kernel_version = cfg.kernel_version.trim().to_string();
    }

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
    if cfg.browser_mode == crate::config::BrowserMode::SystemChrome {
        cfg.kernel_version.clear();
    } else if cfg.kernel_version.trim().eq_ignore_ascii_case("auto") {
        // 多版本防关联自动轮换：从当前已安装的 C++ 指纹内核版本中挑选使用次数最少的版本绑定
        let data_dir = st.app_cfg.read().unwrap().data_dir.clone();
        let installed: Vec<String> = crate::runtime::chromium_dl::list_fp_kernels(&data_dir)
            .into_iter()
            .filter(|k| k.installed)
            .map(|k| k.version)
            .collect();
        if installed.is_empty() {
            cfg.kernel_version.clear();
        } else {
            let existing = st.store.list(&ListFilter::default()).unwrap_or_default();
            let mut counts: HashMap<String, usize> =
                installed.iter().map(|v| (v.clone(), 0)).collect();
            for p in existing {
                if let Some(c) = counts.get_mut(p.kernel_version.trim()) {
                    *c += 1;
                }
            }
            let picked = installed
                .iter()
                .min_by_key(|v| counts.get(*v).copied().unwrap_or(0))
                .cloned()
                .unwrap_or_default();
            cfg.kernel_version = picked;
        }
    } else {
        cfg.kernel_version = cfg.kernel_version.trim().to_string();
    }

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
            } else if msg.contains("already running") || msg.contains("already starting") {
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

// Explicit connectivity test through the running session, never through a direct fallback.
async fn handle_test_google(
    State(st): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let session = st.rt_mgr.status(&id);
    if !session.running || session.proxy_bridge_addr.is_empty() {
        return err_json(StatusCode::CONFLICT, "No active local proxy bridge".into());
    }
    let started = std::time::Instant::now();
    let result = async {
        let proxy = reqwest::Proxy::all(format!("http://{}", session.proxy_bridge_addr))?;
        reqwest::Client::builder()
            .proxy(proxy)
            .timeout(std::time::Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()?
            .get("https://www.google.com/")
            .send()
            .await
    }.await;
    match result {
        Ok(response) => Json(json!({
            "status": response.status().as_u16(),
            "latency_ms": started.elapsed().as_millis(),
        })).into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, format!("Google HTTPS: {e}")),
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
    match st.store.import_zip_all_bytes(&body, regen) {
        Ok(imported) => {
            let first = imported.first().cloned();
            (
                StatusCode::CREATED,
                Json(json!({
                    "count": imported.len(),
                    "profile": first,
                    "profiles": imported,
                })),
            )
                .into_response()
        }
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

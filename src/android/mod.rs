use crate::api::{build_router, AppState};
use crate::automation::AutomationController;
use crate::config::{load_or_init_app_config, validate_loopback_addr};
use crate::extension::ExtensionManager;
use crate::fingerprint::Registry;
use crate::platform::new_adapter;
use crate::runtime::RuntimeManager;
use crate::storage::Store;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, RwLock};

static STARTED: OnceLock<()> = OnceLock::new();

/// Start the KuroMask local loopback control plane (127.0.0.1:17980) on Android.
/// Idempotent: subsequent calls return JNI_TRUE immediately.
#[no_mangle]
pub extern "system" fn Java_com_kuromask_app_NativeBridge_startControlPlane(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
    listen_addr: JString,
) -> jboolean {
    let data_dir_str: String = match env.get_string(&data_dir) {
        Ok(s) => s.into(),
        Err(_) => return JNI_FALSE,
    };
    let listen_str: String = match env.get_string(&listen_addr) {
        Ok(s) => s.into(),
        Err(_) => "127.0.0.1:17980".to_string(),
    };

    if STARTED.set(()).is_err() {
        return JNI_TRUE;
    }

    std::thread::spawn(move || {
        let rt = match tokio::runtime::Runtime::new() {
            Ok(r) => r,
            Err(_) => return,
        };
        rt.block_on(async move {
            let adapter: Arc<dyn crate::platform::PlatformAdapter> = Arc::from(new_adapter());
            let data_path = PathBuf::from(data_dir_str);
            let mut app_cfg = match load_or_init_app_config(&data_path) {
                Ok(c) => c,
                Err(_) => return,
            };
            if !listen_str.trim().is_empty() {
                app_cfg.listen_addr = listen_str;
            }
            if validate_loopback_addr(&app_cfg.listen_addr).is_err() {
                app_cfg.listen_addr = "127.0.0.1:17980".to_string();
            }
            let bind_addr = app_cfg.listen_addr.clone();
            let presets_dir = app_cfg.data_dir.join("presets");
            let app_cfg_lock = Arc::new(RwLock::new(app_cfg));
            let store = match Store::new(data_path.clone()) {
                Ok(s) => Arc::new(s),
                Err(_) => return,
            };
            let ext_mgr = match ExtensionManager::new(data_path.clone()) {
                Ok(e) => Arc::new(e),
                Err(_) => return,
            };
            let fp_reg = match Registry::new(Some(&presets_dir), Some(&data_path)) {
                Ok(r) => Arc::new(r),
                Err(_) => return,
            };
            let rt_mgr = Arc::new(RuntimeManager::new(
                app_cfg_lock.clone(),
                adapter.clone(),
                store.clone(),
                ext_mgr,
            ));
            let state = AppState {
                app_cfg: app_cfg_lock,
                adapter,
                store,
                fp_reg,
                rt_mgr,
                auto_ctl: Arc::new(AutomationController::new(Some(data_path))),
            };
            let router = build_router(state);
            if let Ok(listener) = tokio::net::TcpListener::bind(&bind_addr).await {
                let _ = axum::serve(listener, router).await;
            }
        });
    });

    JNI_TRUE
}

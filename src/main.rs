#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

use anyhow::Result;
use kuromask::api::{build_router, AppState};
use kuromask::automation::AutomationController;
use kuromask::config::{load_or_init_app_config, validate_loopback_addr};
use kuromask::extension::ExtensionManager;
use kuromask::fingerprint::Registry;
use kuromask::gui::run_native_gui;
use kuromask::platform::new_adapter;
use kuromask::runtime::RuntimeManager;
use kuromask::storage::Store;
use std::env;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut headless = false;
    let mut listen_override = None;
    let mut data_dir_override = None;
    let mut chromium_override = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--headless" => headless = true,
            "--listen" if i + 1 < args.len() => {
                listen_override = Some(args[i + 1].clone());
                i += 1;
            }
            "--data-dir" if i + 1 < args.len() => {
                data_dir_override = Some(PathBuf::from(&args[i + 1]));
                i += 1;
            }
            "--chromium" if i + 1 < args.len() => {
                chromium_override = Some(args[i + 1].clone());
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }

    let adapter: Arc<dyn kuromask::platform::PlatformAdapter> = Arc::from(new_adapter());
    let data_dir = match data_dir_override {
        Some(p) => p,
        None => adapter.data_dir()?,
    };

    let mut app_cfg = load_or_init_app_config(&data_dir)?;
    if let Some(l) = listen_override {
        app_cfg.listen_addr = l;
    }
    if let Some(c) = chromium_override {
        app_cfg.chromium_path = c;
    }
    validate_loopback_addr(&app_cfg.listen_addr)?;

    let listen_addr = app_cfg.listen_addr.clone();
    let presets_dir = app_cfg.data_dir.join("presets");
    let app_cfg_arc = Arc::new(RwLock::new(app_cfg));
    let store = Arc::new(Store::new(data_dir.clone())?);
    let ext_mgr = Arc::new(ExtensionManager::new(data_dir.clone())?);
    let fp_reg = Arc::new(Registry::new(Some(&presets_dir), Some(&data_dir))?);
    let auto_ctl = Arc::new(AutomationController::new(Some(data_dir.clone())));
    let rt_mgr = Arc::new(RuntimeManager::new(
        Arc::clone(&app_cfg_arc),
        Arc::clone(&adapter),
        Arc::clone(&store),
        Arc::clone(&ext_mgr),
    ));

    let state = AppState {
        app_cfg: app_cfg_arc,
        adapter,
        store,
        fp_reg,
        rt_mgr: Arc::clone(&rt_mgr),
        auto_ctl,
    };

    let tokio_rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    let api_state = state.clone();
    let api_addr = listen_addr.clone();
    tokio_rt.spawn(async move {
        let app = build_router(api_state);
        if let Ok(listener) = tokio::net::TcpListener::bind(&api_addr).await {
            let _ = axum::serve(listener, app).await;
        }
    });

    if headless {
        println!(
            "KuroMask headless L1 control plane listening on http://{}",
            listen_addr
        );
        tokio_rt.block_on(async {
            let _ = tokio::signal::ctrl_c().await;
            rt_mgr.stop_all();
        });
        return Ok(());
    }

    let handle = tokio_rt.handle().clone();
    run_native_gui(state, handle)
}

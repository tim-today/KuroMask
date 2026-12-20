pub mod icons;

use crate::api::{build_router_with_ui, AppState, UiBridgeFn, UiCommand};
use crate::gui::icons::{load_window_icon, TrayAction, TrayController};
use crate::i18n::Locale;
use anyhow::Result;
use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use tray_icon::menu::MenuEvent;
use tray_icon::TrayIconEvent;
use wry::WebViewBuilder;

enum GuiEvent {
    UiCmd(UiCommand),
    TrayMenu(tray_icon::menu::MenuId),
    TrayClick,
}

/// 启动基于原生桌面 WebView (tao + wry) 的 KuroMask Studio GUI，直接渲染离线内嵌的 Stitch 设计系统。
pub fn run_native_gui(
    state: AppState,
    tokio_rt: tokio::runtime::Runtime,
    listen_addr: String,
) -> Result<()> {
    let event_loop = EventLoopBuilder::<GuiEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // 将 Axum 侧的原生文件对话框与语言变更请求安全派发回 UI 主线程（满足 macOS AppKit 主线程要求）
    let ui_proxy = event_loop.create_proxy();
    let ui_bridge: UiBridgeFn = Arc::new(move |cmd: UiCommand| {
        let _ = ui_proxy.send_event(GuiEvent::UiCmd(cmd));
    });

    // 先同步完成 127.0.0.1 端口绑定再拉起 WebView，彻底避免启动竞态白屏
    let (listener, bound_addr) = tokio_rt.block_on(async {
        match tokio::net::TcpListener::bind(&listen_addr).await {
            Ok(l) => {
                let addr = l
                    .local_addr()
                    .map(|a| a.to_string())
                    .unwrap_or_else(|_| listen_addr.clone());
                Ok((l, addr))
            }
            Err(_) => {
                let l = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
                let addr = l.local_addr()?.to_string();
                Ok::<_, anyhow::Error>((l, addr))
            }
        }
    })?;

    if bound_addr != listen_addr {
        if let Ok(mut cfg) = state.app_cfg.write() {
            cfg.listen_addr = bound_addr.clone();
        }
    }

    let api_router = build_router_with_ui(state.clone(), Some(ui_bridge));
    tokio_rt.spawn(async move {
        let _ = axum::serve(listener, api_router).await;
    });

    let initial_locale = {
        let cfg = state.app_cfg.read().unwrap();
        Locale::from_code(&cfg.locale)
    };

    // macOS WKWebView 依赖原生 AppKit Edit 菜单路由 ⌘C/⌘V/⌘X/⌘A/⌘Z 快捷键，缺少时表单无法复制粘贴
    #[cfg(target_os = "macos")]
    let _macos_menu_bar = {
        use tray_icon::menu::{Menu, PredefinedMenuItem, Submenu};
        let app_menu = Submenu::new("KuroMask", true);
        let _ = app_menu.append_items(&[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ]);
        let edit_menu = Submenu::new("Edit", true);
        let _ = edit_menu.append_items(&[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ]);
        let window_menu = Submenu::new("Window", true);
        let _ = window_menu.append_items(&[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::close_window(None),
        ]);
        let menu_bar = Menu::new();
        let _ = menu_bar.append_items(&[&app_menu, &edit_menu, &window_menu]);
        menu_bar.init_for_nsapp();
        menu_bar
    };

    let mut tray = TrayController::try_new(initial_locale);
    let menu_proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        let _ = menu_proxy.send_event(GuiEvent::TrayMenu(ev.id));
    }));
    let tray_proxy = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
        if matches!(
            ev,
            TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }
        ) {
            let _ = tray_proxy.send_event(GuiEvent::TrayClick);
        }
    }));

    let mut wb = WindowBuilder::new()
        .with_title("KuroMask — Multi-Fingerprint Browser Studio")
        .with_inner_size(LogicalSize::new(1440.0, 920.0))
        .with_min_inner_size(LogicalSize::new(1060.0, 680.0));
    if let Some(icon) = load_window_icon() {
        wb = wb.with_window_icon(Some(icon));
    }
    let window = wb.build(&event_loop)?;

    let url = format!("http://{}/", bound_addr);
    let builder = WebViewBuilder::new()
        .with_url(&url)
        .with_background_color((14, 13, 22, 255));

    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd",
    ))]
    let _webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("GTK vbox unavailable");
        builder.build_gtk(vbox)?
    };

    #[cfg(not(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd",
    )))]
    let _webview = builder.build(&window)?;

    let _keep_proxy = proxy;
    #[cfg(target_os = "macos")]
    let _keep_menu = _macos_menu_bar;
    let rt_mgr = Arc::clone(&state.rt_mgr);
    let _keep_rt = tokio_rt;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                rt_mgr.stop_all();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(GuiEvent::TrayClick) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }
            Event::UserEvent(GuiEvent::TrayMenu(id)) => {
                if let Some(act) = tray.as_ref().and_then(|t| t.match_menu_id(&id)) {
                    match act {
                        TrayAction::ShowWindow => {
                            window.set_visible(true);
                            window.set_minimized(false);
                            window.set_focus();
                        }
                        TrayAction::StopAll => {
                            rt_mgr.stop_all();
                        }
                        TrayAction::Quit => {
                            rt_mgr.stop_all();
                            *control_flow = ControlFlow::Exit;
                        }
                    }
                }
            }
            Event::UserEvent(GuiEvent::UiCmd(cmd)) => match cmd {
                UiCommand::PickFile {
                    title,
                    filter_name,
                    extensions,
                    reply,
                } => {
                    let mut dlg = rfd::FileDialog::new().set_title(&title);
                    if let Some(name) = filter_name {
                        let exts: Vec<&str> = extensions.iter().map(|s| s.as_str()).collect();
                        dlg = dlg.add_filter(&name, &exts);
                    }
                    let _ = reply.send(dlg.pick_file());
                }
                UiCommand::SaveFile {
                    title,
                    file_name,
                    filter_name,
                    extensions,
                    reply,
                } => {
                    let mut dlg = rfd::FileDialog::new()
                        .set_title(&title)
                        .set_file_name(&file_name);
                    if let Some(name) = filter_name {
                        let exts: Vec<&str> = extensions.iter().map(|s| s.as_str()).collect();
                        dlg = dlg.add_filter(&name, &exts);
                    }
                    let _ = reply.send(dlg.save_file());
                }
                UiCommand::LocaleChanged(loc) => {
                    tray = TrayController::try_new(loc);
                }
            },
            _ => {}
        }
    });
}

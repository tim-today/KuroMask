use crate::i18n::{tr, Locale};
use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon as TrayIconImg, TrayIcon, TrayIconBuilder, TrayIconEvent};

const APP_ICON_64_PNG: &[u8] = include_bytes!("../../assets/icons/app_icon_64.png");
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../assets/icons/tray_icon.png");

fn decode_png_rgba(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some((rgba.into_raw(), w, h))
}

/// 加载应用窗口/Dock/任务栏图标。
pub fn load_window_icon() -> Option<egui::IconData> {
    let (rgba, width, height) = decode_png_rgba(APP_ICON_64_PNG)?;
    Some(egui::IconData {
        rgba,
        width,
        height,
    })
}

/// 将内嵌的应用图标加载为 egui 纹理，用于在顶栏展示精致的品牌徽标。
pub fn load_brand_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let (rgba, w, h) = decode_png_rgba(APP_ICON_64_PNG)?;
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture("kuromask_brand_logo", color_img, egui::TextureOptions::LINEAR))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    None,
    ShowWindow,
    StopAll,
    Quit,
}

/// 跨平台原生系统托盘 / macOS 菜单栏图标控制器。
pub struct TrayController {
    _tray: TrayIcon,
    show_id: MenuId,
    stop_all_id: MenuId,
    quit_id: MenuId,
}

impl TrayController {
    pub fn try_new(locale: Locale) -> Option<Self> {
        let t = tr(locale);
        let (rgba, w, h) = decode_png_rgba(TRAY_ICON_PNG)?;
        let icon = TrayIconImg::from_rgba(rgba, w, h).ok()?;

        let menu = Menu::new();
        let show_item = MenuItem::new(t.tray_show, true, None);
        let stop_all_item = MenuItem::new(t.tray_stop_all, true, None);
        let quit_item = MenuItem::new(t.tray_quit, true, None);

        let show_id = show_item.id().clone();
        let stop_all_id = stop_all_item.id().clone();
        let quit_id = quit_item.id().clone();

        let _ = menu.append(&show_item);
        let _ = menu.append(&stop_all_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&quit_item);

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("KuroMask — Multi-Fingerprint Browser Studio")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            _tray: tray,
            show_id,
            stop_all_id,
            quit_id,
        })
    }

    /// 非阻塞轮询托盘点击或菜单事件。
    pub fn poll_action(&self) -> TrayAction {
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.show_id {
                return TrayAction::ShowWindow;
            }
            if ev.id == self.stop_all_id {
                return TrayAction::StopAll;
            }
            if ev.id == self.quit_id {
                return TrayAction::Quit;
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if matches!(ev, TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }) {
                return TrayAction::ShowWindow;
            }
        }
        TrayAction::None
    }
}

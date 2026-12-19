pub mod editor;
pub mod icons;
pub mod modals;
pub mod theme;

use crate::api::AppState;
use crate::automation::RunRequest;
use crate::config::{save_app_config, ProfileConfig};
use crate::fingerprint::preset_pool::DevicePreset;
use crate::fingerprint::validator::{validate, Severity, ValidationContext, ValidationReport};
use crate::fingerprint::GenerateOptions;
use crate::gui::editor::{render_profile_editor_window, EditorAction};
use crate::gui::icons::{
    load_brand_logo_texture, load_window_icon, TrayAction, TrayController,
};
use crate::gui::modals::{
    ActiveModal, AutomationDraft, CookiesDraft, ProfileEditorState, SettingsDraft,
};
use crate::gui::theme::{
    action_button, badge, configure_visuals_and_fonts, kpi_card, sidebar_nav_item, spec_tile,
    status_badge, std_button, ACCENT_BLUE, ACCENT_CYAN, ACCENT_DANGER, ACCENT_OK, ACCENT_PURPLE,
    ACCENT_WARN, BG_MAIN, BG_SURFACE, BG_SURFACE_2, BORDER_SUBTLE, CONTROL_H, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::i18n::{tr, Locale};
use crate::proxy::{apply_preflight_to_profile, run_preflight};
use crate::runtime::{SessionStatus, StartOptions};
use crate::storage::cookies::{
    format_cookie_editor_json, format_netscape_cookies, parse_cookie_editor_json,
    parse_netscape_cookies,
};
use crate::storage::ListFilter;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use egui_extras::{Size, StripBuilder};
use std::collections::{BTreeSet, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

enum UiEvent {
    ToastOk(String),
    ToastErr(String),
    RefreshData,
    ShowValidation { title: String, report: ValidationReport },
    AutomationOutput(String),
    EditorFingerprintGenerated(Box<ProfileConfig>),
    EditorGenerateFailed(String),
}

struct ToastState {
    message: String,
    is_error: bool,
    until: Instant,
}

pub struct KuroMaskGuiApp {
    state: AppState,
    rt_handle: tokio::runtime::Handle,
    locale: Locale,
    logo_tex: Option<egui::TextureHandle>,
    tray: Option<TrayController>,
    presets: Vec<DevicePreset>,
    profiles: Vec<(ProfileConfig, SessionStatus)>,
    expanded_cards: HashSet<String>,
    selected_group: Option<String>,
    running_only: bool,
    search_query: String,
    modal: ActiveModal,
    toast: Option<ToastState>,
    tx: Sender<UiEvent>,
    rx: Receiver<UiEvent>,
    last_poll: Instant,
}

impl KuroMaskGuiApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: AppState,
        rt_handle: tokio::runtime::Handle,
    ) -> Self {
        let font_paths = state.adapter.gui_cjk_font_paths();
        configure_visuals_and_fonts(&cc.egui_ctx, &font_paths);

        let initial_locale = {
            let cfg = state.app_cfg.read().unwrap();
            Locale::from_code(&cfg.locale)
        };
        let logo_tex = load_brand_logo_texture(&cc.egui_ctx);
        let tray = TrayController::try_new(initial_locale);
        let presets = state.fp_reg.list_presets();
        let (tx, rx) = mpsc::channel();

        let mut app = Self {
            state,
            rt_handle,
            locale: initial_locale,
            logo_tex,
            tray,
            presets,
            profiles: Vec::new(),
            expanded_cards: HashSet::new(),
            selected_group: None,
            running_only: false,
            search_query: String::new(),
            modal: ActiveModal::None,
            toast: None,
            tx,
            rx,
            last_poll: Instant::now(),
        };
        app.reload_profiles();
        app
    }

    fn reload_profiles(&mut self) {
        if let Ok(list) = self.state.store.list(&ListFilter::default()) {
            self.profiles = list
                .into_iter()
                .map(|p| {
                    let st = self.state.rt_mgr.status(&p.profile_id);
                    (p, st)
                })
                .collect();
        }
    }

    fn set_toast(&mut self, msg: String, is_error: bool) {
        self.toast = Some(ToastState {
            message: msg,
            is_error,
            until: Instant::now() + Duration::from_secs(4),
        });
    }

    fn switch_locale(&mut self, next: Locale) {
        if self.locale == next {
            return;
        }
        self.locale = next;
        {
            let mut cfg = self.state.app_cfg.write().unwrap();
            cfg.locale = next.code().to_string();
            let _ = save_app_config(&cfg);
        }
        self.tray = TrayController::try_new(next);
    }

    fn poll_tray(&mut self, ctx: &egui::Context) {
        let act = self
            .tray
            .as_ref()
            .map(|t| t.poll_action())
            .unwrap_or(TrayAction::None);
        match act {
            TrayAction::None => {}
            TrayAction::ShowWindow => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            TrayAction::StopAll => {
                self.state.rt_mgr.stop_all();
                self.reload_profiles();
                self.set_toast("All running profiles stopped".into(), false);
            }
            TrayAction::Quit => {
                self.state.rt_mgr.stop_all();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn drain_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                UiEvent::ToastOk(m) => self.set_toast(m, false),
                UiEvent::ToastErr(m) => self.set_toast(m, true),
                UiEvent::RefreshData => self.reload_profiles(),
                UiEvent::ShowValidation { title, report } => {
                    self.modal = ActiveModal::Validation { title, report };
                }
                UiEvent::AutomationOutput(out) => {
                    if let ActiveModal::Automation(ref mut d) = self.modal {
                        d.output = out;
                        d.running = false;
                    }
                }
                UiEvent::EditorFingerprintGenerated(cfg) => {
                    if let ActiveModal::Editor(ref mut ed) = self.modal {
                        ed.apply_generated_fingerprint(*cfg);
                    }
                    self.set_toast("Fingerprint generated and loaded into editor".into(), false);
                }
                UiEvent::EditorGenerateFailed(err) => {
                    if let ActiveModal::Editor(ref mut ed) = self.modal {
                        ed.generating = false;
                    }
                    self.set_toast(err, true);
                }
            }
        }
    }

    fn open_create_editor(&mut self) {
        let cjk = self.state.adapter.host_cjk_fallback_fonts();
        let def_preset = self
            .presets
            .first()
            .map(|p| p.preset_id.clone())
            .unwrap_or_default();
        let opts = GenerateOptions {
            name: format!("Profile-{:02}", self.profiles.len() + 1),
            group: "default".into(),
            preset_id: def_preset,
            host_os: self.state.adapter.os_name().into(),
            host_cjk_fonts: cjk,
            ..Default::default()
        };
        let st = self.state.clone();
        match self.rt_handle.block_on(st.fp_reg.generate("preset_pool", &opts)) {
            Ok(cfg) => {
                self.modal = ActiveModal::Editor(Box::new(ProfileEditorState::from_profile(cfg, true)));
            }
            Err(e) => self.set_toast(e.to_string(), true),
        }
    }

    fn spawn_generate_for_editor(&self, provider: String, preset_id: String, target_os: String) {
        let st = self.state.clone();
        let tx = self.tx.clone();
        self.rt_handle.spawn(async move {
            let cjk = st.adapter.host_cjk_fallback_fonts();
            let opts = GenerateOptions {
                preset_id: if provider == "preset_pool" { preset_id } else { String::new() },
                target_os: if provider == "preset_pool" { String::new() } else { target_os },
                host_os: st.adapter.os_name().into(),
                host_cjk_fonts: cjk,
                ..Default::default()
            };
            match st.fp_reg.generate(&provider, &opts).await {
                Ok(cfg) => {
                    let _ = tx.send(UiEvent::EditorFingerprintGenerated(Box::new(cfg)));
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::EditorGenerateFailed(e.to_string()));
                }
            }
        });
    }

    fn spawn_start(&self, profile_id: String, name: String) {
        let st = self.state.clone();
        let tx = self.tx.clone();
        self.rt_handle.spawn(async move {
            match st.rt_mgr.start(&profile_id, StartOptions::default()).await {
                Ok(sess) => {
                    let _ = tx.send(UiEvent::RefreshData);
                    let _ = tx.send(UiEvent::ToastOk(format!(
                        "{} launched (PID {})",
                        name,
                        sess.pid.unwrap_or(0)
                    )));
                }
                Err((msg, Some(fail_st))) if fail_st.validation.is_some() => {
                    let _ = tx.send(UiEvent::ShowValidation {
                        title: format!("Launch Blocked — {}", name),
                        report: fail_st.validation.unwrap(),
                    });
                    let _ = tx.send(UiEvent::ToastErr(msg));
                }
                Err((msg, _)) => {
                    let _ = tx.send(UiEvent::ToastErr(msg));
                }
            }
        });
    }

    fn spawn_preflight(&self, profile_id: String, name: String) {
        let st = self.state.clone();
        let tx = self.tx.clone();
        self.rt_handle.spawn(async move {
            let Ok(mut cfg) = st.store.get(&profile_id) else {
                let _ = tx.send(UiEvent::ToastErr("profile not found".into()));
                return;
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
                    apply_preflight_to_profile(&mut cfg, &mut res);
                    let _ = st.store.update(&cfg);
                    let _ = tx.send(UiEvent::RefreshData);
                    let _ = tx.send(UiEvent::ToastOk(format!(
                        "{}: {} ({}) · {} ({}ms)",
                        name, res.exit_ip, res.country_code, res.timezone, res.latency_ms
                    )));
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::ToastErr(format!("{}: {}", name, e)));
                }
            }
        });
    }

    fn spawn_automation(&self, draft: &AutomationDraft) {
        let st = self.state.clone();
        let tx = self.tx.clone();
        let pid = draft.profile_id.clone();
        let req = RunRequest {
            action: draft.action.clone(),
            url: draft.url.clone(),
            engine: draft.engine.clone(),
            timeout_sec: 30,
        };
        self.rt_handle.spawn(async move {
            let Ok(cfg) = st.store.get(&pid) else {
                let _ = tx.send(UiEvent::AutomationOutput("Error: profile not found".into()));
                return;
            };
            let status = st.rt_mgr.status(&pid);
            match st.auto_ctl.run(&cfg, &status, &req).await {
                Ok(res) => {
                    let txt = serde_json::to_string_pretty(&res).unwrap_or_default();
                    let _ = tx.send(UiEvent::AutomationOutput(txt));
                }
                Err(e) => {
                    let _ = tx.send(UiEvent::AutomationOutput(format!("Error: {}", e)));
                }
            }
        });
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        let t = tr(self.locale);
        let cfg = self.state.app_cfg.read().unwrap().clone();
        let chromium_ok = self.state.rt_mgr.resolve_chromium_path().is_ok();
        let running_count = self.state.rt_mgr.running_count();

        egui::TopBottomPanel::top("top_bar")
            .exact_height(58.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.add(
                            egui::Image::new((tex.id(), egui::vec2(32.0, 32.0)))
                                .corner_radius(CornerRadius::same(8)),
                        );
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("KuroMask")
                                    .strong()
                                    .size(15.5)
                                    .color(Color32::WHITE),
                            );
                            badge(ui, "v1.0", ACCENT_CYAN);
                        });
                        ui.label(RichText::new(t.app_subtitle).size(11.0).color(TEXT_MUTED));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if std_button(ui, t.btn_settings, None, TEXT_PRIMARY).clicked() {
                            self.modal = ActiveModal::Settings(SettingsDraft {
                                chromium_path: cfg.chromium_path.clone(),
                                listen_addr: cfg.listen_addr.clone(),
                                data_dir: cfg.data_dir.display().to_string(),
                            });
                        }

                        egui::ComboBox::from_id_salt("lang_switcher")
                            .selected_text(format!("{}: {}", t.language_label, self.locale.display_name()))
                            .width(134.0)
                            .height(CONTROL_H)
                            .show_ui(ui, |ui| {
                                for loc in Locale::ALL {
                                    if ui.selectable_label(self.locale == loc, loc.display_name()).clicked() {
                                        self.switch_locale(loc);
                                    }
                                }
                            });

                        status_badge(
                            ui,
                            &format!("{}: {}", t.status_running, running_count),
                            if running_count > 0 { ACCENT_OK } else { TEXT_MUTED },
                            running_count > 0,
                        );
                        if chromium_ok {
                            status_badge(ui, t.status_chromium_ok, ACCENT_OK, true);
                        } else {
                            status_badge(ui, t.status_chromium_missing, ACCENT_WARN, true);
                        }
                        badge(
                            ui,
                            &format!("{} · {}", t.status_local_only, cfg.listen_addr),
                            ACCENT_BLUE,
                        );
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let t = tr(self.locale);
        let mut groups = BTreeSet::new();
        let mut running_items = Vec::new();
        for (p, st) in &self.profiles {
            groups.insert(p.group.clone());
            if st.running {
                running_items.push((p.profile_id.clone(), p.name.clone(), st.pid.unwrap_or(0)));
            }
        }

        egui::SidePanel::left("quick_switch_sidebar")
            .exact_width(224.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(12, 14)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(t.sidebar_quick_switch.to_uppercase())
                        .strong()
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);

                if sidebar_nav_item(
                    ui,
                    t.sidebar_all_profiles,
                    self.profiles.len(),
                    self.selected_group.is_none() && !self.running_only,
                    None,
                )
                .clicked()
                {
                    self.selected_group = None;
                    self.running_only = false;
                }
                if sidebar_nav_item(
                    ui,
                    t.sidebar_running_only,
                    running_items.len(),
                    self.running_only,
                    Some(if running_items.is_empty() {
                        TEXT_MUTED
                    } else {
                        ACCENT_OK
                    }),
                )
                .clicked()
                {
                    self.running_only = true;
                    self.selected_group = None;
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(
                    RichText::new(t.sidebar_groups.to_uppercase())
                        .strong()
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(4.0);
                for g in groups {
                    let count = self.profiles.iter().filter(|(p, _)| p.group == g).count();
                    let active = self.selected_group.as_deref() == Some(g.as_str());
                    if sidebar_nav_item(ui, &format!("# {}", g), count, active, None).clicked() {
                        self.selected_group = Some(g);
                        self.running_only = false;
                    }
                }

                if !running_items.is_empty() {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let (dot_r, _) = ui.allocate_exact_size(egui::vec2(8.0, 12.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_r.center(), 3.2, ACCENT_OK);
                        ui.label(
                            RichText::new(format!("{} ({})", t.status_running.to_uppercase(), running_items.len()))
                                .strong()
                                .size(10.5)
                                .color(ACCENT_OK),
                        );
                    });
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("running_dock").show(ui, |ui| {
                        for (pid_id, name, os_pid) in running_items {
                            egui::Frame::new()
                                .fill(BG_SURFACE_2)
                                .stroke(Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(16, 185, 129, 75),
                                ))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(egui::Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.horizontal_centered(|ui| {
                                        let (dr, _) = ui.allocate_exact_size(egui::vec2(8.0, 24.0), egui::Sense::hover());
                                        ui.painter().circle_filled(dr.center(), 3.0, ACCENT_OK);
                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 1.0;
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&name).strong().size(12.0).color(TEXT_PRIMARY),
                                                )
                                                .truncate(),
                                            );
                                            ui.label(
                                                RichText::new(format!("PID {}", os_pid))
                                                    .size(10.5)
                                                    .color(TEXT_MUTED),
                                            );
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if action_button(ui, t.btn_stop, ACCENT_DANGER).clicked() {
                                                if let Err(e) = self.state.rt_mgr.stop(&pid_id) {
                                                    self.set_toast(e.to_string(), true);
                                                } else {
                                                    self.reload_profiles();
                                                    self.set_toast(format!("Stopped: {}", name), false);
                                                }
                                            }
                                        });
                                    });
                                });
                            ui.add_space(5.0);
                        }
                    });
                }
            });
    }

    fn render_main_panel(&mut self, ctx: &egui::Context) {
        let t = tr(self.locale);
        let total_n = self.profiles.len();
        let running_n = self.profiles.iter().filter(|(_, s)| s.running).count();
        let proxied_n = self
            .profiles
            .iter()
            .filter(|(p, _)| p.network_and_proxy.proxy.enabled)
            .count();
        let pure_n = self
            .profiles
            .iter()
            .filter(|(p, _)| !p.automation.enabled)
            .count();

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_MAIN).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ctx, |ui| {
                // 满宽 4 列等分 KPI 卡片（StripBuilder 精确均分，无黑边空洞）
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 64.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        StripBuilder::new(ui)
                            .size(Size::remainder())
                            .size(Size::exact(10.0))
                            .size(Size::remainder())
                            .size(Size::exact(10.0))
                            .size(Size::remainder())
                            .size(Size::exact(10.0))
                            .size(Size::remainder())
                            .horizontal(|mut strip| {
                                strip.cell(|ui| kpi_card(ui, t.kpi_total, total_n.to_string(), ACCENT_BLUE));
                                strip.empty();
                                strip.cell(|ui| kpi_card(ui, t.kpi_running, running_n.to_string(), ACCENT_OK));
                                strip.empty();
                                strip.cell(|ui| kpi_card(ui, t.kpi_proxied, proxied_n.to_string(), ACCENT_CYAN));
                                strip.empty();
                                strip.cell(|ui| kpi_card(ui, t.kpi_manual_pure, pure_n.to_string(), ACCENT_PURPLE));
                            });
                    },
                );

                ui.add_space(12.0);

                // 统一 30px 高度的工具栏（搜索框与所有按钮完全齐平）
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), CONTROL_H),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .hint_text(t.search_placeholder)
                                .desired_width(320.0)
                                .min_size(egui::vec2(320.0, CONTROL_H))
                                .vertical_align(egui::Align::Center),
                        );
                        if std_button(ui, t.btn_refresh, None, TEXT_PRIMARY).clicked() {
                            self.reload_profiles();
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if std_button(ui, t.btn_new_profile, Some(ACCENT_BLUE), Color32::WHITE).clicked() {
                                self.open_create_editor();
                            }
                            if std_button(ui, t.btn_import_zip, None, TEXT_PRIMARY).clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("ZIP Backup", &["zip"])
                                    .pick_file()
                                {
                                    match std::fs::read(&path).and_then(|b| {
                                        self.state
                                            .store
                                            .import_zip_bytes(&b, true)
                                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
                                    }) {
                                        Ok(imp) => {
                                            self.reload_profiles();
                                            self.set_toast(format!("Imported: {}", imp.name), false);
                                        }
                                        Err(e) => self.set_toast(format!("Import ZIP failed: {}", e), true),
                                    }
                                }
                            }
                            if running_n > 0
                                && std_button(
                                    ui,
                                    t.btn_stop_all,
                                    Some(Color32::from_rgba_unmultiplied(244, 63, 94, 28)),
                                    ACCENT_DANGER,
                                )
                                .clicked()
                            {
                                self.state.rt_mgr.stop_all();
                                self.reload_profiles();
                                self.set_toast("All running profiles stopped".into(), false);
                            }
                        });
                    },
                );

                if let Some(toast) = &self.toast {
                    if Instant::now() < toast.until {
                        ui.add_space(8.0);
                        let col = if toast.is_error { ACCENT_DANGER } else { ACCENT_OK };
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 24))
                            .stroke(Stroke::new(1.0, col))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(12, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dr, _) = ui.allocate_exact_size(egui::vec2(8.0, 14.0), egui::Sense::hover());
                                    ui.painter().circle_filled(dr.center(), 3.2, col);
                                    ui.label(RichText::new(&toast.message).size(12.0).color(TEXT_PRIMARY));
                                });
                            });
                    }
                }

                ui.add_space(12.0);

                let q = self.search_query.trim().to_ascii_lowercase();
                let filtered: Vec<(ProfileConfig, SessionStatus)> = self
                    .profiles
                    .iter()
                    .filter(|(p, st)| {
                        if self.running_only && !st.running {
                            return false;
                        }
                        if let Some(g) = &self.selected_group {
                            if &p.group != g {
                                return false;
                            }
                        }
                        if !q.is_empty() {
                            let hay = format!(
                                "{} {} {} {} {} {} {} {}",
                                p.name,
                                p.profile_id,
                                p.group,
                                p.notes,
                                p.tags.join(" "),
                                p.graphics.webgl.unmasked_renderer,
                                p.network_and_proxy.locale_and_timezone.timezone,
                                p.network_and_proxy.locale_and_timezone.intl_locale,
                            )
                            .to_ascii_lowercase();
                            if !hay.contains(&q) {
                                return false;
                            }
                        }
                        true
                    })
                    .cloned()
                    .collect();

                if filtered.is_empty() {
                    ui.add_space(56.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(t.empty_profiles_hint).size(13.5).color(TEXT_MUTED));
                    });
                    return;
                }

                egui::ScrollArea::vertical().id_salt("profile_cards").show(ui, |ui| {
                    for (p, st) in filtered {
                        self.render_profile_card(ui, &p, &st);
                        ui.add_space(10.0);
                    }
                });
            });
    }

    fn render_profile_card(&mut self, ui: &mut egui::Ui, p: &ProfileConfig, st: &SessionStatus) {
        let t = tr(self.locale);
        let accent_rail = if st.running { ACCENT_OK } else { ACCENT_BLUE };
        let border_col = if st.running {
            Color32::from_rgba_unmultiplied(16, 185, 129, 115)
        } else {
            BORDER_SUBTLE
        };
        let is_expanded = self.expanded_cards.contains(&p.profile_id);

        egui::Frame::new()
            .fill(BG_SURFACE)
            .stroke(Stroke::new(1.0, border_col))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                // 1. 卡片顶栏（精确 28px 垂直居中对齐）
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 28.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let (rail, _) = ui.allocate_exact_size(egui::vec2(3.5, 18.0), egui::Sense::hover());
                        ui.painter().rect_filled(rail, CornerRadius::same(2), accent_rail);
                        ui.label(RichText::new(&p.name).strong().size(14.5).color(Color32::WHITE));
                        badge(ui, &p.group, ACCENT_BLUE);
                        for tag in &p.tags {
                            badge(ui, tag, TEXT_MUTED);
                        }
                        if st.running {
                            status_badge(
                                ui,
                                &format!("{} · PID {}", t.status_running, st.pid.unwrap_or(0)),
                                ACCENT_OK,
                                true,
                            );
                        } else {
                            status_badge(ui, t.status_stopped, TEXT_MUTED, false);
                        }

                        // Commonness pill right in header
                        let score_pct = (p.fingerprint_source.commonness_score * 100.0).round() as u32;
                        let score_col = if score_pct >= 70 {
                            ACCENT_OK
                        } else if score_pct >= 35 {
                            ACCENT_WARN
                        } else {
                            ACCENT_DANGER
                        };
                        badge(ui, &format!("{} {}%", t.badge_commonness, score_pct), score_col);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if st.running {
                                let btn = egui::Button::new(
                                    RichText::new(t.btn_stop).strong().size(12.5).color(Color32::WHITE),
                                )
                                .fill(ACCENT_DANGER)
                                .stroke(Stroke::NONE)
                                .min_size(egui::vec2(78.0, 28.0))
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(btn).clicked() {
                                    if let Err(e) = self.state.rt_mgr.stop(&p.profile_id) {
                                        self.set_toast(e.to_string(), true);
                                    } else {
                                        self.reload_profiles();
                                        self.set_toast(format!("Stopped: {}", p.name), false);
                                    }
                                }
                            } else {
                                let btn = egui::Button::new(
                                    RichText::new(t.btn_start).strong().size(12.5).color(Color32::WHITE),
                                )
                                .fill(ACCENT_OK)
                                .stroke(Stroke::NONE)
                                .min_size(egui::vec2(78.0, 28.0))
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(btn).clicked() {
                                    self.spawn_start(p.profile_id.clone(), p.name.clone());
                                }
                            }
                        });
                    },
                );

                ui.add_space(10.0);

                // 2. 4 宫格独立指纹指标卡（StripBuilder 等宽分栏 + 独立浅底卡片 + 单行截断不碰撞）
                let os = &p.os_and_ua;
                let sc = &p.screen;
                let lt = &p.network_and_proxy.locale_and_timezone;
                let px = &p.network_and_proxy.proxy;
                let pf = &p.network_and_proxy.ip_preflight;

                let tile1_l1 = format!(
                    "{} {} · {} · Chrome {}",
                    os.client_hints.platform,
                    os.os_version,
                    os.arch,
                    os.browser_version.split('.').next().unwrap_or("")
                );
                let tile1_l2 = format!(
                    "{}C / {}GB · {}×{} @{}x ({}bit)",
                    p.hardware.hardware_concurrency,
                    p.hardware.device_memory,
                    sc.width,
                    sc.height,
                    sc.device_scale_factor,
                    sc.color_depth
                );
                let tile1_tip = format!(
                    "UA: {}\nPlatform: {}\nScreen: {}×{} (Avail {}×{}, Win {}×{})",
                    os.user_agent,
                    os.navigator_platform,
                    sc.width,
                    sc.height,
                    sc.avail_width,
                    sc.avail_height,
                    sc.initial_window_width,
                    sc.initial_window_height
                );

                let tile2_l1 = short_gpu_name(&p.graphics.webgl.unmasked_renderer);
                let tile2_l2 = format!(
                    "Canvas ±{} · Audio {}k · {} Fonts (+{} CJK)",
                    p.graphics.canvas.lsb_noise_amplitude,
                    p.audio.sample_rate / 1000,
                    p.fonts.allowed_fonts.len(),
                    p.fonts.host_cjk_fallback_policy.preserved_cjk_fonts.len()
                );
                let tile2_tip = format!(
                    "Vendor: {}\nRenderer: {}\nWebGPU: {} ({}/{})\nSeed: {} ({})",
                    p.graphics.webgl.unmasked_vendor,
                    p.graphics.webgl.unmasked_renderer,
                    if p.graphics.webgpu.enabled { "ON" } else { "OFF" },
                    p.graphics.webgpu.vendor,
                    p.graphics.webgpu.architecture,
                    p.fingerprint_seed,
                    p.farbling_scope
                );

                let tile3_l1 = format!("{}  ·  {}", lt.intl_locale, lt.timezone);
                let tile3_l2 = format!("Langs: {}", lt.languages.join(", "));
                let tile3_tip = format!(
                    "Intl: {}\nAccept-Language: {}\nTimezone: {} ({})\nGeolocation: {}",
                    lt.intl_locale,
                    lt.accept_language,
                    lt.timezone,
                    lt.timezone_enforcement,
                    p.network_and_proxy.geolocation.mode
                );

                let proxy_short = if px.enabled {
                    format!("{} {}:{}", px.protocol.to_ascii_uppercase(), px.host, px.port)
                } else {
                    t.label_direct.to_string()
                };
                let exit_short = if pf.last_exit_ip.is_empty() {
                    proxy_short.clone()
                } else {
                    format!("{} · {} ({})", proxy_short, pf.last_exit_ip, pf.last_country_code)
                };
                let mode_l2 = format!(
                    "{}  ·  {}",
                    if p.extension_preset.builtin_translate.enabled {
                        t.badge_translate_on
                    } else {
                        t.badge_translate_off
                    },
                    if p.automation.enabled {
                        format!("L2: {}", p.automation.engine)
                    } else {
                        t.badge_manual_pure.to_string()
                    }
                );
                let tile4_tip = format!(
                    "Proxy: {}\nExit IP: {} ({}, {})\nWebRTC: {}\nMode: {}",
                    proxy_short,
                    pf.last_exit_ip,
                    pf.last_country_code,
                    pf.last_city,
                    p.network_and_proxy.webrtc.policy,
                    mode_l2
                );

                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 62.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        StripBuilder::new(ui)
                            .size(Size::remainder())
                            .size(Size::exact(8.0))
                            .size(Size::remainder())
                            .size(Size::exact(8.0))
                            .size(Size::remainder())
                            .size(Size::exact(8.0))
                            .size(Size::remainder())
                            .horizontal(|mut strip| {
                                strip.cell(|ui| {
                                    spec_tile(ui, "SYSTEM & DISPLAY", &tile1_l1, &tile1_l2, None, Some(&tile1_tip));
                                });
                                strip.empty();
                                strip.cell(|ui| {
                                    spec_tile(ui, "GPU & FARBLING", &tile2_l1, &tile2_l2, Some(ACCENT_CYAN), Some(&tile2_tip));
                                });
                                strip.empty();
                                strip.cell(|ui| {
                                    spec_tile(ui, "LOCALE & TIMEZONE", &tile3_l1, &tile3_l2, None, Some(&tile3_tip));
                                });
                                strip.empty();
                                strip.cell(|ui| {
                                    spec_tile(
                                        ui,
                                        "NETWORK & ISOLATION",
                                        &exit_short,
                                        &mode_l2,
                                        Some(if p.automation.enabled { ACCENT_PURPLE } else { ACCENT_OK }),
                                        Some(&tile4_tip),
                                    );
                                });
                            });
                    },
                );

                // 3. 展开全量指纹明细（整齐紧凑键值对表格）
                if is_expanded {
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(BG_SURFACE_2)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(egui::Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            render_expanded_fingerprint_details(ui, t, p);
                        });
                }

                ui.add_space(8.0);

                // 4. 卡片底栏（统一 25px 紧凑按钮，左侧常规操作、右侧危险删除）
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 26.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let exp_lbl = if is_expanded {
                            t.btn_collapse_fp
                        } else {
                            t.btn_expand_fp
                        };
                        if action_button(ui, exp_lbl, ACCENT_CYAN).clicked() {
                            if is_expanded {
                                self.expanded_cards.remove(&p.profile_id);
                            } else {
                                self.expanded_cards.insert(p.profile_id.clone());
                            }
                        }
                        if action_button(ui, t.btn_preflight, TEXT_PRIMARY).clicked() {
                            self.spawn_preflight(p.profile_id.clone(), p.name.clone());
                        }
                        if action_button(ui, t.btn_validate, TEXT_PRIMARY).clicked() {
                            let cjk = self.state.adapter.host_cjk_fallback_fonts();
                            let seeds = self.state.store.all_seeds(&p.profile_id).unwrap_or_default();
                            let report = validate(
                                p,
                                &ValidationContext {
                                    host_os: self.state.adapter.os_name(),
                                    host_cjk_fonts: &cjk,
                                    existing_seeds: Some(&seeds),
                                    ..Default::default()
                                },
                            );
                            self.modal = ActiveModal::Validation {
                                title: format!("{} — {}", t.modal_validate_title, p.name),
                                report,
                            };
                        }
                        if action_button(ui, t.btn_edit, TEXT_PRIMARY).clicked() {
                            self.modal = ActiveModal::Editor(Box::new(
                                ProfileEditorState::from_profile(p.clone(), false),
                            ));
                        }
                        if action_button(ui, t.btn_cookies, TEXT_PRIMARY).clicked() {
                            let cookies = self
                                .state
                                .store
                                .load_profile_cookies(&p.profile_id)
                                .unwrap_or_default();
                            let content = format_cookie_editor_json(&cookies).unwrap_or_default();
                            self.modal = ActiveModal::Cookies(CookiesDraft {
                                profile_id: p.profile_id.clone(),
                                profile_name: p.name.clone(),
                                format: "json".to_string(),
                                replace: false,
                                content,
                            });
                        }
                        if action_button(ui, t.btn_clone, TEXT_PRIMARY).clicked() {
                            match self.state.store.clone_profile(&p.profile_id, None) {
                                Ok(c) => {
                                    self.reload_profiles();
                                    self.set_toast(format!("Cloned (new seed): {}", c.name), false);
                                }
                                Err(e) => self.set_toast(e.to_string(), true),
                            }
                        }
                        if action_button(ui, t.btn_export_zip, TEXT_PRIMARY).clicked() {
                            if st.running {
                                self.set_toast("Stop profile before exporting ZIP backup".into(), true);
                            } else if let Some(path) = rfd::FileDialog::new()
                                .set_file_name(format!("{}-backup.zip", p.profile_id))
                                .save_file()
                            {
                                match self
                                    .state
                                    .store
                                    .export_zip_bytes(&p.profile_id)
                                    .and_then(|b| std::fs::write(&path, b).map_err(Into::into))
                                {
                                    Ok(()) => self.set_toast(
                                        format!("Exported ZIP to {}", path.display()),
                                        false,
                                    ),
                                    Err(e) => self.set_toast(e.to_string(), true),
                                }
                            }
                        }
                        if p.automation.enabled && st.running && action_button(ui, t.btn_automation, ACCENT_PURPLE).clicked() {
                            self.modal = ActiveModal::Automation(AutomationDraft {
                                profile_id: p.profile_id.clone(),
                                profile_name: p.name.clone(),
                                cdp_endpoint: st.cdp_endpoint.clone(),
                                engine: p.automation.engine.clone(),
                                action: "probe_stealth".to_string(),
                                url: "https://example.com".to_string(),
                                output: String::new(),
                                running: false,
                            });
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if action_button(ui, t.btn_delete, ACCENT_DANGER).clicked() {
                                self.modal = ActiveModal::ConfirmDelete {
                                    profile_id: p.profile_id.clone(),
                                    profile_name: p.name.clone(),
                                };
                            }
                        });
                    },
                );
            });
    }

    fn render_modals(&mut self, ctx: &egui::Context) {
        let t = tr(self.locale);
        let mut close_modal = false;
        let mut trigger_auto: Option<AutomationDraft> = None;
        let mut trigger_gen: Option<(String, String, String)> = None;
        let mut pending_toast: Option<(String, bool)> = None;
        let mut pending_reload = false;
        let mut next_modal: Option<ActiveModal> = None;

        match &mut self.modal {
            ActiveModal::None => {}
            ActiveModal::Editor(ed) => {
                match render_profile_editor_window(ctx, t, &self.presets, ed) {
                    EditorAction::None => {}
                    EditorAction::Cancel => close_modal = true,
                    EditorAction::GenerateFromEngine {
                        provider,
                        preset_id,
                        target_os,
                    } => {
                        trigger_gen = Some((provider, preset_id, target_os));
                    }
                    EditorAction::Submit => match ed.finalize_profile() {
                        Ok(mut next_cfg) => {
                            let cjk = self.state.adapter.host_cjk_fallback_fonts();
                            let _ = next_cfg.ensure_defaults(self.state.adapter.os_name(), &cjk);
                            let seeds = self
                                .state
                                .store
                                .all_seeds(if ed.is_create { "" } else { &next_cfg.profile_id })
                                .unwrap_or_default();
                            let report = validate(
                                &next_cfg,
                                &ValidationContext {
                                    host_os: self.state.adapter.os_name(),
                                    host_cjk_fonts: &cjk,
                                    existing_seeds: Some(&seeds),
                                    ..Default::default()
                                },
                            );
                            if report.blocked {
                                next_modal = Some(ActiveModal::Validation {
                                    title: format!("Blocked — {}", next_cfg.name),
                                    report,
                                });
                            } else if ed.is_create {
                                match self.state.store.create(&next_cfg) {
                                    Ok(created) => {
                                        close_modal = true;
                                        pending_reload = true;
                                        pending_toast =
                                            Some((format!("Created: {}", created.name), false));
                                    }
                                    Err(e) => pending_toast = Some((e.to_string(), true)),
                                }
                            } else {
                                match self.state.store.update(&next_cfg) {
                                    Ok(updated) => {
                                        close_modal = true;
                                        pending_reload = true;
                                        pending_toast =
                                            Some((format!("Saved: {}", updated.name), false));
                                    }
                                    Err(e) => pending_toast = Some((e.to_string(), true)),
                                }
                            }
                        }
                        Err(e) => pending_toast = Some((e, true)),
                    },
                }
            }
            ActiveModal::Cookies(draft) => {
                let mut reload_fmt = false;
                let mut import_clicked = false;
                let mut export_clicked = false;
                egui::Window::new(format!("{} — {}", t.modal_cookies_title, draft.profile_name))
                    .collapsible(false)
                    .resizable(true)
                    .default_width(600.0)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(t.cookies_format_label);
                            let prev = draft.format.clone();
                            egui::ComboBox::from_id_salt("ck_fmt")
                                .selected_text(&draft.format)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut draft.format, "json".into(), "Cookie-Editor JSON");
                                    ui.selectable_value(&mut draft.format, "netscape".into(), "Netscape cookies.txt");
                                });
                            if draft.format != prev {
                                reload_fmt = true;
                            }
                            ui.checkbox(&mut draft.replace, t.cookies_replace_label);
                        });
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut draft.content)
                                    .code_editor()
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(15),
                            );
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if std_button(ui, t.btn_close, None, TEXT_PRIMARY).clicked() {
                                close_modal = true;
                            }
                            if std_button(ui, t.btn_export_cookies, None, TEXT_PRIMARY).clicked() {
                                export_clicked = true;
                            }
                            if std_button(ui, t.btn_import_cookies, Some(ACCENT_BLUE), Color32::WHITE).clicked() {
                                import_clicked = true;
                            }
                        });
                    });

                if reload_fmt {
                    let cookies = self
                        .state
                        .store
                        .load_profile_cookies(&draft.profile_id)
                        .unwrap_or_default();
                    draft.content = if draft.format == "netscape" {
                        format_netscape_cookies(&cookies)
                    } else {
                        format_cookie_editor_json(&cookies).unwrap_or_default()
                    };
                }
                if export_clicked {
                    let ext = if draft.format == "netscape" { "txt" } else { "json" };
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(format!("{}-cookies.{}", draft.profile_id, ext))
                        .save_file()
                    {
                        match std::fs::write(&path, &draft.content) {
                            Ok(()) => pending_toast = Some((format!("Saved cookies to {}", path.display()), false)),
                            Err(e) => pending_toast = Some((e.to_string(), true)),
                        }
                    }
                }
                if import_clicked {
                    let parsed = if draft.format == "netscape" {
                        parse_netscape_cookies(&draft.content)
                    } else {
                        parse_cookie_editor_json(&draft.content)
                    };
                    match parsed {
                        Ok(entries) => {
                            let n = entries.len();
                            match self
                                .state
                                .store
                                .save_profile_cookies(&draft.profile_id, entries, draft.replace)
                            {
                                Ok(total) => {
                                    pending_toast = Some((format!("Imported {} cookies (total {})", n, total), false));
                                }
                                Err(e) => pending_toast = Some((e.to_string(), true)),
                            }
                        }
                        Err(e) => pending_toast = Some((e.to_string(), true)),
                    }
                }
            }
            ActiveModal::Validation { title, report } => {
                egui::Window::new(title.as_str())
                    .collapsible(false)
                    .resizable(true)
                    .default_width(580.0)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        if report.valid {
                            status_badge(ui, t.validation_passed, ACCENT_OK, true);
                        } else {
                            status_badge(ui, t.validation_blocked, ACCENT_DANGER, true);
                        }
                        ui.add_space(8.0);
                        if report.issues.is_empty() {
                            ui.label(RichText::new(t.validation_no_warnings).color(TEXT_MUTED));
                        } else {
                            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                                for it in &report.issues {
                                    let col = if it.severity == Severity::Block {
                                        ACCENT_DANGER
                                    } else {
                                        ACCENT_WARN
                                    };
                                    egui::Frame::new()
                                        .fill(BG_SURFACE_2)
                                        .stroke(Stroke::new(1.0, col))
                                        .corner_radius(CornerRadius::same(7))
                                        .inner_margin(egui::Margin::symmetric(10, 7))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                badge(ui, &format!("{} {:?}", it.rule_id, it.severity), col);
                                                ui.label(RichText::new(&it.field).size(11.5).color(TEXT_SECONDARY));
                                            });
                                            ui.label(&it.message);
                                            if !it.suggestion.is_empty() {
                                                ui.label(
                                                    RichText::new(&it.suggestion)
                                                        .size(11.5)
                                                        .color(TEXT_MUTED),
                                                );
                                            }
                                        });
                                    ui.add_space(6.0);
                                }
                            });
                        }
                        ui.separator();
                        if std_button(ui, t.btn_close, None, TEXT_PRIMARY).clicked() {
                            close_modal = true;
                        }
                    });
            }
            ActiveModal::Automation(draft) => {
                egui::Window::new(format!("{} — {}", t.modal_automation_title, draft.profile_name))
                    .collapsible(false)
                    .resizable(true)
                    .default_width(580.0)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(
                            RichText::new(format!("CDP Endpoint: {}", draft.cdp_endpoint))
                                .size(12.0)
                                .color(ACCENT_PURPLE),
                        );
                        ui.label(
                            RichText::new(format!(
                                "REST API: POST http://127.0.0.1:17980/api/v1/profiles/{}/automation/run",
                                draft.profile_id
                            ))
                            .size(11.0)
                            .color(TEXT_MUTED),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.hyperlink_to("Patchright", "https://github.com/Kaliiiiiiiiii-Vinyzu/patchright-python");
                            ui.label("·");
                            ui.hyperlink_to("nodriver", "https://github.com/ultrafunkamsterdam/nodriver");
                            ui.label("·");
                            ui.hyperlink_to("Zendriver", "https://github.com/cdpdriver/zendriver");
                            ui.label("·");
                            ui.hyperlink_to("CDP Docs", "https://chromedevtools.github.io/devtools-protocol/");
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(t.label_automation_engine);
                            egui::ComboBox::from_id_salt("a_eng")
                                .selected_text(&draft.engine)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut draft.engine, "patchright".into(), "patchright");
                                    ui.selectable_value(&mut draft.engine, "nodriver".into(), "nodriver");
                                    ui.selectable_value(&mut draft.engine, "zendriver".into(), "zendriver");
                                });
                            egui::ComboBox::from_id_salt("a_act")
                                .selected_text(if draft.action == "probe_stealth" {
                                    t.auto_action_probe
                                } else {
                                    t.auto_action_open
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut draft.action, "probe_stealth".into(), t.auto_action_probe);
                                    ui.selectable_value(&mut draft.action, "open_url".into(), t.auto_action_open);
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label(t.auto_target_url);
                            ui.add(egui::TextEdit::singleline(&mut draft.url).desired_width(400.0));
                        });
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut draft.output)
                                    .code_editor()
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(12),
                            );
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if std_button(ui, t.btn_close, None, TEXT_PRIMARY).clicked() {
                                close_modal = true;
                            }
                            if ui
                                .add_enabled(
                                    !draft.running,
                                    egui::Button::new(RichText::new(t.btn_execute).color(Color32::WHITE))
                                        .fill(ACCENT_PURPLE)
                                        .min_size(egui::vec2(0.0, CONTROL_H)),
                                )
                                .clicked()
                            {
                                draft.running = true;
                                draft.output = "Running...".to_string();
                                trigger_auto = Some(draft.clone());
                            }
                        });
                    });
            }
            ActiveModal::Settings(draft) => {
                let mut save_settings = false;
                let mut redetect = false;
                egui::Window::new(t.modal_settings_title)
                    .collapsible(false)
                    .resizable(false)
                    .default_width(560.0)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(RichText::new(format!("Data Dir: {}", draft.data_dir)).size(11.5).color(TEXT_MUTED));
                        ui.label(RichText::new(format!("L1 Loopback API: http://{}", draft.listen_addr)).size(11.5).color(TEXT_MUTED));
                        ui.add_space(8.0);
                        ui.label(RichText::new(t.label_chromium_path).strong().size(12.0));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut draft.chromium_path)
                                    .desired_width(370.0)
                                    .min_size(egui::vec2(370.0, CONTROL_H)),
                            );
                            if std_button(ui, "...", None, TEXT_PRIMARY).clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_file() {
                                    draft.chromium_path = p.display().to_string();
                                }
                            }
                            if std_button(ui, "Auto", None, ACCENT_CYAN).clicked() {
                                redetect = true;
                            }
                        });
                        ui.add_space(6.0);
                        egui::Frame::new()
                            .fill(BG_SURFACE_2)
                            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Chromium Download & Setup Guide")
                                        .strong()
                                        .size(12.0)
                                        .color(ACCENT_CYAN),
                                );
                                ui.label(
                                    RichText::new("KuroMask requires a local Chromium / Chrome binary. Recommended installs:")
                                        .size(11.0)
                                        .color(TEXT_SECONDARY),
                                );
                                ui.label(
                                    RichText::new("• macOS: brew install --cask chromium  (binary inside .app/Contents/MacOS/Chromium)")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.label(
                                    RichText::new("• Windows: winget install Hibbiki.Chromium  (select chrome.exe)")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(3.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.hyperlink_to(
                                        "Chrome for Testing (Official)",
                                        "https://googlechromelabs.github.io/chrome-for-testing/",
                                    );
                                    ui.label("·");
                                    ui.hyperlink_to(
                                        "Chromium Downloads",
                                        "https://www.chromium.org/getting-involved/download-chromium/",
                                    );
                                    ui.label("·");
                                    ui.hyperlink_to(
                                        "Ungoogled Chromium",
                                        "https://github.com/ungoogled-software/ungoogled-chromium",
                                    );
                                });
                            });
                        ui.add_space(6.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            if std_button(ui, t.btn_cancel, None, TEXT_PRIMARY).clicked() {
                                close_modal = true;
                            }
                            if std_button(ui, t.btn_save, Some(ACCENT_BLUE), Color32::WHITE).clicked() {
                                save_settings = true;
                                close_modal = true;
                            }
                        });
                    });
                if redetect {
                    draft.chromium_path.clear();
                    if let Ok(detected) = self.state.adapter.detect_chromium(&self.state.app_cfg.read().unwrap().data_dir) {
                        draft.chromium_path = detected.display().to_string();
                        pending_toast = Some((format!("Detected Chromium: {}", draft.chromium_path), false));
                    } else {
                        pending_toast = Some(("No Chromium binary auto-detected; please download or browse".into(), true));
                    }
                }
                if save_settings {
                    let mut cfg = self.state.app_cfg.write().unwrap();
                    cfg.chromium_path = draft.chromium_path.trim().to_string();
                    let _ = save_app_config(&cfg);
                    pending_toast = Some(("Settings saved".into(), false));
                }
            }
            ActiveModal::ConfirmDelete {
                profile_id,
                profile_name,
            } => {
                let pid = profile_id.clone();
                let pname = profile_name.clone();
                let mut confirmed = false;
                egui::Window::new(t.confirm_delete_title)
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.label(format!("[{}] {}", pname, t.confirm_delete_msg));
                        ui.separator();
                        ui.horizontal(|ui| {
                            if std_button(ui, t.btn_cancel, None, TEXT_PRIMARY).clicked() {
                                close_modal = true;
                            }
                            if std_button(ui, t.btn_delete, Some(ACCENT_DANGER), Color32::WHITE).clicked() {
                                confirmed = true;
                                close_modal = true;
                            }
                        });
                    });
                if confirmed {
                    let _ = self.state.rt_mgr.stop(&pid);
                    match self.state.store.delete(&pid) {
                        Ok(()) => {
                            pending_reload = true;
                            pending_toast = Some((format!("Deleted: {}", pname), false));
                        }
                        Err(e) => pending_toast = Some((e.to_string(), true)),
                    }
                }
            }
        }

        if let Some(m) = next_modal {
            self.modal = m;
        } else if close_modal {
            self.modal = ActiveModal::None;
        }
        if pending_reload {
            self.reload_profiles();
        }
        if let Some((msg, is_err)) = pending_toast {
            self.set_toast(msg, is_err);
        }
        if let Some((prov, pid, tos)) = trigger_gen {
            self.spawn_generate_for_editor(prov, pid, tos);
        }
        if let Some(d) = trigger_auto {
            self.spawn_automation(&d);
        }
    }
}

fn short_gpu_name(renderer: &str) -> String {
    if let Some(idx) = renderer.find("Renderer:") {
        let rest = renderer[idx + 9..].trim();
        return rest.split(',').next().unwrap_or(rest).trim().to_string();
    }
    if let Some(rest) = renderer.strip_prefix("ANGLE (") {
        let parts: Vec<&str> = rest.split(',').collect();
        if parts.len() >= 2 {
            return parts[1].split('(').next().unwrap_or(parts[1]).trim().to_string();
        }
    }
    renderer.chars().take(36).collect()
}

fn render_expanded_fingerprint_details(ui: &mut egui::Ui, t: &crate::i18n::Text, p: &ProfileConfig) {
    let os = &p.os_and_ua;
    let sc = &p.screen;
    let gl = &p.graphics.webgl;
    let gpu = &p.graphics.webgpu;
    let lt = &p.network_and_proxy.locale_and_timezone;
    let geo = &p.network_and_proxy.geolocation;
    let rtc = &p.network_and_proxy.webrtc;

    egui::Grid::new(format!("fp_detail_{}", p.profile_id))
        .num_columns(2)
        .spacing([16.0, 5.0])
        .show(ui, |ui| {
            let mut row = |k: &str, v: String| {
                ui.label(RichText::new(k).strong().size(11.5).color(TEXT_MUTED));
                ui.add(egui::Label::new(RichText::new(v).size(11.5).color(TEXT_PRIMARY)).wrap());
                ui.end_row();
            };

            row(
                "Profile ID / Seed",
                format!(
                    "{}  ·  {} ({})",
                    p.profile_id, p.fingerprint_seed, p.farbling_scope
                ),
            );
            row(t.label_user_agent, os.user_agent.clone());
            row(
                "Client Hints",
                format!(
                    "Platform={} {} · Arch={}/{} · Brands={}",
                    os.client_hints.platform,
                    os.client_hints.platform_version,
                    os.client_hints.architecture,
                    os.client_hints.bitness,
                    os.client_hints
                        .brands
                        .iter()
                        .map(|b| format!("{} v{}", b.brand, b.version))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
            row(
                t.tab_hw_screen,
                format!(
                    "CPU {} cores · Mem {} GB · Touch {} · Screen {}×{} · Avail {}×{} (+{},{}) · Win {}×{} · DPR {} · {}bit",
                    p.hardware.hardware_concurrency,
                    p.hardware.device_memory,
                    p.hardware.max_touch_points,
                    sc.width,
                    sc.height,
                    sc.avail_width,
                    sc.avail_height,
                    sc.avail_left,
                    sc.avail_top,
                    sc.initial_window_width,
                    sc.initial_window_height,
                    sc.device_scale_factor,
                    sc.color_depth
                ),
            );
            row(
                t.label_webgl_vendor,
                format!(
                    "{} · MaxTex={} · Ext={} · ReadPixelsFarb={}",
                    gl.unmasked_vendor,
                    gl.max_texture_size.unwrap_or(16384),
                    gl.extensions.len(),
                    gl.read_pixels_farbling
                ),
            );
            row(t.label_webgl_renderer, gl.unmasked_renderer.clone());
            row(
                "WebGPU / Canvas / Audio",
                format!(
                    "WebGPU: {} ({}/{}/{}) · Canvas: {} (±{}, W:{}, I:{}) · Audio: {} ({}Hz, {}ch, eps={:e})",
                    if gpu.enabled { "ON" } else { "OFF" },
                    gpu.vendor,
                    gpu.architecture,
                    gpu.limits_profile,
                    p.graphics.canvas.mode,
                    p.graphics.canvas.lsb_noise_amplitude,
                    p.graphics.canvas.sync_workers,
                    p.graphics.canvas.sync_iframes,
                    p.audio.mode,
                    p.audio.sample_rate,
                    p.audio.channel_count,
                    p.audio.noise_epsilon
                ),
            );
            row(
                "Fonts & Host CJK",
                format!(
                    "Pack={} · Jitter={}px · HostCJK=[{}] · Allowed({})=[{}]",
                    p.fonts.target_os_font_pack,
                    p.fonts.text_metrics_subpixel_jitter,
                    p.fonts.host_cjk_fallback_policy.preserved_cjk_fonts.join(", "),
                    p.fonts.allowed_fonts.len(),
                    p.fonts.allowed_fonts.join(", ")
                ),
            );
            row(
                t.tab_locale_geo_webrtc,
                format!(
                    "Intl={} · Accept-Language={} · Languages=[{}] · TZ={} ({}, auto={})",
                    lt.intl_locale,
                    lt.accept_language,
                    lt.languages.join(", "),
                    lt.timezone,
                    lt.timezone_enforcement,
                    lt.auto_align_with_exit_ip
                ),
            );
            row(
                "Geolocation / WebRTC",
                format!(
                    "Geo={} ({:.4}, {:.4}, ±{}m) · WebRTC={} (ReplaceICE={}, Pub={}, Local={})",
                    geo.mode,
                    geo.latitude,
                    geo.longitude,
                    geo.accuracy,
                    rtc.policy,
                    rtc.replace_ice_candidate_ip,
                    if rtc.spoofed_public_ip.is_empty() { "-" } else { &rtc.spoofed_public_ip },
                    if rtc.spoofed_local_ip.is_empty() { "-" } else { &rtc.spoofed_local_ip }
                ),
            );
        });
}

impl eframe::App for KuroMaskGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_tray(ctx);
        self.drain_events();
        if self.last_poll.elapsed() >= Duration::from_secs(2) {
            self.reload_profiles();
            self.last_poll = Instant::now();
        }
        self.render_top_bar(ctx);
        self.render_sidebar(ctx);
        self.render_main_panel(ctx);
        self.render_modals(ctx);
        ctx.request_repaint_after(Duration::from_millis(200));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.rt_mgr.stop_all();
    }
}

pub fn run_native_gui(state: AppState, rt_handle: tokio::runtime::Handle) -> anyhow::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("KuroMask — Multi-Fingerprint Browser Studio")
        .with_inner_size([1340.0, 840.0])
        .with_min_inner_size([1060.0, 680.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "KuroMask",
        options,
        Box::new(move |cc| Ok(Box::new(KuroMaskGuiApp::new(cc, state, rt_handle)))),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {}", e))
}

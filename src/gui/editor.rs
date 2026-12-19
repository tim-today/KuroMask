use crate::fingerprint::preset_pool::DevicePreset;
use crate::gui::modals::{EditorTab, ProfileEditorState};
use crate::gui::theme::{ACCENT_BLUE, ACCENT_PURPLE, BG_SURFACE_2, BORDER, TEXT_MUTED};
use crate::i18n::Text;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};

pub enum EditorAction {
    None,
    Cancel,
    Submit,
    GenerateFromEngine {
        provider: String,
        preset_id: String,
        target_os: String,
    },
}

/// 渲染完整的 6 标签页指纹编辑器（新建预览微调 & 编辑现有环境复用）。
pub fn render_profile_editor_window(
    ctx: &egui::Context,
    t: &Text,
    presets: &[DevicePreset],
    ed: &mut ProfileEditorState,
) -> EditorAction {
    let mut action = EditorAction::None;
    let title = if ed.is_create {
        t.modal_create_title.to_string()
    } else {
        format!("{} — {}", t.modal_edit_title, ed.profile.name)
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(true)
        .default_width(780.0)
        .default_height(600.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            // 顶部指纹引擎生成栏（新建模式默认显示，也可随时一键重算整套指纹）
            egui::Frame::new()
                .fill(BG_SURFACE_2)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t.label_provider).strong().size(12.0));
                        egui::ComboBox::from_id_salt("ed_provider")
                            .selected_text(&ed.provider)
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut ed.provider, "preset_pool".into(), "preset_pool");
                                ui.selectable_value(&mut ed.provider, "browserforge".into(), "browserforge");
                                ui.selectable_value(&mut ed.provider, "fpgen".into(), "fpgen");
                            });

                        if ed.provider == "preset_pool" {
                            let cur_label = presets
                                .iter()
                                .find(|p| p.preset_id == ed.preset_id)
                                .map(|p| p.label.as_str())
                                .unwrap_or(&ed.preset_id);
                            let prev_preset = ed.preset_id.clone();
                            egui::ComboBox::from_id_salt("ed_preset")
                                .selected_text(cur_label)
                                .width(270.0)
                                .show_ui(ui, |ui| {
                                    for pr in presets {
                                        ui.selectable_value(
                                            &mut ed.preset_id,
                                            pr.preset_id.clone(),
                                            &pr.label,
                                        );
                                    }
                                });
                            if ed.preset_id != prev_preset {
                                action = EditorAction::GenerateFromEngine {
                                    provider: "preset_pool".into(),
                                    preset_id: ed.preset_id.clone(),
                                    target_os: String::new(),
                                };
                            }
                        } else {
                            egui::ComboBox::from_id_salt("ed_target_os")
                                .selected_text(&ed.target_os_hint)
                                .width(100.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut ed.target_os_hint, "macos".into(), "macOS");
                                    ui.selectable_value(&mut ed.target_os_hint, "windows".into(), "Windows");
                                });
                        }

                        let gen_btn = egui::Button::new(
                            RichText::new(if ed.generating {
                                "..."
                            } else {
                                t.btn_generate_preview
                            })
                            .color(Color32::WHITE),
                        )
                        .fill(ACCENT_PURPLE);
                        if ui.add_enabled(!ed.generating, gen_btn).clicked() {
                            ed.generating = true;
                            action = EditorAction::GenerateFromEngine {
                                provider: ed.provider.clone(),
                                preset_id: ed.preset_id.clone(),
                                target_os: ed.target_os_hint.clone(),
                            };
                        }

                        if ui.button(t.btn_regen_seed).clicked() {
                            ed.regenerate_seed();
                        }
                    });
                });

            ui.add_space(6.0);

            // 6 标签导航栏
            ui.horizontal_wrapped(|ui| {
                let tabs = [
                    (EditorTab::GeneralProxy, t.tab_general_proxy),
                    (EditorTab::OsUa, t.tab_os_ua),
                    (EditorTab::HwScreen, t.tab_hw_screen),
                    (EditorTab::GraphicsAudioFonts, t.tab_graphics_audio_fonts),
                    (EditorTab::LocaleGeoWebrtc, t.tab_locale_geo_webrtc),
                    (EditorTab::RawJson, t.tab_raw_json),
                ];
                for (tab_id, label) in tabs {
                    let active = ed.tab == tab_id;
                    if ui.selectable_label(active, RichText::new(label).strong()).clicked() && !active {
                        if ed.tab == EditorTab::RawJson {
                            if let Ok(parsed) = serde_json::from_str(&ed.raw_json) {
                                ed.profile = parsed;
                                ed.sync_profile_to_buffers();
                            }
                        } else {
                            ed.sync_buffers_to_profile();
                            if tab_id == EditorTab::RawJson {
                                ed.raw_json =
                                    serde_json::to_string_pretty(&ed.profile).unwrap_or_default();
                            }
                        }
                        ed.tab = tab_id;
                    }
                }
            });
            ui.separator();

            // 内容滚动区
            egui::ScrollArea::vertical()
                .id_salt("editor_body_scroll")
                .max_height(410.0)
                .show(ui, |ui| match ed.tab {
                    EditorTab::GeneralProxy => render_tab_general_proxy(ui, t, ed),
                    EditorTab::OsUa => render_tab_os_ua(ui, t, ed),
                    EditorTab::HwScreen => render_tab_hw_screen(ui, t, ed),
                    EditorTab::GraphicsAudioFonts => render_tab_graphics_audio_fonts(ui, t, ed),
                    EditorTab::LocaleGeoWebrtc => render_tab_locale_geo_webrtc(ui, t, ed),
                    EditorTab::RawJson => {
                        ui.add(
                            egui::TextEdit::multiline(&mut ed.raw_json)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(22),
                        );
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}: {} · {}: {:.0}%",
                        t.label_source,
                        ed.profile.fingerprint_source.mode,
                        t.badge_commonness,
                        ed.profile.fingerprint_source.commonness_score * 100.0
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let submit_txt = if ed.is_create { t.btn_create } else { t.btn_save };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(submit_txt).strong().color(Color32::WHITE))
                                .fill(ACCENT_BLUE),
                        )
                        .clicked()
                    {
                        action = EditorAction::Submit;
                    }
                    if ui.button(t.btn_cancel).clicked() {
                        action = EditorAction::Cancel;
                    }
                });
            });
        });

    action
}

fn render_tab_general_proxy(ui: &mut egui::Ui, t: &Text, ed: &mut ProfileEditorState) {
    egui::Grid::new("grid_general")
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            ui.label(t.label_name);
            ui.add(egui::TextEdit::singleline(&mut ed.profile.name).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_group);
            ui.add(egui::TextEdit::singleline(&mut ed.profile.group).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_tags);
            ui.add(egui::TextEdit::singleline(&mut ed.tags_text).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_notes);
            ui.add(egui::TextEdit::singleline(&mut ed.profile.notes).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_seed);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut ed.profile.fingerprint_seed)
                        .code_editor()
                        .desired_width(340.0),
                );
                if ui.small_button(t.btn_regen_seed).clicked() {
                    ed.regenerate_seed();
                }
            });
            ui.end_row();

            ui.label(t.label_farbling_scope);
            egui::ComboBox::from_id_salt("ed_farb_scope")
                .selected_text(&ed.profile.farbling_scope)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut ed.profile.farbling_scope, "seed_plus_etld1".into(), "seed_plus_etld1");
                    ui.selectable_value(&mut ed.profile.farbling_scope, "seed_only".into(), "seed_only");
                });
            ui.end_row();

            ui.label(t.label_proxy_protocol);
            egui::ComboBox::from_id_salt("ed_px_proto")
                .selected_text(&ed.profile.network_and_proxy.proxy.protocol)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut ed.profile.network_and_proxy.proxy.protocol, "direct".into(), "direct");
                    ui.selectable_value(&mut ed.profile.network_and_proxy.proxy.protocol, "socks5".into(), "socks5");
                    ui.selectable_value(&mut ed.profile.network_and_proxy.proxy.protocol, "http".into(), "http");
                    ui.selectable_value(&mut ed.profile.network_and_proxy.proxy.protocol, "https".into(), "https");
                });
            ui.end_row();

            if ed.profile.network_and_proxy.proxy.protocol != "direct" {
                ui.label(t.label_proxy_host);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut ed.profile.network_and_proxy.proxy.host)
                            .desired_width(300.0),
                    );
                    ui.label(t.label_proxy_port);
                    ui.add(egui::TextEdit::singleline(&mut ed.proxy_port_text).desired_width(80.0));
                });
                ui.end_row();

                ui.label(t.label_proxy_user);
                ui.add(
                    egui::TextEdit::singleline(&mut ed.profile.network_and_proxy.proxy.username)
                        .desired_width(440.0),
                );
                ui.end_row();

                ui.label(t.label_proxy_pass);
                ui.add(
                    egui::TextEdit::singleline(&mut ed.profile.network_and_proxy.proxy.password)
                        .password(true)
                        .desired_width(440.0),
                );
                ui.end_row();
            }
        });

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut ed.profile.network_and_proxy.proxy.remote_dns, t.label_remote_dns);
        ui.checkbox(
            &mut ed.profile.network_and_proxy.proxy.local_bridge_enabled,
            t.label_local_bridge,
        );
    });
    ui.checkbox(
        &mut ed.profile.extension_preset.builtin_translate.enabled,
        t.label_enable_translate,
    );
    ui.checkbox(&mut ed.profile.automation.enabled, t.label_enable_automation);
    if ed.profile.automation.enabled {
        ui.horizontal(|ui| {
            ui.label(t.label_automation_engine);
            egui::ComboBox::from_id_salt("ed_auto_eng")
                .selected_text(&ed.profile.automation.engine)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut ed.profile.automation.engine, "patchright".into(), "patchright");
                    ui.selectable_value(&mut ed.profile.automation.engine, "nodriver".into(), "nodriver");
                    ui.selectable_value(&mut ed.profile.automation.engine, "zendriver".into(), "zendriver");
                });
        });
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(BG_SURFACE_2)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Remote Automation & L1/L2 API Reference (127.0.0.1 only)")
                        .strong()
                        .size(11.5)
                        .color(crate::gui::theme::ACCENT_CYAN),
                );
                ui.label(
                    RichText::new(format!(
                        "L1 Trigger API: POST http://127.0.0.1:17980/api/v1/profiles/{}/automation/run",
                        ed.profile.profile_id
                    ))
                    .size(11.0)
                    .color(crate::gui::theme::TEXT_SECONDARY),
                );
                ui.label(
                    RichText::new("Install Python engines: pip install patchright nodriver zendriver")
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.hyperlink_to(
                        "Patchright Docs",
                        "https://github.com/Kaliiiiiiiiii-Vinyzu/patchright-python",
                    );
                    ui.label("·");
                    ui.hyperlink_to(
                        "nodriver Docs",
                        "https://github.com/ultrafunkamsterdam/nodriver",
                    );
                    ui.label("·");
                    ui.hyperlink_to(
                        "Zendriver Docs",
                        "https://github.com/cdpdriver/zendriver",
                    );
                    ui.label("·");
                    ui.hyperlink_to(
                        "Chrome DevTools Protocol (CDP)",
                        "https://chromedevtools.github.io/devtools-protocol/",
                    );
                });
            });
    }
}

fn render_tab_os_ua(ui: &mut egui::Ui, t: &Text, ed: &mut ProfileEditorState) {
    let os = &mut ed.profile.os_and_ua;
    egui::Grid::new("grid_os_ua")
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            ui.label(t.label_target_os);
            egui::ComboBox::from_id_salt("ed_os_type")
                .selected_text(&os.target_os)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut os.target_os, "macos".into(), "macos");
                    ui.selectable_value(&mut os.target_os, "windows".into(), "windows");
                    ui.selectable_value(&mut os.target_os, "linux".into(), "linux");
                });
            ui.end_row();

            ui.label(t.label_os_version);
            ui.add(egui::TextEdit::singleline(&mut os.os_version).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_arch);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_arch")
                    .selected_text(&os.arch)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut os.arch, "arm".into(), "arm");
                        ui.selectable_value(&mut os.arch, "x86".into(), "x86");
                    });
                ui.label(t.label_bitness);
                egui::ComboBox::from_id_salt("ed_bit")
                    .selected_text(&os.bitness)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut os.bitness, "64".into(), "64");
                        ui.selectable_value(&mut os.bitness, "32".into(), "32");
                    });
            });
            ui.end_row();

            ui.label(t.label_browser_version);
            ui.add(egui::TextEdit::singleline(&mut os.browser_version).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_navigator_platform);
            egui::ComboBox::from_id_salt("ed_nav_plat")
                .selected_text(&os.navigator_platform)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut os.navigator_platform, "MacIntel".into(), "MacIntel");
                    ui.selectable_value(&mut os.navigator_platform, "Win32".into(), "Win32");
                    ui.selectable_value(&mut os.navigator_platform, "Linux x86_64".into(), "Linux x86_64");
                    ui.selectable_value(&mut os.navigator_platform, "Linux aarch64".into(), "Linux aarch64");
                });
            ui.end_row();

            ui.label(t.label_ch_platform);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_ch_plat")
                    .selected_text(&os.client_hints.platform)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut os.client_hints.platform, "macOS".into(), "macOS");
                        ui.selectable_value(&mut os.client_hints.platform, "Windows".into(), "Windows");
                        ui.selectable_value(&mut os.client_hints.platform, "Linux".into(), "Linux");
                    });
                ui.label(t.label_ch_platform_ver);
                ui.add(egui::TextEdit::singleline(&mut os.client_hints.platform_version).desired_width(140.0));
            });
            ui.end_row();

            ui.label(t.label_user_agent);
            ui.add(
                egui::TextEdit::multiline(&mut os.user_agent)
                    .desired_width(440.0)
                    .desired_rows(3),
            );
            ui.end_row();
        });
}

fn render_tab_hw_screen(ui: &mut egui::Ui, t: &Text, ed: &mut ProfileEditorState) {
    egui::Grid::new("grid_hw_screen")
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            ui.label(t.label_cpu_cores);
            ui.add(egui::TextEdit::singleline(&mut ed.cores_text).desired_width(120.0));
            ui.end_row();

            ui.label(t.label_device_memory);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.memory_text).desired_width(120.0));
                ui.label(RichText::new("(0.25 / 0.5 / 1 / 2 / 4 / 8)").size(11.5).color(TEXT_MUTED));
            });
            ui.end_row();

            ui.label(t.label_touch_points);
            ui.add(egui::TextEdit::singleline(&mut ed.touch_points_text).desired_width(120.0));
            ui.end_row();

            ui.label(t.label_resolution);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.screen_w_text).desired_width(90.0));
                ui.label("×");
                ui.add(egui::TextEdit::singleline(&mut ed.screen_h_text).desired_width(90.0));
                // 常见桌面分辨率快捷按钮
                for (w, h, aw, ah, ww, wh) in [
                    ("1440", "900", "1440", "847", "1280", "800"),
                    ("1920", "1080", "1920", "1032", "1366", "860"),
                    ("2560", "1440", "2560", "1392", "1600", "960"),
                ] {
                    if ui.small_button(format!("{}×{}", w, h)).clicked() {
                        ed.screen_w_text = w.into();
                        ed.screen_h_text = h.into();
                        ed.avail_w_text = aw.into();
                        ed.avail_h_text = ah.into();
                        ed.win_w_text = ww.into();
                        ed.win_h_text = wh.into();
                    }
                }
            });
            ui.end_row();

            ui.label(t.label_avail_screen);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.avail_w_text).desired_width(90.0));
                ui.label("×");
                ui.add(egui::TextEdit::singleline(&mut ed.avail_h_text).desired_width(90.0));
            });
            ui.end_row();

            ui.label(t.label_avail_offset);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.avail_left_text).desired_width(90.0));
                ui.label("/");
                ui.add(egui::TextEdit::singleline(&mut ed.avail_top_text).desired_width(90.0));
            });
            ui.end_row();

            ui.label(t.label_initial_window);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.win_w_text).desired_width(90.0));
                ui.label("×");
                ui.add(egui::TextEdit::singleline(&mut ed.win_h_text).desired_width(90.0));
            });
            ui.end_row();

            ui.label(t.label_color_depth);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.color_depth_text).desired_width(90.0));
                ui.label(t.label_dpr);
                ui.add(egui::TextEdit::singleline(&mut ed.dpr_text).desired_width(90.0));
            });
            ui.end_row();
        });
}

fn render_tab_graphics_audio_fonts(ui: &mut egui::Ui, t: &Text, ed: &mut ProfileEditorState) {
    egui::Grid::new("grid_gfx_audio_fonts")
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            // Canvas
            ui.label(t.label_canvas);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_canvas_mode")
                    .selected_text(&ed.profile.graphics.canvas.mode)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ed.profile.graphics.canvas.mode, "farbling".into(), "farbling");
                        ui.selectable_value(&mut ed.profile.graphics.canvas.mode, "off".into(), "off");
                    });
                ui.label(t.label_canvas_lsb);
                ui.add(egui::TextEdit::singleline(&mut ed.canvas_lsb_text).desired_width(50.0));
            });
            ui.end_row();

            ui.label("");
            ui.horizontal(|ui| {
                ui.checkbox(&mut ed.profile.graphics.canvas.sync_workers, t.label_sync_workers);
                ui.checkbox(&mut ed.profile.graphics.canvas.sync_iframes, t.label_sync_iframes);
            });
            ui.end_row();

            // WebGL
            ui.label(t.label_webgl_vendor);
            ui.add(
                egui::TextEdit::singleline(&mut ed.profile.graphics.webgl.unmasked_vendor)
                    .desired_width(440.0),
            );
            ui.end_row();

            ui.label(t.label_webgl_renderer);
            ui.add(
                egui::TextEdit::multiline(&mut ed.profile.graphics.webgl.unmasked_renderer)
                    .desired_width(440.0)
                    .desired_rows(2),
            );
            ui.end_row();

            ui.label(t.label_webgl_max_tex);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.webgl_max_tex_text).desired_width(90.0));
                ui.checkbox(
                    &mut ed.profile.graphics.webgl.read_pixels_farbling,
                    t.label_webgl_readpixels,
                );
            });
            ui.end_row();

            // WebGPU
            ui.label(t.label_webgpu);
            ui.checkbox(&mut ed.profile.graphics.webgpu.enabled, "");
            ui.end_row();

            if ed.profile.graphics.webgpu.enabled {
                ui.label(t.label_webgpu_vendor);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut ed.profile.graphics.webgpu.vendor)
                            .desired_width(110.0),
                    );
                    ui.label(t.label_webgpu_arch);
                    ui.add(
                        egui::TextEdit::singleline(&mut ed.profile.graphics.webgpu.architecture)
                            .desired_width(110.0),
                    );
                    ui.label(t.label_webgpu_profile);
                    egui::ComboBox::from_id_salt("ed_wgpu_prof")
                        .selected_text(&ed.profile.graphics.webgpu.limits_profile)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut ed.profile.graphics.webgpu.limits_profile, "apple_metal".into(), "apple_metal");
                            ui.selectable_value(&mut ed.profile.graphics.webgpu.limits_profile, "d3d12_desktop".into(), "d3d12_desktop");
                            ui.selectable_value(&mut ed.profile.graphics.webgpu.limits_profile, "vulkan_linux".into(), "vulkan_linux");
                            ui.selectable_value(&mut ed.profile.graphics.webgpu.limits_profile, "default_desktop".into(), "default_desktop");
                        });
                });
                ui.end_row();
            }

            // Audio
            ui.label(t.label_audio);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_audio_mode")
                    .selected_text(&ed.profile.audio.mode)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ed.profile.audio.mode, "farbling".into(), "farbling");
                        ui.selectable_value(&mut ed.profile.audio.mode, "off".into(), "off");
                    });
                ui.label(t.label_sample_rate);
                ui.add(egui::TextEdit::singleline(&mut ed.audio_rate_text).desired_width(70.0));
                ui.label(t.label_channel_count);
                ui.add(egui::TextEdit::singleline(&mut ed.audio_ch_text).desired_width(40.0));
                ui.label(t.label_audio_epsilon);
                ui.add(egui::TextEdit::singleline(&mut ed.audio_eps_text).desired_width(80.0));
            });
            ui.end_row();

            // Fonts
            ui.label(t.label_font_pack);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_font_pack")
                    .selected_text(&ed.profile.fonts.target_os_font_pack)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ed.profile.fonts.target_os_font_pack, "macos_sonoma".into(), "macos_sonoma");
                        ui.selectable_value(&mut ed.profile.fonts.target_os_font_pack, "macos_sequoia".into(), "macos_sequoia");
                        ui.selectable_value(&mut ed.profile.fonts.target_os_font_pack, "windows_11".into(), "windows_11");
                        ui.selectable_value(&mut ed.profile.fonts.target_os_font_pack, "windows_10".into(), "windows_10");
                        ui.selectable_value(&mut ed.profile.fonts.target_os_font_pack, "linux_ubuntu".into(), "linux_ubuntu");
                    });
                ui.label(t.label_text_jitter);
                ui.add(egui::TextEdit::singleline(&mut ed.text_jitter_text).desired_width(70.0));
            });
            ui.end_row();

            ui.label(t.label_cjk_fallback);
            ui.add(egui::TextEdit::singleline(&mut ed.cjk_fonts_text).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_allowed_fonts);
            ui.add(
                egui::TextEdit::multiline(&mut ed.allowed_fonts_text)
                    .desired_width(440.0)
                    .desired_rows(3),
            );
            ui.end_row();
        });
}

fn render_tab_locale_geo_webrtc(ui: &mut egui::Ui, t: &Text, ed: &mut ProfileEditorState) {
    let lt = &mut ed.profile.network_and_proxy.locale_and_timezone;
    egui::Grid::new("grid_locale_geo_rtc")
        .num_columns(2)
        .spacing([14.0, 8.0])
        .show(ui, |ui| {
            // 常用语言/时区一键组合
            ui.label(t.label_intl_locale);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut lt.intl_locale).desired_width(130.0));
                for (loc, al, langs, tz) in [
                    ("en-US", "en-US,en;q=0.9", "en-US, en", "America/Los_Angeles"),
                    ("en-GB", "en-GB,en;q=0.9", "en-GB, en", "Europe/London"),
                    ("ja-JP", "ja-JP,ja;q=0.9,en-US;q=0.8", "ja-JP, ja, en-US", "Asia/Tokyo"),
                    ("zh-CN", "zh-CN,zh;q=0.9,en;q=0.8", "zh-CN, zh, en", "Asia/Shanghai"),
                    ("zh-HK", "zh-HK,zh;q=0.9,en-US;q=0.8", "zh-HK, zh, en-US", "Asia/Hong_Kong"),
                ] {
                    if ui.small_button(loc).clicked() {
                        lt.intl_locale = loc.into();
                        lt.accept_language = al.into();
                        ed.nav_languages_text = langs.into();
                        lt.timezone = tz.into();
                    }
                }
            });
            ui.end_row();

            ui.label(t.label_accept_language);
            ui.add(egui::TextEdit::singleline(&mut lt.accept_language).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_nav_languages);
            ui.add(egui::TextEdit::singleline(&mut ed.nav_languages_text).desired_width(440.0));
            ui.end_row();

            ui.label(t.label_timezone);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut lt.timezone).desired_width(240.0));
                ui.label(t.label_tz_enforcement);
                egui::ComboBox::from_id_salt("ed_tz_enf")
                    .selected_text(&lt.timezone_enforcement)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut lt.timezone_enforcement, "env_and_icu_flag".into(), "env_and_icu_flag");
                        ui.selectable_value(&mut lt.timezone_enforcement, "icu_flag_only".into(), "icu_flag_only");
                    });
            });
            ui.end_row();

            ui.label("");
            ui.checkbox(&mut lt.auto_align_with_exit_ip, t.label_auto_align_ip);
            ui.end_row();

            // Geolocation
            let geo = &mut ed.profile.network_and_proxy.geolocation;
            ui.label(t.label_geo_mode);
            egui::ComboBox::from_id_salt("ed_geo_mode")
                .selected_text(&geo.mode)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut geo.mode, "auto_from_ip".into(), "auto_from_ip");
                    ui.selectable_value(&mut geo.mode, "custom".into(), "custom");
                    ui.selectable_value(&mut geo.mode, "block".into(), "block");
                });
            ui.end_row();

            ui.label(t.label_geo_lat_lon);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.geo_lat_text).desired_width(110.0));
                ui.label("/");
                ui.add(egui::TextEdit::singleline(&mut ed.geo_lon_text).desired_width(110.0));
                ui.label(t.label_geo_accuracy);
                ui.add(egui::TextEdit::singleline(&mut ed.geo_acc_text).desired_width(70.0));
            });
            ui.end_row();

            // WebRTC
            let rtc = &mut ed.profile.network_and_proxy.webrtc;
            ui.label(t.label_webrtc_policy);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("ed_rtc_pol")
                    .selected_text(&rtc.policy)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut rtc.policy, "disable_non_proxied_udp".into(), "disable_non_proxied_udp");
                        ui.selectable_value(&mut rtc.policy, "proxy_only".into(), "proxy_only");
                        ui.selectable_value(&mut rtc.policy, "default_public_interface_only".into(), "default_public_interface_only");
                    });
                ui.checkbox(&mut rtc.replace_ice_candidate_ip, t.label_webrtc_replace_ice);
            });
            ui.end_row();

            ui.label(t.label_webrtc_pub_ip);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut rtc.spoofed_public_ip).desired_width(180.0));
                ui.label(t.label_webrtc_local_ip);
                ui.add(egui::TextEdit::singleline(&mut rtc.spoofed_local_ip).desired_width(140.0));
            });
            ui.end_row();
        });
}

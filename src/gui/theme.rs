use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

/// shadcn/ui Zinc + Linear Obsidian 精简克制桌面视觉规范
pub const BG_MAIN: Color32 = Color32::from_rgb(9, 11, 16);
pub const BG_SURFACE: Color32 = Color32::from_rgb(15, 18, 26);
pub const BG_SURFACE_2: Color32 = Color32::from_rgb(22, 26, 38);
pub const BG_TILE: Color32 = Color32::from_rgb(19, 23, 34);
pub const BG_HOVER: Color32 = Color32::from_rgb(30, 36, 52);
pub const BORDER: Color32 = Color32::from_rgb(39, 46, 66);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(29, 35, 50);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 244, 252);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(184, 194, 214);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(122, 134, 158);

pub const ACCENT_INDIGO: Color32 = Color32::from_rgb(99, 102, 241);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const ACCENT_OK: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_WARN: Color32 = Color32::from_rgb(245, 158, 11);
pub const ACCENT_DANGER: Color32 = Color32::from_rgb(244, 63, 94);
pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(168, 85, 247);

// 保持兼容别名
pub const ACCENT_BLUE: Color32 = ACCENT_INDIGO;

/// 固定统一控件高度，杜绝高低不齐与气泡撑开
pub const CONTROL_H: f32 = 30.0;
pub const SMALL_BTN_H: f32 = 25.0;
pub const BADGE_H: f32 = 21.0;

/// 安装系统 CJK 字体（仅作为 Proportional/Monospace 末尾回退，不破坏拉丁字符字距）并应用精细暗黑视觉主题。
pub fn configure_visuals_and_fonts(ctx: &egui::Context, cjk_font_paths: &[PathBuf]) {
    let mut fonts = FontDefinitions::default();
    for path in cjk_font_paths {
        if let Ok(bytes) = fs::read(path) {
            let key = "system_cjk".to_string();
            fonts
                .font_data
                .insert(key.clone(), Arc::new(FontData::from_owned(bytes)));
            // 仅追加到末尾作为中文/日文缺字回退，确保英文与数字始终采用清晰紧致的西文字体度量
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push(key.clone());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push(key);
            break;
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_SURFACE;
    visuals.panel_fill = BG_MAIN;
    visuals.faint_bg_color = BG_SURFACE_2;
    visuals.extreme_bg_color = Color32::from_rgb(11, 14, 21);
    visuals.override_text_color = Some(TEXT_PRIMARY);

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = BG_SURFACE_2;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(76, 88, 122));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = ACCENT_INDIGO;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT_INDIGO);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(99, 102, 241, 46);
    visuals.selection.stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(99, 102, 241, 150));
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_shadow = egui::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 4.0);
    style.spacing.interact_size = egui::vec2(36.0, SMALL_BTN_H);
    style.spacing.window_margin = egui::Margin::same(16);
    style.visuals.text_cursor.stroke = Stroke::new(1.5, ACCENT_CYAN);
    ctx.set_style(style);
}

/// 固定高度的紧凑圆角标签（严禁随行高撑大）
pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22);
    let stroke = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 88),
    );
    let font_id = egui::FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_id, color);
    let w = galley.size().x + 14.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, BADGE_H), egui::Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(5), fill, stroke, egui::StrokeKind::Inside);
    let pos = egui::pos2(
        rect.left() + 7.0,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(pos, galley, color);
}

/// 带矢量圆点的紧凑状态标签（避免系统字体把 Unicode 圆点撑大）
pub fn status_badge(ui: &mut egui::Ui, text: &str, color: Color32, show_dot: bool) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22);
    let stroke = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 95),
    );
    let font_id = egui::FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_id, color);
    let dot_space = if show_dot { 11.0 } else { 0.0 };
    let w = galley.size().x + 14.0 + dot_space;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, BADGE_H), egui::Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(5), fill, stroke, egui::StrokeKind::Inside);
    let mut text_x = rect.left() + 7.0;
    if show_dot {
        ui.painter()
            .circle_filled(egui::pos2(rect.left() + 10.0, rect.center().y), 3.0, color);
        text_x += dot_space;
    }
    let pos = egui::pos2(text_x, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(pos, galley, color);
}

/// 统一 30px 高的标准操作按钮（工具栏与主操作）
pub fn std_button(ui: &mut egui::Ui, text: &str, fill: Option<Color32>, text_color: Color32) -> egui::Response {
    let mut btn = egui::Button::new(egui::RichText::new(text).size(12.5).color(text_color))
        .min_size(egui::vec2(0.0, CONTROL_H))
        .corner_radius(CornerRadius::same(6));
    if let Some(bg) = fill {
        btn = btn.fill(bg).stroke(Stroke::NONE);
    }
    ui.add(btn)
}

/// 统一 25px 高的卡片次级动作按钮
pub fn action_button(ui: &mut egui::Ui, text: &str, text_color: Color32) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).size(11.5).color(text_color))
        .fill(BG_SURFACE_2)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .min_size(egui::vec2(0.0, SMALL_BTN_H))
        .corner_radius(CornerRadius::same(5));
    ui.add(btn)
}

/// 侧边栏全宽导航按钮（含右侧计数值与可选矢量状态圆点）
pub fn sidebar_nav_item(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    active: bool,
    dot_color: Option<Color32>,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::click());
    let bg = if active {
        Color32::from_rgba_unmultiplied(99, 102, 241, 36)
    } else if resp.hovered() {
        BG_SURFACE_2
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if active {
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(99, 102, 241, 130))
    } else {
        Stroke::NONE
    };
    ui.painter().rect(rect, CornerRadius::same(6), bg, stroke, egui::StrokeKind::Inside);

    let mut x = rect.left() + 10.0;
    if let Some(col) = dot_color {
        ui.painter()
            .circle_filled(egui::pos2(x + 3.0, rect.center().y), 3.2, col);
        x += 13.0;
    }
    let lbl_col = if active { TEXT_PRIMARY } else { TEXT_SECONDARY };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), egui::FontId::proportional(12.5), lbl_col);
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y * 0.5),
        galley,
        lbl_col,
    );

    let cnt_galley = ui.painter().layout_no_wrap(
        count.to_string(),
        egui::FontId::proportional(11.0),
        if active { TEXT_PRIMARY } else { TEXT_MUTED },
    );
    ui.painter().galley(
        egui::pos2(
            rect.right() - 10.0 - cnt_galley.size().x,
            rect.center().y - cnt_galley.size().y * 0.5,
        ),
        cnt_galley,
        TEXT_MUTED,
    );

    resp
}

/// 全宽自适应 KPI 仪表卡片
pub fn kpi_card(ui: &mut egui::Ui, title: &str, value: String, accent: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 64.0), egui::Sense::hover());
    ui.painter().rect(
        rect,
        CornerRadius::same(9),
        BG_SURFACE,
        Stroke::new(1.0, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    // 左侧 3px 竖直强调条
    let bar = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 12.0, rect.top() + 14.0),
        egui::vec2(3.0, rect.height() - 28.0),
    );
    ui.painter().rect_filled(bar, CornerRadius::same(2), accent);

    let t_galley = ui.painter().layout_no_wrap(
        title.to_string(),
        egui::FontId::proportional(11.5),
        TEXT_MUTED,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 24.0, rect.top() + 12.0),
        t_galley,
        TEXT_MUTED,
    );

    let v_galley = ui.painter().layout_no_wrap(
        value,
        egui::FontId::proportional(21.0),
        TEXT_PRIMARY,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 24.0, rect.top() + 30.0),
        v_galley,
        TEXT_PRIMARY,
    );
}

/// 卡片内紧凑单行截断信息格子（绝不撑爆或跨列重叠，悬停可看全文）
pub fn spec_tile(
    ui: &mut egui::Ui,
    heading: &str,
    line1: &str,
    line2: &str,
    accent_line1: Option<Color32>,
    tooltip: Option<&str>,
) {
    let w = ui.available_width();
    let resp = egui::Frame::new()
        .fill(BG_TILE)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width((w - 20.0).max(80.0));
            ui.label(egui::RichText::new(heading).size(10.5).color(TEXT_MUTED));
            ui.add(
                egui::Label::new(
                    egui::RichText::new(line1)
                        .size(12.0)
                        .strong()
                        .color(accent_line1.unwrap_or(TEXT_PRIMARY)),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(line2)
                        .size(11.0)
                        .color(TEXT_SECONDARY),
                )
                .truncate(),
            );
        })
        .response;
    if let Some(tip) = tooltip {
        resp.on_hover_text(tip);
    }
}

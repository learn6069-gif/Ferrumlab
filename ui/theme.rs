use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, Visuals};

pub const CYAN_ACCENT: Color32 = Color32::from_rgb(56, 189, 248);
pub const AMBER_FURNACE: Color32 = Color32::from_rgb(245, 158, 11);
pub const EMERALD_OK: Color32 = Color32::from_rgb(52, 211, 153);
pub const CORAL_ALERT: Color32 = Color32::from_rgb(248, 113, 113);
pub const VIOLET_PHASE: Color32 = Color32::from_rgb(167, 139, 250);

// OpenCode Desktop inspired neutral surfaces
pub const OC_BG_DARK: Color32 = Color32::from_rgb(11, 14, 20);
pub const OC_RAIL_DARK: Color32 = Color32::from_rgb(15, 19, 27);
pub const OC_SURFACE_DARK: Color32 = Color32::from_rgb(20, 26, 36);
pub const OC_ELEVATED_DARK: Color32 = Color32::from_rgb(26, 33, 46);
pub const OC_BORDER_DARK: Color32 = Color32::from_rgb(38, 48, 66);

pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let mut visuals = if dark_mode {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    if dark_mode {
        visuals.panel_fill = OC_BG_DARK;
        visuals.window_fill = OC_SURFACE_DARK;
        visuals.extreme_bg_color = Color32::from_rgb(8, 10, 15);
        visuals.faint_bg_color = OC_RAIL_DARK;
        visuals.widgets.noninteractive.bg_fill = OC_SURFACE_DARK;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, OC_BORDER_DARK);
        visuals.widgets.inactive.bg_fill = OC_ELEVATED_DARK;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, OC_BORDER_DARK);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(36, 46, 64);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(65, 84, 115));
        visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
        visuals.widgets.active.bg_fill = Color32::from_rgb(30, 64, 96);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, CYAN_ACCENT);
        visuals.widgets.active.corner_radius = CornerRadius::same(7);
        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(56, 189, 248, 48);
        visuals.selection.stroke = Stroke::new(1.0, CYAN_ACCENT);
        visuals.window_corner_radius = CornerRadius::same(10);
        visuals.window_stroke = Stroke::new(1.0, OC_BORDER_DARK);
    } else {
        visuals.panel_fill = Color32::from_rgb(246, 248, 251);
        visuals.window_fill = Color32::WHITE;
        visuals.widgets.inactive.corner_radius = CornerRadius::same(7);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(7);
        visuals.widgets.active.corner_radius = CornerRadius::same(7);
    }
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

pub fn card_frame(ui: &Ui) -> egui::Frame {
    let dark = ui.visuals().dark_mode;
    egui::Frame::new()
        .fill(if dark { OC_SURFACE_DARK } else { Color32::WHITE })
        .stroke(Stroke::new(
            1.0,
            if dark {
                OC_BORDER_DARK
            } else {
                Color32::from_rgb(218, 224, 234)
            },
        ))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
}

pub fn composer_frame(ui: &Ui) -> egui::Frame {
    let dark = ui.visuals().dark_mode;
    egui::Frame::new()
        .fill(if dark { OC_ELEVATED_DARK } else { Color32::from_rgb(249, 250, 252) })
        .stroke(Stroke::new(
            1.2,
            if dark {
                Color32::from_rgb(52, 66, 90)
            } else {
                Color32::from_rgb(198, 208, 222)
            },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(10))
}

pub fn pill_badge(ui: &mut Ui, text: &str, color: Color32) {
    let frame = egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26))
        .stroke(Stroke::new(
            0.8,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 95),
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 2));
    frame.show(ui, |ui| {
        ui.label(RichText::new(text).small().strong().color(color));
    });
}

pub fn section_heading(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).strong().size(14.5).color(CYAN_ACCENT));
}

pub fn metric_badge(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).small().weak());
        ui.label(RichText::new(value).strong().size(15.0).color(color));
    });
}

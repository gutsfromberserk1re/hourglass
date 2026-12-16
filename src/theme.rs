use eframe::egui::{self, Color32};

pub const WINDOW: Color32 = Color32::from_rgb(22, 22, 26);
pub const PANEL: Color32 = Color32::from_rgb(32, 32, 37);
pub const RAISED: Color32 = Color32::from_rgb(49, 51, 62);
pub const TEXT: Color32 = Color32::from_rgb(232, 233, 238);
pub const MUTED: Color32 = Color32::from_rgb(150, 152, 164);
pub const ACCENT: Color32 = Color32::from_rgb(120, 140, 235);

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = WINDOW;
    v.override_text_color = Some(TEXT);
    ctx.set_visuals(v);
}

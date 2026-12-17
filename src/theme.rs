use eframe::egui::{self, Color32, FontData, FontFamily};

// Colors sampled from the design mockup.
pub const WINDOW: Color32 = Color32::from_rgb(16, 16, 21); // window body, behind the cards
pub const TITLE: Color32 = Color32::from_rgb(24, 24, 30); // title bar
pub const PANEL: Color32 = Color32::from_rgb(27, 28, 32); // tool strip + side panel cards
pub const RAISED: Color32 = Color32::from_rgb(46, 49, 64); // selected tool / layer row
pub const BUTTON: Color32 = Color32::from_rgb(48, 51, 58); // neutral button (eyedropper)
pub const LOGO_TILE: Color32 = Color32::from_rgb(69, 78, 111);
pub const TEXT: Color32 = Color32::from_rgb(246, 247, 251);
pub const SOFT: Color32 = Color32::from_rgb(200, 202, 212); // inactive tab
pub const MUTED: Color32 = Color32::from_rgb(160, 162, 174); // disabled (redo)
pub const ACCENT: Color32 = Color32::from_rgb(120, 140, 235);

/// Rounded window corners. Needs a transparent window, which every desktop
/// compositor supports; if your corners ever show up black, set this to false.
pub const ROUNDED_WINDOW: bool = true;
pub const WINDOW_RADIUS: f32 = 18.0;

pub fn border() -> Color32 {
    Color32::from_white_alpha(16)
}

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    // Inter first (the mockup's typeface); icons and emoji fall through to the later fonts.
    fonts.font_data.insert(
        "inter".into(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
    );
    // assets/fonts/Inter-Regular.ttf is a Latin/Greek/Cyrillic subset of Inter 4.0 with no
    // private-use glyphs, so it can't shadow the Phosphor icons. Other scripts fall back to egui's fonts.
    fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "inter".into());
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = WINDOW;
    v.override_text_color = Some(TEXT);
    v.window_fill = PANEL;
    v.window_stroke = egui::Stroke::new(1.0_f32, border());
    v.window_rounding = 12.0.into();
    v.menu_rounding = 12.0.into();
    v.widgets.hovered.weak_bg_fill = RAISED;
    v.widgets.active.weak_bg_fill = RAISED;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.5);
    ctx.set_visuals(v);
}

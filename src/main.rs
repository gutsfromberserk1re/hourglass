mod panels;
mod theme;
mod tools;

use eframe::egui;
use tools::Mode;

pub struct App {
    pub mode: Mode,
    pub tool: [usize; 2], // each mode remembers its own tool
    pub layers: Vec<(String, bool)>,
    pub layer: usize,
    pub inspector: bool,
    pub color_open: bool,
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
    pub wheel: Option<egui::TextureHandle>, // pre-rendered hue/saturation disc
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        if theme::ROUNDED_WINDOW {
            [0.0, 0.0, 0.0, 0.0] // transparent, so the window's rounded corners show
        } else {
            egui::Color32::from(theme::WINDOW).to_normalized_gamma_f32()
        }
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        panels::ui(ctx, self);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 800.0])
            .with_min_inner_size([960.0, 680.0])
            .with_decorations(false)
            .with_transparent(theme::ROUNDED_WINDOW),
        ..Default::default()
    };
    eframe::run_native(
        "Hourglass",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(App {
                mode: Mode::Pixel,
                tool: [0, 0],
                layers: vec![("Layer 1".into(), true), ("Background".into(), true)],
                layer: 0,
                inspector: false,
                color_open: true,
                hue: 0.63,
                sat: 0.65,
                val: 0.92,
                wheel: None,
            }))
        }),
    )
}

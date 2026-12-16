use crate::{theme::*, tools, tools::Mode, App};
use eframe::egui::{self, ecolor::Hsva, pos2, vec2, Align2, Color32, FontId, Mesh, Rect, Sense, Shape, Stroke, ViewportCommand};
use egui_phosphor::regular as i;
use std::f32::consts::TAU;

fn icon_at(ui: &mut egui::Ui, rect: Rect, id: impl std::hash::Hash, icon: &str, on: bool) -> egui::Response {
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    if on || r.hovered() {
        ui.painter().rect_filled(rect, 8.0, if on { RAISED } else { RAISED.gamma_multiply(0.55) });
    }
    let c = if on || r.hovered() { TEXT } else { MUTED };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(20.0), c);
    r
}

fn button(ui: &mut egui::Ui, icon: &str, on: bool) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(vec2(34.0, 32.0), Sense::hover());
    icon_at(ui, rect, ("btn", icon), icon, on)
}

fn card(pad: f32) -> egui::Frame {
    let edge = Stroke::new(1.0, Color32::from_white_alpha(12));
    egui::Frame::none().fill(PANEL).rounding(14.0).stroke(edge).inner_margin(pad).outer_margin(egui::Margin::symmetric(4.0, 4.0))
}

fn tab(ui: &mut egui::Ui, label: String, on: bool) -> bool {
    let text = egui::RichText::new(label).size(15.0).color(if on { TEXT } else { MUTED });
    let r = ui.add(egui::Label::new(text).selectable(false).sense(Sense::click()));
    if on {
        ui.painter().hline(r.rect.x_range(), r.rect.bottom() + 8.0, Stroke::new(2.0, TEXT));
    }
    r.clicked()
}

pub fn title_bar(ctx: &egui::Context) {
    let frame = egui::Frame::none().fill(PANEL).inner_margin(10.0);
    egui::TopBottomPanel::top("title").frame(frame).show(ctx, |ui| {
        let bar = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 32.0));
        let drag = ui.interact(bar, ui.id().with("drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.painter().text(bar.center(), Align2::CENTER_CENTER, "Hourglass", FontId::proportional(16.0), TEXT);
        ui.horizontal(|ui| {
            ui.set_height(32.0);
            button(ui, i::MOUNTAINS, true);
            ui.menu_button(format!("Untitled  {}", i::CARET_DOWN), |ui| {
                let _ = ui.button("New");
                let _ = ui.button("Open…");
                let _ = ui.button("Save");
            });
            ui.add_space(30.0);
            button(ui, i::ARROW_U_UP_LEFT, false).on_hover_text("Undo");
            button(ui, i::ARROW_U_UP_RIGHT, false).on_hover_text("Redo");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let maxed = ctx.input(|s| s.viewport().maximized.unwrap_or(false));
                let dots = [
                    (i::X, Color32::from_rgb(239, 62, 66), ViewportCommand::Close),
                    (i::SQUARE, Color32::from_rgb(40, 190, 80), ViewportCommand::Maximized(!maxed)),
                    (i::MINUS, Color32::from_rgb(40, 120, 245), ViewportCommand::Minimized(true)),
                ];
                for (icon, fill, cmd) in dots {
                    let (rect, r) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
                    ui.painter().circle_filled(rect.center(), 13.0, fill);
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(14.0), Color32::WHITE);
                    if r.clicked() {
                        ctx.send_viewport_cmd(cmd);
                    }
                }
            });
        });
    });
}

pub fn tool_strip(ctx: &egui::Context, app: &mut App) {
    let frame = card(8.0);
    egui::SidePanel::left("tools").exact_width(60.0).resizable(false).frame(frame).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let m = app.mode as usize;
        let list = if app.mode == Mode::Pixel { tools::PIXEL } else { tools::VECTOR };

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            // Pixel / Vector switch, pinned to the bottom
            let (rect, _) = ui.allocate_exact_size(vec2(34.0, 68.0), Sense::hover());
            ui.painter().rect_filled(rect, 17.0, WINDOW);
            let t = ctx.animate_bool_with_time(egui::Id::new("mode"), app.mode == Mode::Vector, 0.16);
            let knob = pos2(rect.center().x, rect.top() + 17.0 + 34.0 * t);
            ui.painter().circle_filled(knob, 14.0, ACCENT);
            for (n, (mode, icon, tip)) in [(Mode::Pixel, i::PAINT_BRUSH, "Pixel tools"), (Mode::Vector, i::BEZIER_CURVE, "Vector tools")].into_iter().enumerate() {
                let half = Rect::from_min_size(rect.min + vec2(0.0, 34.0 * n as f32), vec2(34.0, 34.0));
                let r = ui.interact(half, ui.id().with(("mode", n)), Sense::click()).on_hover_text(tip);
                let c = if app.mode == mode { Color32::WHITE } else { MUTED };
                ui.painter().text(half.center(), Align2::CENTER_CENTER, icon, FontId::proportional(17.0), c);
                if r.clicked() {
                    app.mode = mode;
                }
            }
            ui.separator();

            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (n, (icon, name)) in list.iter().enumerate() {
                        let (rect, _) = ui.allocate_exact_size(vec2(34.0, 32.0), Sense::hover());
                        if icon_at(ui, rect, ("tool", m, n), icon, app.tool[m] == n).on_hover_text(*name).clicked() {
                            app.tool[m] = n;
                        }
                    }
                });
            });
        });
    });
}

pub fn side_panel(ctx: &egui::Context, app: &mut App) {
    let frame = card(14.0);
    egui::SidePanel::right("side").exact_width(300.0).resizable(false).frame(frame).show(ctx, |ui| {
        ui.horizontal(|ui| {
            if tab(ui, format!("{}  Layers", i::STACK), !app.inspector) {
                app.inspector = false;
            }
            ui.add_space(20.0);
            if tab(ui, format!("{}  Inspector", i::SLIDERS_HORIZONTAL), app.inspector) {
                app.inspector = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if button(ui, i::PLUS, false).clicked() {
                    app.layers.insert(0, (format!("Layer {}", app.layers.len()), true));
                    app.layer = 0;
                }
            });
        });
        ui.add_space(10.0);

        if app.inspector {
            ui.colored_label(MUTED, "Select an object to edit its properties.");
        } else {
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for n in 0..app.layers.len() {
                    let (row, r) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
                    if app.layer == n {
                        ui.painter().rect_filled(row, 8.0, RAISED);
                    }
                    if r.clicked() {
                        app.layer = n;
                    }
                    let eye = Rect::from_center_size(row.left_center() + vec2(22.0, 0.0), vec2(30.0, 30.0));
                    let shown = app.layers[n].1;
                    if icon_at(ui, eye, ("eye", n), if shown { i::EYE } else { i::EYE_SLASH }, false).clicked() {
                        app.layers[n].1 = !shown;
                    }
                    let thumb = Rect::from_min_size(row.min + vec2(48.0, 8.0), vec2(48.0, 40.0));
                    let bg = app.layers[n].0 == "Background";
                    ui.painter().rect_filled(thumb, 5.0, Color32::from_gray(if bg { 220 } else { 70 }));
                    ui.painter().text(row.left_center() + vec2(110.0, 0.0), Align2::LEFT_CENTER, &app.layers[n].0, FontId::proportional(14.0), TEXT);
                    if bg {
                        ui.painter().text(row.right_center() - vec2(20.0, 0.0), Align2::CENTER_CENTER, i::LOCK, FontId::proportional(18.0), MUTED);
                    }
                }
            });
        }

        ui.separator();
        let caret = if app.color_open { i::CARET_DOWN } else { i::CARET_RIGHT };
        if ui.selectable_label(false, format!("{}  Color   {}", i::PALETTE, caret)).clicked() {
            app.color_open = !app.color_open;
        }
        if app.color_open {
            ui.add_space(8.0);
            color_picker(ui, app);
        }
    });
}

fn color_picker(ui: &mut egui::Ui, app: &mut App) {
    ui.horizontal(|ui| {
        let (rect, r) = ui.allocate_exact_size(vec2(210.0, 210.0), Sense::click_and_drag());
        let (c, radius) = (rect.center(), 105.0);
        if let Some(p) = r.interact_pointer_pos() {
            let d = p - c;
            app.hue = (-d.y.atan2(d.x) / TAU).rem_euclid(1.0);
            app.sat = (d.length() / radius).min(1.0);
        }
        let mut mesh = Mesh::default();
        mesh.colored_vertex(c, Color32::WHITE);
        for n in 0..=96u32 {
            let h = n as f32 / 96.0;
            let a = -h * TAU;
            mesh.colored_vertex(c + radius * vec2(a.cos(), a.sin()), Hsva::new(h, 1.0, 1.0, 1.0).into());
            if n > 0 {
                mesh.add_triangle(0, n, n + 1);
            }
        }
        ui.painter().add(Shape::mesh(mesh));
        let a = -app.hue * TAU;
        let mark = c + app.sat * radius * vec2(a.cos(), a.sin());
        ui.painter().circle_stroke(mark, 9.0, Stroke::new(2.0, Color32::WHITE));

        ui.add_space(20.0);
        let (bar, r) = ui.allocate_exact_size(vec2(22.0, 210.0), Sense::click_and_drag());
        if let Some(p) = r.interact_pointer_pos() {
            app.val = ((bar.bottom() - p.y) / bar.height()).clamp(0.0, 1.0);
        }
        gradient(ui, bar.shrink2(vec2(6.0, 0.0)), Hsva::new(app.hue, app.sat, 1.0, 1.0).into(), Color32::BLACK);
        let knob = pos2(bar.center().x, bar.bottom() - app.val * bar.height());
        ui.painter().circle(knob, 10.0, Hsva::new(app.hue, app.sat, app.val, 1.0), Stroke::new(2.0, Color32::WHITE));
    });
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        for hex in [0xffffff, 0x6e7391, 0x38a6dc, 0x6fd35a, 0xe8a43c, 0xe63e50u32] {
            let col = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
            let (rect, r) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
            ui.painter().circle_filled(rect.center(), 12.0, col);
            if r.clicked() {
                let h = Hsva::from(col);
                (app.hue, app.sat, app.val) = (h.h, h.s, h.v);
            }
        }
        button(ui, i::EYEDROPPER, true);
    });
}

fn gradient(ui: &egui::Ui, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(m));
}

// Blank document until the real canvas engine exists.
pub fn canvas(ctx: &egui::Context) {
    let frame = egui::Frame::none().fill(WINDOW).inner_margin(24.0);
    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        let area = ui.available_rect_before_wrap();
        let w = area.width().min(area.height() * 1.52);
        let r = Rect::from_center_size(area.center(), vec2(w, w / 1.52));
        ui.painter().rect_filled(r, 6.0, Color32::from_rgb(44, 45, 52));
    });
}

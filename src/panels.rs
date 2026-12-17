use crate::{theme::*, tools, tools::Mode, App};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, ColorImage, FontId, Layout, Mesh, Rect, Response, RichText, Rounding,
    Sense, Shape, Stroke, TextureHandle, TextureOptions, UiBuilder, ViewportCommand,
};
use egui_phosphor::regular as i;
use std::f32::consts::{PI, TAU};

// Layout, in points. Everything below is positioned from these.
const TITLE_H: f32 = 60.0;
const STRIP_W: f32 = 77.0;
const SIDE_W: f32 = 322.0;
const CANVAS_MARGIN: f32 = 28.0;
const ROW_H: f32 = 57.0;
const COLOR_HEAD_H: f32 = 60.0;
const WHEEL: f32 = 214.0;
const COLOR_OPEN_H: f32 = 380.0;

// ---------------------------------------------------------------- helpers

fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let (i, f) = (h6.floor(), h6.fract());
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i as i32 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color32::from_rgb((r * 255.0 + 0.5) as u8, (g * 255.0 + 0.5) as u8, (b * 255.0 + 0.5) as u8)
}

fn to_hsv(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, if max == 0.0 { 0.0 } else { d / max }, max)
}

fn icon(ui: &egui::Ui, center: egui::Pos2, glyph: &str, size: f32, color: Color32) {
    ui.painter().text(center, Align2::CENTER_CENTER, glyph, FontId::proportional(size), color);
}

/// Icon in a clickable rect. `on` draws the raised "selected" background.
fn icon_btn(ui: &mut egui::Ui, rect: Rect, id: impl std::hash::Hash, glyph: &str, size: f32, color: Color32, on: bool) -> Response {
    let r = ui.interact(rect, ui.id().with(id), Sense::click());
    if on || r.hovered() {
        ui.painter().rect_filled(rect, 12.0, if on { RAISED } else { RAISED.gamma_multiply(0.6) });
    }
    icon(ui, rect.center(), glyph, size, color);
    r
}

fn card(ui: &egui::Ui, rect: Rect, rounding: impl Into<Rounding>) {
    ui.painter().rect_filled(rect, rounding, PANEL);
}

fn card_edge(ui: &egui::Ui, rect: Rect, rounding: impl Into<Rounding>) {
    ui.painter().rect_stroke(rect.shrink(0.5), rounding, Stroke::new(1.0_f32, border()));
}

// ---------------------------------------------------------------- frame

pub fn ui(ctx: &egui::Context, app: &mut App) {
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
        let screen = ctx.screen_rect();
        let maxed = ctx.input(|s| s.viewport().maximized.unwrap_or(false));
        let r = if ROUNDED_WINDOW && !maxed { WINDOW_RADIUS } else { 0.0 };

        ui.painter().rect_filled(screen, r, WINDOW);

        let title = Rect::from_min_max(screen.min, pos2(screen.max.x, screen.min.y + TITLE_H));
        let strip = Rect::from_min_max(pos2(screen.min.x, title.max.y), pos2(screen.min.x + STRIP_W, screen.max.y));
        let side = Rect::from_min_max(pos2(screen.max.x - SIDE_W - 8.0, title.max.y + 4.0), pos2(screen.max.x - 8.0, screen.max.y - 8.0));
        let area = Rect::from_min_max(pos2(strip.max.x, title.max.y), pos2(side.min.x, screen.max.y));

        canvas(ui, area);
        title_bar(ui, app, title, r);
        tool_strip(ui, app, strip, r);
        side_panel(ui, app, side);

        card_edge(ui, screen, r); // window outline
    });
}

// ---------------------------------------------------------------- title bar

fn title_bar(ui: &mut egui::Ui, _app: &mut App, bar: Rect, window_r: f32) {
    let ctx = ui.ctx().clone();
    ui.painter().rect_filled(bar, Rounding { nw: window_r, ne: window_r, sw: 0.0, se: 0.0 }, TITLE);
    ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0_f32, border()));

    let drag = ui.interact(bar, ui.id().with("drag"), Sense::click_and_drag());
    if drag.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    let cy = bar.center().y;
    ui.painter().text(pos2(bar.center().x, cy), Align2::CENTER_CENTER, "Hourglass", FontId::proportional(18.0), TEXT);

    // logo tile with a two-peak mountain mark
    let tile = Rect::from_center_size(pos2(bar.left() + 44.0, cy), vec2(40.0, 32.0));
    ui.painter().rect_filled(tile, 9.0, LOGO_TILE);
    let c = tile.center();
    let peak = |pts: [(f32, f32); 3]| Shape::convex_polygon(pts.iter().map(|&(x, y)| c + vec2(x, y)).collect(), Color32::WHITE, Stroke::new(1.5_f32, LOGO_TILE));
    ui.painter().add(peak([(-2.0, 10.0), (7.5, -6.0), (17.0, 10.0)]));
    ui.painter().add(peak([(-17.0, 10.0), (-5.5, -11.0), (6.0, 10.0)]));

    // file menu: frameless "Untitled  v"
    let menu_rect = Rect::from_min_size(pos2(bar.left() + 80.0, cy - 19.0), vec2(150.0, 38.0));
    let mut menu_ui = ui.new_child(UiBuilder::new().max_rect(menu_rect).layout(Layout::left_to_right(Align::Center)));
    menu_ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        for s in [&mut w.inactive, &mut w.hovered, &mut w.active] {
            s.bg_stroke = Stroke::NONE;
        }
        ui.spacing_mut().button_padding = vec2(8.0, 7.0);
        ui.menu_button(RichText::new(format!("Untitled   {}", i::CARET_DOWN)).size(17.0), |ui| {
            let _ = ui.button("New");
            let _ = ui.button("Open…");
            let _ = ui.button("Save");
        });
    });

    // undo / redo
    let undo = Rect::from_center_size(pos2(bar.left() + 272.0, cy), vec2(44.0, 38.0));
    let redo = Rect::from_center_size(pos2(bar.left() + 331.0, cy), vec2(44.0, 38.0));
    icon_btn(ui, undo, "undo", i::ARROW_U_UP_LEFT, 29.0, TEXT, false).on_hover_text("Undo");
    icon_btn(ui, redo, "redo", i::ARROW_U_UP_RIGHT, 29.0, MUTED, false).on_hover_text("Redo");
    ui.painter().vline(bar.left() + 301.5, (cy - 11.0)..=(cy + 11.0), Stroke::new(1.0_f32, border()));

    // window controls
    let dots = [
        (i::X, Color32::from_rgb(239, 62, 66), ViewportCommand::Close),
        (i::SQUARE, Color32::from_rgb(40, 190, 80), ViewportCommand::Maximized(!ctx.input(|s| s.viewport().maximized.unwrap_or(false)))),
        (i::MINUS, Color32::from_rgb(40, 120, 245), ViewportCommand::Minimized(true)),
    ];
    for (n, (glyph, fill, cmd)) in dots.into_iter().enumerate() {
        let rect = Rect::from_center_size(pos2(bar.right() - 32.0 - 51.0 * n as f32, cy), vec2(32.0, 32.0));
        let r = ui.interact(rect, ui.id().with(("dot", n)), Sense::click());
        let fill = if r.hovered() { fill.lerp_to_gamma(Color32::WHITE, 0.15) } else { fill };
        ui.painter().circle_filled(rect.center(), 16.0, fill);
        icon(ui, rect.center(), glyph, 16.0, Color32::WHITE);
        if r.clicked() {
            ctx.send_viewport_cmd(cmd);
        }
    }
}

// ---------------------------------------------------------------- tool strip

fn tool_strip(ui: &mut egui::Ui, app: &mut App, strip: Rect, window_r: f32) {
    let rounding = Rounding { nw: 0.0, ne: 16.0, sw: window_r, se: 16.0 };
    card(ui, strip, rounding);
    card_edge(ui, strip, rounding);

    let cx = strip.center().x;
    let m = app.mode as usize;
    let list = if app.mode == Mode::Pixel { tools::PIXEL } else { tools::VECTOR };

    // Pixel / Vector switch, pinned to the bottom
    let pill = Rect::from_center_size(pos2(cx, strip.bottom() - 16.0 - 42.0), vec2(44.0, 84.0));
    ui.painter().rect_filled(pill, 22.0, WINDOW);
    let t = ui.ctx().animate_bool_with_time(egui::Id::new("mode"), app.mode == Mode::Vector, 0.16);
    ui.painter().circle_filled(pos2(cx, pill.top() + 22.0 + 40.0 * t), 18.0, ACCENT);
    for (n, (mode, glyph, tip)) in [(Mode::Pixel, i::PAINT_BRUSH, "Pixel tools"), (Mode::Vector, i::BEZIER_CURVE, "Vector tools")].into_iter().enumerate() {
        let half = Rect::from_min_size(pill.min + vec2(0.0, 42.0 * n as f32), vec2(44.0, 42.0));
        let r = ui.interact(half, ui.id().with(("mode", n)), Sense::click()).on_hover_text(tip);
        icon(ui, half.center(), glyph, 21.0, if app.mode == mode { Color32::WHITE } else { MUTED });
        if r.clicked() {
            app.mode = mode;
        }
    }
    ui.painter().hline((strip.left() + 14.0)..=(strip.right() - 14.0), pill.top() - 12.0, Stroke::new(1.0_f32, border()));

    // tools: spacing adapts to the window height (like the mockup when there is room)
    let region = Rect::from_min_max(pos2(strip.left() + 13.0, strip.top() + 14.0), pos2(strip.right() - 13.0, pill.top() - 20.0));
    let pitch = (region.height() / list.len() as f32).clamp(34.0, 48.0);
    ui.allocate_new_ui(UiBuilder::new().max_rect(region), |ui| {
        egui::ScrollArea::vertical().id_salt("tool_scroll").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (n, (glyph, name)) in list.iter().enumerate() {
                let (slot, _) = ui.allocate_exact_size(vec2(region.width(), pitch), Sense::hover());
                let rect = slot.shrink2(vec2(0.0, 1.5));
                if icon_btn(ui, rect, ("tool", m, n), glyph, 30.0, TEXT, app.tool[m] == n).on_hover_text(*name).clicked() {
                    app.tool[m] = n;
                }
            }
        });
    });
}

// ---------------------------------------------------------------- side panel

fn tab(ui: &mut egui::Ui, x: f32, cy: f32, glyph: &str, label: &str, on: bool) -> (bool, f32) {
    let color = if on { TEXT } else { SOFT };
    let size = if on { 17.0 } else { 15.0 };
    let g_icon = ui.painter().layout_no_wrap(glyph.into(), FontId::proportional(27.0), color);
    let g_text = ui.painter().layout_no_wrap(label.into(), FontId::proportional(size), color);
    let w = g_icon.size().x + 12.0 + g_text.size().x;
    let rect = Rect::from_min_size(pos2(x, cy - 20.0), vec2(w, 44.0));
    let r = ui.interact(rect, ui.id().with(("tab", label)), Sense::click());
    ui.painter().galley(pos2(x, cy - g_icon.size().y / 2.0), g_icon.clone(), color);
    ui.painter().galley(pos2(x + g_icon.size().x + 12.0, cy - g_text.size().y / 2.0), g_text, color);
    if on {
        let y = cy + 22.0;
        ui.painter().rect_filled(Rect::from_min_max(pos2(x, y), pos2(x + w, y + 2.5)), 1.5, TEXT);
    }
    (r.clicked(), w)
}

fn side_panel(ui: &mut egui::Ui, app: &mut App, side: Rect) {
    card(ui, side, 14.0);
    card_edge(ui, side, 14.0);

    // tabs
    let cy = side.top() + 33.0;
    let (layers_clicked, w) = tab(ui, side.left() + 20.0, cy, i::STACK, "Layers", !app.inspector);
    let x2 = side.left() + 20.0 + w + 38.0;
    ui.painter().vline(x2 - 19.0, (cy - 10.0)..=(cy + 10.0), Stroke::new(1.0_f32, border()));
    let (inspector_clicked, _) = tab(ui, x2, cy, i::SLIDERS_HORIZONTAL, "Inspector", app.inspector);
    if layers_clicked {
        app.inspector = false;
    }
    if inspector_clicked {
        app.inspector = true;
    }
    let plus = Rect::from_center_size(pos2(side.right() - 30.0, cy), vec2(38.0, 38.0));
    if icon_btn(ui, plus, "plus", i::PLUS, 29.0, TEXT, false).on_hover_text("New layer").clicked() {
        app.layers.insert(0, (format!("Layer {}", app.layers.len()), true));
        app.layer = 0;
    }

    // color card (pinned to the bottom) and the area above it
    let card_h = if app.color_open { COLOR_OPEN_H } else { COLOR_HEAD_H };
    let color = Rect::from_min_max(pos2(side.left() + 3.0, side.bottom() - 3.0 - card_h), pos2(side.right() - 3.0, side.bottom() - 3.0));
    let list = Rect::from_min_max(pos2(side.left() + 8.0, side.top() + 72.0), pos2(side.right() - 8.0, color.top() - 8.0));

    if app.inspector {
        ui.painter().text(list.left_top() + vec2(12.0, 14.0), Align2::LEFT_TOP, "Select an object to edit its properties.", FontId::proportional(14.0), SOFT);
    } else {
        layer_list(ui, app, list);
    }
    color_card(ui, app, color);
}

fn checker(ui: &egui::Ui, rect: Rect) {
    let p = ui.painter().with_clip_rect(rect);
    p.rect_filled(rect, 6.0, Color32::from_gray(238));
    let cell = 8.0;
    for cx in 0..=((rect.width() / cell) as i32) {
        for cy in 0..=((rect.height() / cell) as i32) {
            if (cx + cy) % 2 == 1 {
                let min = rect.min + vec2(cx as f32, cy as f32) * cell;
                p.rect_filled(Rect::from_min_size(min, vec2(cell, cell)), 0.0, Color32::from_gray(200));
            }
        }
    }
    ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, Color32::from_white_alpha(40)));
}

fn layer_list(ui: &mut egui::Ui, app: &mut App, list: Rect) {
    ui.allocate_new_ui(UiBuilder::new().max_rect(list), |ui| {
        egui::ScrollArea::vertical().id_salt("layer_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for n in 0..app.layers.len() {
                let (row, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                if app.layer == n {
                    ui.painter().rect_filled(row, 12.0, RAISED);
                }
                if r.clicked() {
                    app.layer = n;
                }
                let cy = row.center().y;
                let shown = app.layers[n].1;
                let eye = Rect::from_center_size(pos2(row.left() + 28.0, cy), vec2(34.0, 34.0));
                if icon_btn(ui, eye, ("eye", n), if shown { i::EYE } else { i::EYE_SLASH }, 30.0, TEXT, false).clicked() {
                    app.layers[n].1 = !shown;
                }
                checker(ui, Rect::from_min_size(pos2(row.left() + 56.0, cy - 20.0), vec2(52.0, 40.0)));
                ui.painter().text(pos2(row.left() + 124.0, cy), Align2::LEFT_CENTER, &app.layers[n].0, FontId::proportional(16.0), TEXT);
                if app.layers[n].0 == "Background" {
                    icon(ui, pos2(row.right() - 28.0, cy), i::LOCK, 28.0, TEXT);
                }
            }
        });
    });
}

// ---------------------------------------------------------------- color

fn make_wheel(ctx: &egui::Context) -> TextureHandle {
    const N: usize = 512;
    let rad = N as f32 / 2.0;
    let mut pixels = Vec::with_capacity(N * N);
    for y in 0..N {
        for x in 0..N {
            let (dx, dy) = (x as f32 + 0.5 - rad, y as f32 + 0.5 - rad);
            let d = (dx * dx + dy * dy).sqrt();
            let c = hsv((-dy.atan2(dx) / TAU).rem_euclid(1.0), (d / rad).min(1.0), 1.0);
            let a = ((rad - d).clamp(0.0, 1.0) * 255.0) as u8; // anti-aliased rim
            pixels.push(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a));
        }
    }
    ctx.load_texture("hue_wheel", ColorImage { size: [N, N], pixels }, TextureOptions::LINEAR)
}

/// Vertical gradient inside a pill shape. A triangle fan whose vertex colors follow y exactly
/// (linear interpolation is exact for a linear ramp); the rim is cleaned up by an anti-aliased ring.
fn pill_gradient(ui: &egui::Ui, rect: Rect, top: Color32, bottom: Color32) {
    let big = rect.expand(1.0);
    let r = big.width() / 2.0;
    let at = |y: f32| top.lerp_to_gamma(bottom, ((y - rect.top()) / rect.height()).clamp(0.0, 1.0));
    let mut pts = Vec::new();
    for k in 0..=14 {
        let a = PI + PI * k as f32 / 14.0;
        pts.push(pos2(big.center().x + r * a.cos(), big.top() + r + r * a.sin()));
    }
    for k in 0..=14 {
        let a = PI * k as f32 / 14.0;
        pts.push(pos2(big.center().x + r * a.cos(), big.bottom() - r + r * a.sin()));
    }
    let mut mesh = Mesh::default();
    mesh.colored_vertex(big.center(), at(big.center().y));
    for p in &pts {
        mesh.colored_vertex(*p, at(p.y));
    }
    let n = pts.len() as u32;
    for k in 1..=n {
        mesh.add_triangle(0, k, if k == n { 1 } else { k + 1 });
    }
    ui.painter().add(Shape::mesh(mesh));
    ui.painter().rect_stroke(rect.expand(1.5), rect.width() / 2.0 + 1.5, Stroke::new(3.0_f32, PANEL));
}

fn color_card(ui: &mut egui::Ui, app: &mut App, card_rect: Rect) {
    card(ui, card_rect, 14.0);
    card_edge(ui, card_rect, 14.0);

    // header
    let head = Rect::from_min_size(card_rect.min, vec2(card_rect.width(), COLOR_HEAD_H));
    if ui.interact(head, ui.id().with("color_head"), Sense::click()).clicked() {
        app.color_open = !app.color_open;
    }
    let hc = head.center().y;
    icon(ui, pos2(card_rect.left() + 32.0, hc), i::PALETTE, 30.0, TEXT);
    ui.painter().text(pos2(card_rect.left() + 62.0, hc), Align2::LEFT_CENTER, "Color", FontId::proportional(18.0), TEXT);
    let caret = if app.color_open { i::CARET_DOWN } else { i::CARET_RIGHT };
    icon(ui, pos2(card_rect.right() - 30.0, hc), caret, 26.0, TEXT);
    if !app.color_open {
        return;
    }

    // wheel + value slider, centered as a group
    let group_w = WHEEL + 28.0 + 18.0;
    let gx = card_rect.center().x - group_w / 2.0;
    let wheel = Rect::from_min_size(pos2(gx, card_rect.top() + COLOR_HEAD_H + 4.0), vec2(WHEEL, WHEEL));
    let (c, radius) = (wheel.center(), WHEEL / 2.0);

    let r = ui.interact(wheel, ui.id().with("wheel"), Sense::click_and_drag());
    if let Some(p) = r.interact_pointer_pos() {
        let d = p - c;
        app.hue = (-d.y.atan2(d.x) / TAU).rem_euclid(1.0);
        app.sat = (d.length() / radius).min(1.0);
    }
    let tex = app.wheel.get_or_insert_with(|| make_wheel(ui.ctx())).id();
    ui.painter().image(tex, wheel, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    let current = hsv(app.hue, app.sat, app.val);
    let a = -app.hue * TAU;
    let mark = c + app.sat * radius * vec2(a.cos(), a.sin());
    ui.painter().circle(mark, 14.0, current, Stroke::new(2.5_f32, Color32::WHITE));

    let track = Rect::from_center_size(pos2(wheel.right() + 28.0 + 9.0, wheel.center().y), vec2(18.0, WHEEL - 8.0));
    let r = ui.interact(track.expand2(vec2(10.0, 14.0)), ui.id().with("value"), Sense::click_and_drag());
    if let Some(p) = r.interact_pointer_pos() {
        app.val = ((track.bottom() - p.y) / track.height()).clamp(0.0, 1.0);
    }
    pill_gradient(ui, track, hsv(app.hue, app.sat, 1.0), Color32::BLACK);
    let knob = pos2(track.center().x, track.bottom() - app.val * track.height());
    ui.painter().circle(knob, 13.0, hsv(app.hue, app.sat, app.val), Stroke::new(2.5_f32, Color32::WHITE));

    // swatches + eyedropper
    let row_y = wheel.bottom() + 24.0 + 24.5;
    for (n, hex) in [0xffffff, 0x6e7391, 0x38a6dc, 0x6fd35a, 0xe8a43c, 0xe63e50u32].into_iter().enumerate() {
        let col = Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
        let rect = Rect::from_center_size(pos2(wheel.center().x + (n as f32 - 2.5) * 37.0, row_y), vec2(30.0, 30.0));
        let r = ui.interact(rect, ui.id().with(("swatch", n)), Sense::click());
        ui.painter().circle_filled(rect.center(), 12.5, col);
        if r.hovered() {
            ui.painter().circle_stroke(rect.center(), 14.5, Stroke::new(1.5_f32, Color32::from_white_alpha(90)));
        }
        if r.clicked() {
            (app.hue, app.sat, app.val) = to_hsv(col);
        }
    }
    let drop = Rect::from_center_size(pos2(track.center().x, row_y), vec2(50.0, 49.0));
    let r = ui.interact(drop, ui.id().with("dropper"), Sense::click());
    ui.painter().rect_filled(drop, 13.0, if r.hovered() { BUTTON.lerp_to_gamma(Color32::WHITE, 0.08) } else { BUTTON });
    icon(ui, drop.center(), i::EYEDROPPER, 31.0, TEXT);
}

// ---------------------------------------------------------------- canvas

// Blank document until the real canvas engine exists.
fn canvas(ui: &mut egui::Ui, area: Rect) {
    let area = area.shrink(CANVAS_MARGIN);
    let w = area.width().min(area.height() * 1.52);
    let r = Rect::from_center_size(area.center(), vec2(w, w / 1.52));
    ui.painter().rect_filled(r, 9.0, Color32::from_rgb(44, 45, 52));
}

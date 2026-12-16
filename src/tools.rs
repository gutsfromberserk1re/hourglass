use egui_phosphor::regular as i;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Pixel,
    Vector,
}

pub type Tool = (&'static str, &'static str); // (icon, name)

pub const PIXEL: &[Tool] = &[
    (i::SELECTION, "Marquee select"),
    (i::ARROWS_OUT_CARDINAL, "Move"),
    (i::CROP, "Crop"),
    (i::MAGIC_WAND, "Magic wand"),
    (i::PAINT_BRUSH, "Brush"),
    (i::ERASER, "Eraser"),
    (i::GRADIENT, "Gradient"),
    (i::EYEDROPPER, "Eyedropper"),
    (i::TEXT_T, "Text"),
    (i::CIRCLE, "Ellipse"),
    (i::RECTANGLE, "Rectangle"),
    (i::HAND, "Hand"),
    (i::MAGNIFYING_GLASS, "Zoom"),
    (i::STAMP, "Clone stamp"),
    (i::BANDAIDS, "Healing"),
];

pub const VECTOR: &[Tool] = &[
    (i::CURSOR, "Move"),
    (i::PATH, "Node"),
    (i::PEN_NIB, "Pen"),
    (i::PENCIL_SIMPLE, "Pencil"),
    (i::LINE_SEGMENT, "Line"),
    (i::RECTANGLE, "Rectangle"),
    (i::CIRCLE, "Ellipse"),
    (i::POLYGON, "Polygon"),
    (i::SCISSORS, "Knife"),
    (i::GRADIENT, "Fill gradient"),
    (i::TEXT_T, "Text"),
    (i::EYEDROPPER, "Eyedropper"),
    (i::HAND, "Hand"),
    (i::MAGNIFYING_GLASS, "Zoom"),
];

//! Design tokens (colors, type), global style and a few painting primitives.
//!
//! Direction: neutral, flat surfaces with thin borders; one accent color per screen;
//! Inter everywhere (embedded, so it looks identical on macOS, Windows and Linux).

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::sync::Arc;

// ---- neutral palette ----
pub const BG: Color32 = Color32::from_rgb(17, 16, 24);
pub const SIDEBAR: Color32 = Color32::from_rgb(13, 12, 19);
pub const TEXT: Color32 = Color32::from_rgb(245, 245, 248);
pub const TEXT_DIM: Color32 = Color32::from_rgb(168, 167, 184);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(112, 111, 128);

// ---- accents ----
pub const PINK: Color32 = Color32::from_rgb(255, 79, 154);
pub const PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
pub const VIOLET: Color32 = Color32::from_rgb(160, 110, 255);
pub const INDIGO: Color32 = Color32::from_rgb(99, 102, 241);
pub const BLUE: Color32 = Color32::from_rgb(59, 130, 246);
pub const CYAN: Color32 = Color32::from_rgb(34, 190, 230);
pub const TEAL: Color32 = Color32::from_rgb(20, 184, 166);
pub const GREEN: Color32 = Color32::from_rgb(48, 200, 100);
pub const YELLOW: Color32 = Color32::from_rgb(250, 196, 40);
pub const ORANGE: Color32 = Color32::from_rgb(249, 130, 40);
pub const RED: Color32 = Color32::from_rgb(240, 72, 72);
pub const GREY: Color32 = Color32::from_rgb(128, 126, 146);

pub fn white(a: u8) -> Color32 {
    Color32::from_white_alpha(a)
}

pub const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Same color with a new opacity (0..1). Expects an opaque input color.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn lighten(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::WHITE, t)
}
pub fn darken(c: Color32, t: f32) -> Color32 {
    mix(c, Color32::BLACK, t)
}
pub fn partner(c: Color32) -> Color32 {
    mix(c, PURPLE, 0.35)
}

// ---- type scale (Inter) ----
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}
pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, bytes) in [
        ("inter-400", &include_bytes!("../assets/fonts/Inter-400.ttf")[..]),
        ("inter-500", &include_bytes!("../assets/fonts/Inter-500.ttf")[..]),
        ("inter-600", &include_bytes!("../assets/fonts/Inter-600.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    let fam = |first: &str| {
        let mut v = fallback.clone();
        v.insert(0, first.to_string());
        v
    };
    fonts.families.insert(FontFamily::Proportional, fam("inter-400"));
    fonts.families.insert(FontFamily::Name("medium".into()), fam("inter-500"));
    fonts.families.insert(FontFamily::Name("bold".into()), fam("inter-600"));
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context) {
    use egui::{TextStyle, Visuals};
    let mut style = (*ctx.style()).clone();
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = Color32::from_rgb(28, 27, 38);
    v.window_stroke = Stroke::new(1.0_f32, white(22));
    v.window_corner_radius = CornerRadius::same(14);
    v.extreme_bg_color = Color32::from_rgb(12, 11, 18);
    v.faint_bg_color = white(5);
    v.code_bg_color = Color32::from_rgb(12, 11, 18);
    v.hyperlink_color = CYAN;
    v.selection.bg_fill = alpha(INDIGO, 0.55);
    v.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.text_cursor.stroke = Stroke::new(1.5_f32, Color32::WHITE);
    let r = CornerRadius::same(8);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
        w.fg_stroke = Stroke::new(1.0_f32, TEXT);
        w.bg_stroke = Stroke::new(1.0_f32, white(18));
    }
    v.widgets.inactive.bg_fill = white(12);
    v.widgets.inactive.weak_bg_fill = white(10);
    v.widgets.hovered.bg_fill = white(20);
    v.widgets.hovered.weak_bg_fill = white(18);
    v.widgets.active.bg_fill = white(28);
    v.widgets.active.weak_bg_fill = white(26);
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) };
    v.window_shadow = v.popup_shadow;
    style.visuals = v;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size.y = 30.0;
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.text_styles = [
        (TextStyle::Heading, bold(26.0)),
        (TextStyle::Body, regular(14.0)),
        (TextStyle::Button, medium(14.0)),
        (TextStyle::Small, regular(12.0)),
        (TextStyle::Monospace, mono(12.5)),
    ]
    .into();
    ctx.set_style(style);
}

// ---------------------------------------------------------------------------------------------
// Painting primitives
// ---------------------------------------------------------------------------------------------

pub fn rounded_points(rect: Rect, r: f32) -> Vec<Pos2> {
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let seg = 10;
    let mut pts = Vec::with_capacity(seg * 4 + 4);
    let corners = [
        (Pos2::new(rect.max.x - r, rect.min.y + r), -90.0f32),
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0),
        (Pos2::new(rect.min.x + r, rect.max.y - r), 90.0),
        (Pos2::new(rect.min.x + r, rect.min.y + r), 180.0),
    ];
    for (c, start) in corners {
        for i in 0..=seg {
            let a = (start + 90.0 * i as f32 / seg as f32).to_radians();
            pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
        }
    }
    pts
}

pub fn gradient_rounded(p: &Painter, rect: Rect, r: f32, c1: Color32, c2: Color32, dir: Vec2) {
    p.add(gradient_shape(rect, r, c1, c2, dir));
}

pub fn gradient_shape(rect: Rect, r: f32, c1: Color32, c2: Color32, dir: Vec2) -> Shape {
    let pts = rounded_points(rect, r);
    let d = dir.normalized();
    let proj = |q: Pos2| (q - rect.min).dot(d);
    let corners = [rect.min, rect.max, Pos2::new(rect.min.x, rect.max.y), Pos2::new(rect.max.x, rect.min.y)];
    let lo = corners.iter().map(|q| proj(*q)).fold(f32::MAX, f32::min);
    let hi = corners.iter().map(|q| proj(*q)).fold(f32::MIN, f32::max);
    let t = |q: Pos2| ((proj(q) - lo) / (hi - lo).max(1.0)).clamp(0.0, 1.0);
    let mut mesh = Mesh::default();
    let c = rect.center();
    mesh.colored_vertex(c, mix(c1, c2, t(c)));
    for q in &pts {
        mesh.colored_vertex(*q, mix(c1, c2, t(*q)));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    Shape::mesh(mesh)
}

/// Soft radial glow (backgrounds, hero illustrations).
pub fn glow(p: &Painter, center: Pos2, radius: f32, color: Color32) {
    let seg = 64u32;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for (rf, cf) in [(0.35f32, 0.62f32), (0.7, 0.22), (1.0, 0.0)] {
        for i in 0..seg {
            let a = i as f32 / seg as f32 * std::f32::consts::TAU;
            mesh.colored_vertex(center + Vec2::new(a.cos(), a.sin()) * radius * rf, color.gamma_multiply(cf));
        }
    }
    for i in 0..seg {
        let j = (i + 1) % seg;
        mesh.add_triangle(0, 1 + i, 1 + j);
        for ring in 0..2u32 {
            let a0 = 1 + ring * seg;
            let a1 = 1 + (ring + 1) * seg;
            mesh.add_triangle(a0 + i, a1 + i, a1 + j);
            mesh.add_triangle(a0 + i, a1 + j, a0 + j);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// Flat surface: subtle fill + hairline border. `tint` = selected/accent surface.
pub fn surface_shapes(rect: Rect, r: f32, tint: Option<Color32>, hover: f32) -> Vec<Shape> {
    let cr = CornerRadius::same(r.min(255.0) as u8);
    match tint {
        Some(c) => vec![
            Shape::rect_filled(rect, cr, Color32::from_black_alpha(60)),
            Shape::rect_filled(rect, cr, white(9)),
            Shape::rect_filled(rect, cr, alpha(c, 0.03)),
            Shape::rect_stroke(rect, cr, Stroke::new(2.0_f32, white(170)), StrokeKind::Inside),
        ],
        None => vec![
            Shape::rect_filled(rect, cr, Color32::from_black_alpha(72)),
            Shape::rect_filled(rect, cr, white((4.0 + 8.0 * hover) as u8)),
            Shape::rect_stroke(rect, cr, Stroke::new(1.0_f32, white((16.0 + 14.0 * hover) as u8)), StrokeKind::Inside),
        ],
    }
}

pub fn surface(p: &Painter, rect: Rect, r: f32, tint: Option<Color32>, hover: f32) {
    p.add(Shape::Vec(surface_shapes(rect, r, tint, hover)));
}

/// Progress ring. Angles in radians, 0 = 3 o'clock, clockwise.
#[allow(clippy::too_many_arguments)]
pub fn ring(p: &Painter, center: Pos2, radius: f32, width: f32, start: f32, frac: f32, c1: Color32, c2: Color32) {
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.0 {
        return;
    }
    let steps = ((120.0 * frac).ceil() as usize).max(2);
    let mut prev: Option<Pos2> = None;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start + t * frac * std::f32::consts::TAU;
        let q = center + Vec2::new(a.cos(), a.sin()) * radius;
        if let Some(pp) = prev {
            p.line_segment([pp, q], Stroke::new(width, mix(c1, c2, t)));
        }
        prev = Some(q);
    }
    let a0 = start;
    let a1 = start + frac * std::f32::consts::TAU;
    p.circle_filled(center + Vec2::new(a0.cos(), a0.sin()) * radius, width / 2.0, c1);
    p.circle_filled(center + Vec2::new(a1.cos(), a1.sin()) * radius, width / 2.0, c2);
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Programmatic app icon (gradient squircle with a play symbol), any size.
pub fn app_icon_sized(n: u32) -> egui::IconData {
    let k = n as f32 / 128.0;
    let mut rgba = vec![0u8; (n * n * 4) as usize];
    let c1 = [255.0, 79.0, 154.0];
    let c2 = [99.0, 102.0, 241.0];
    let rad = 30.0 * k;
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let (lo, hi) = (8.0 * k, n as f32 - 8.0 * k);
            let cx = fx.clamp(lo + rad, hi - rad);
            let cy = fy.clamp(lo + rad, hi - rad);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            let inside = (rad - d + 0.5).clamp(0.0, 1.0) * if fx >= lo && fx <= hi && fy >= lo && fy <= hi { 1.0 } else { 0.0 };
            if inside <= 0.0 {
                continue;
            }
            let t = ((fx + fy) / (2.0 * n as f32)).clamp(0.0, 1.0);
            let mut col = [0.0f32; 3];
            for i in 0..3 {
                col[i] = c1[i] + (c2[i] - c1[i]) * t;
            }
            let (px, py) = ((fx - n as f32 / 2.0) / k, (fy - n as f32 / 2.0) / k);
            if px > -14.0 && px < 24.0 && py.abs() < (24.0 - px) * 0.58 && py.abs() < 22.0 {
                col = [255.0, 255.0, 255.0];
            }
            let i = ((y * n + x) * 4) as usize;
            rgba[i] = col[0] as u8;
            rgba[i + 1] = col[1] as u8;
            rgba[i + 2] = col[2] as u8;
            rgba[i + 3] = (inside * 255.0) as u8;
        }
    }
    egui::IconData { rgba, width: n, height: n }
}

pub fn app_icon() -> egui::IconData {
    app_icon_sized(128)
}

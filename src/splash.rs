//! Welcome screen: logo with a soft breathing halo, a title, one line and one button.

use crate::theme::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Shape, Stroke, Vec2};

#[derive(Default)]
pub struct Splash {
    start: Option<f64>,
}

pub enum SplashAction {
    None,
    Start,
    Dashboard,
}

/// The StreamNest logo: gradient squircle, play glyph and broadcast arcs.
pub fn paint_logo(p: &egui::Painter, rect: Rect, _k: f32) {
    let r = rect.width() * 0.28;
    gradient_rounded(p, rect, r, PINK, INDIGO, Vec2::new(1.0, 1.2));
    let c = rect.center() + Vec2::new(rect.width() * 0.04, 0.0);
    let s = rect.width() * 0.2;
    p.add(Shape::convex_polygon(vec![c + Vec2::new(-s * 0.75, -s), c + Vec2::new(s, 0.0), c + Vec2::new(-s * 0.75, s)], Color32::WHITE, Stroke::NONE));
    for (i, rad) in [0.30f32, 0.40].iter().enumerate() {
        let rr = rect.width() * rad;
        let pts: Vec<Pos2> = (0..=16)
            .map(|j| {
                let a = (-40.0 + 80.0 * j as f32 / 16.0f32).to_radians();
                c + Vec2::new(a.cos(), a.sin()) * rr
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(rect.width() * 0.035, white((220 - i * 80) as u8))));
    }
}

impl Splash {
    pub fn ui(&mut self, ui: &mut egui::Ui, rect: Rect, now: f64, installed: bool) -> SplashAction {
        let start = *self.start.get_or_insert(now);
        let t = (now - start) as f32;
        let p = ui.painter().clone();
        let center = rect.center() - Vec2::new(0.0, rect.height() * 0.12);
        let mut action = SplashAction::None;

        p.rect_filled(rect, 0.0, BG);
        let big = rect.width().max(rect.height());
        let intro = ease_out_cubic(t / 1.2);
        let drift = t * 0.2;
        glow(&p, center + Vec2::new(drift.cos() * 60.0, drift.sin() * 30.0), big * 0.55 * (0.7 + 0.3 * intro), alpha(PINK, 0.24 * intro));
        glow(&p, center + Vec2::new(-drift.sin() * 80.0, 40.0), big * 0.5 * (0.7 + 0.3 * intro), alpha(INDIGO, 0.24 * intro));

        // logo pops in, then breathes
        let ls = 112.0 * ease_out_back(((t - 0.1) / 0.7).clamp(0.0, 1.0));
        if ls > 1.0 {
            let breathe = 1.0 + 0.025 * (t * 2.0).sin();
            glow(&p, center, ls * 1.5, alpha(PINK, 0.30));
            for k in 0..2 {
                let ph = ((t * 0.4) + k as f32 * 0.5).fract();
                p.circle_stroke(center, ls * 0.6 + ph * 60.0, Stroke::new(1.2_f32, alpha(lighten(PINK, 0.3), 0.35 * (1.0 - ph) * intro)));
            }
            paint_logo(&p, Rect::from_center_size(center, Vec2::splat(ls * breathe)), 1.0);
        }

        let ta = ease_out_cubic((t - 0.55) / 0.6);
        if ta > 0.0 {
            p.text(Pos2::new(center.x, center.y + 104.0 + (1.0 - ta) * 14.0), Align2::CENTER_TOP, "StreamNest", bold(40.0), alpha(TEXT, ta));
        }
        let sa = ease_out_cubic((t - 0.8) / 0.6);
        if sa > 0.0 {
            p.text(Pos2::new(center.x, center.y + 160.0 + (1.0 - sa) * 10.0), Align2::CENTER_TOP, "Your own streaming service at home, on autopilot.", regular(16.0), alpha(TEXT_DIM, sa));
        }

        let ba = ease_out_cubic((t - 1.1) / 0.5);
        if ba > 0.0 {
            let label = if installed { "Open Mission control" } else { "Get started" };
            let br = Rect::from_center_size(Pos2::new(center.x, center.y + 236.0 + (1.0 - ba) * 10.0), Vec2::new(220.0, 48.0));
            let resp = ui.interact(br, ui.id().with("cta"), Sense::click());
            let hover = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
            p.rect_filled(br.expand(3.0 * hover), CornerRadius::same(27), alpha(PINK, 0.2 * hover * ba));
            gradient_rounded(&p, br, 24.0, alpha(lighten(PINK, 0.06 * hover), ba), alpha(INDIGO, ba), Vec2::new(1.0, 0.0));
            p.text(br.center(), Align2::CENTER_CENTER, label, bold(15.5), alpha(Color32::WHITE, ba));
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                action = if installed { SplashAction::Dashboard } else { SplashAction::Start };
            }
            if installed {
                let sr = Rect::from_center_size(Pos2::new(center.x, br.max.y + 28.0), Vec2::new(200.0, 22.0));
                let r2 = ui.interact(sr, ui.id().with("cta2"), Sense::click());
                p.text(sr.center(), Align2::CENTER_CENTER, "Change my setup", medium(13.5), alpha(if r2.hovered() { TEXT } else { TEXT_DIM }, ba));
                if r2.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    action = SplashAction::Start;
                }
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && t > 0.8 {
            action = if installed { SplashAction::Dashboard } else { SplashAction::Start };
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
        action
    }
}

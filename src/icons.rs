//! A small set of vector line icons (SF Symbols-like), drawn with strokes so they stay crisp at any size.

use eframe::egui::{epaint::PathShape, epaint::PathStroke, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Monitor,
    Globe,
    Server,
    Cube,
    Film,
    Tv,
    Music,
    Download,
    Shield,
    Search,
    Sparkles,
    Trash,
    Cloud,
    Lock,
    Home,
    Check,
    Play,
    Subtitles,
    Language,
    Sliders,
    Gear,
    Info,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Folder,
    Person,
    Key,
    Bolt,
    Heart,
    Clock,
    Plus,
    Minus,
    Refresh,
    List,
    Grid,
    Chart,
    Network,
    Inbox,
    Archive,
    Stop,
    Power,
    Eye,
    Copy,
    External,
    Warning,
    Xmark,
    Star,
    Arrows,
}

struct D<'a> {
    p: &'a Painter,
    c: Pos2,
    s: f32,
    w: f32,
    col: Color32,
}

impl D<'_> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        self.c + Vec2::new(x, y) * self.s
    }
    fn stroke(&self) -> PathStroke {
        PathStroke::new(self.w, self.col)
    }
    fn line(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| self.pt(*x, *y)).collect();
        self.p.add(Shape::Path(PathShape::line(v, self.stroke())));
        for (x, y) in [pts[0], pts[pts.len() - 1]] {
            self.p.circle_filled(self.pt(x, y), self.w * 0.5, self.col);
        }
    }
    fn closed(&self, pts: &[(f32, f32)]) {
        let v: Vec<Pos2> = pts.iter().map(|(x, y)| self.pt(*x, *y)).collect();
        self.p.add(Shape::Path(PathShape::closed_line(v, self.stroke())));
    }
    fn circle(&self, x: f32, y: f32, r: f32) {
        self.p.circle_stroke(self.pt(x, y), r * self.s, Stroke::new(self.w, self.col));
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        self.p.circle_filled(self.pt(x, y), r * self.s, self.col);
    }
    fn arc_pts(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
        let n = 24;
        (0..=n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    }
    fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
        let pts = self.arc_pts(cx, cy, r, a0, a1);
        self.line(&pts);
    }
    fn rrect(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) {
        let rect = Rect::from_min_max(self.pt(x0, y0), self.pt(x1, y1));
        self.p.rect_stroke(rect, CornerRadius::same((r * self.s) as u8), Stroke::new(self.w, self.col), StrokeKind::Middle);
    }
    fn fan(&self, pts: &[(f32, f32)]) {
        let mut m = Mesh::default();
        let cx = pts.iter().map(|p| p.0).sum::<f32>() / pts.len() as f32;
        let cy = pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32;
        m.colored_vertex(self.pt(cx, cy), self.col);
        for (x, y) in pts {
            m.colored_vertex(self.pt(*x, *y), self.col);
        }
        let n = pts.len() as u32;
        for i in 0..n {
            m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        self.p.add(Shape::mesh(m));
    }
}

fn star(cx: f32, cy: f32, r_out: f32, r_in: f32, points: usize, rot: f32) -> Vec<(f32, f32)> {
    (0..points * 2)
        .map(|i| {
            let r = if i % 2 == 0 { r_out } else { r_in };
            let a = (rot + i as f32 * 180.0 / points as f32).to_radians();
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

/// Paint `icon` centered in `rect` (uses the smaller side).
pub fn paint(p: &Painter, icon: Icon, rect: Rect, col: Color32) {
    let s = rect.width().min(rect.height());
    let d = D { p, c: rect.center(), s, w: (s * 0.075).clamp(1.3, 3.2), col };
    use Icon::*;
    match icon {
        Monitor => {
            d.rrect(-0.42, -0.34, 0.42, 0.2, 0.07);
            d.line(&[(0.0, 0.2), (0.0, 0.33)]);
            d.line(&[(-0.18, 0.36), (0.18, 0.36)]);
        }
        Globe => {
            d.circle(0.0, 0.0, 0.4);
            let pts: Vec<(f32, f32)> = (0..=24).map(|i| {
                let a = (i as f32 / 24.0 * 360.0).to_radians();
                (0.17 * a.cos(), 0.4 * a.sin())
            }).collect();
            d.line(&pts);
            d.line(&[(-0.4, 0.0), (0.4, 0.0)]);
        }
        Server => {
            d.rrect(-0.4, -0.36, 0.4, -0.04, 0.07);
            d.rrect(-0.4, 0.06, 0.4, 0.38, 0.07);
            d.dot(0.24, -0.2, 0.045);
            d.dot(0.24, 0.22, 0.045);
            d.line(&[(-0.26, -0.2), (-0.04, -0.2)]);
            d.line(&[(-0.26, 0.22), (-0.04, 0.22)]);
        }
        Cube => {
            d.closed(&[(0.0, -0.42), (0.38, -0.21), (0.38, 0.21), (0.0, 0.42), (-0.38, 0.21), (-0.38, -0.21)]);
            d.line(&[(-0.38, -0.21), (0.0, 0.0), (0.38, -0.21)]);
            d.line(&[(0.0, 0.0), (0.0, 0.42)]);
        }
        Film => {
            d.rrect(-0.4, -0.06, 0.4, 0.36, 0.06);
            d.closed(&[(-0.4, -0.14), (0.34, -0.36), (0.39, -0.2), (-0.35, 0.02)]);
            d.line(&[(-0.14, -0.21), (-0.04, -0.05)]);
            d.line(&[(0.12, -0.29), (0.22, -0.13)]);
        }
        Tv => {
            d.rrect(-0.42, -0.2, 0.42, 0.32, 0.08);
            d.line(&[(-0.16, -0.42), (0.0, -0.22), (0.16, -0.42)]);
            d.line(&[(-0.16, 0.4), (0.16, 0.4)]);
        }
        Music => {
            d.line(&[(-0.12, 0.24), (-0.12, -0.3)]);
            d.line(&[(0.32, 0.16), (0.32, -0.38)]);
            d.line(&[(-0.12, -0.3), (0.32, -0.38)]);
            d.line(&[(-0.12, -0.16), (0.32, -0.24)]);
            d.dot(-0.23, 0.25, 0.12);
            d.dot(0.21, 0.17, 0.12);
        }
        Download => {
            d.line(&[(0.0, -0.4), (0.0, 0.12)]);
            d.line(&[(-0.17, -0.05), (0.0, 0.12), (0.17, -0.05)]);
            d.line(&[(-0.38, 0.1), (-0.38, 0.36), (0.38, 0.36), (0.38, 0.1)]);
        }
        Shield => {
            d.closed(&[(0.0, -0.42), (0.35, -0.29), (0.32, 0.06), (0.0, 0.42), (-0.32, 0.06), (-0.35, -0.29)]);
            d.line(&[(-0.13, 0.0), (-0.03, 0.1), (0.15, -0.1)]);
        }
        Search => {
            d.circle(-0.07, -0.07, 0.27);
            d.line(&[(0.13, 0.13), (0.37, 0.37)]);
        }
        Sparkles => {
            d.fan(&star(-0.06, 0.06, 0.34, 0.09, 4, -90.0));
            d.fan(&star(0.28, -0.28, 0.14, 0.04, 4, -90.0));
        }
        Trash => {
            d.line(&[(-0.36, -0.24), (0.36, -0.24)]);
            d.line(&[(-0.1, -0.24), (-0.1, -0.36), (0.1, -0.36), (0.1, -0.24)]);
            d.line(&[(-0.27, -0.24), (-0.22, 0.38), (0.22, 0.38), (0.27, -0.24)]);
            d.line(&[(-0.07, -0.08), (-0.07, 0.22)]);
            d.line(&[(0.07, -0.08), (0.07, 0.22)]);
        }
        Cloud => {
            let mut pts = d.arc_pts(-0.22, 0.1, 0.16, 90.0, 270.0);
            pts.extend(d.arc_pts(0.0, -0.02, 0.24, 205.0, 335.0));
            pts.extend(d.arc_pts(0.23, 0.1, 0.16, 270.0, 450.0));
            d.closed(&pts);
        }
        Lock => {
            d.rrect(-0.3, -0.04, 0.3, 0.38, 0.07);
            d.arc(0.0, -0.04, 0.19, 180.0, 360.0);
            d.dot(0.0, 0.16, 0.05);
        }
        Home => {
            d.line(&[(-0.42, 0.02), (0.0, -0.38), (0.42, 0.02)]);
            d.line(&[(-0.3, -0.08), (-0.3, 0.38), (0.3, 0.38), (0.3, -0.08)]);
            d.line(&[(-0.08, 0.38), (-0.08, 0.14), (0.08, 0.14), (0.08, 0.38)]);
        }
        Check => d.line(&[(-0.32, 0.02), (-0.08, 0.26), (0.34, -0.24)]),
        Play => d.fan(&[(-0.2, -0.32), (0.34, 0.0), (-0.2, 0.32)]),
        Subtitles => {
            d.rrect(-0.42, -0.3, 0.42, 0.3, 0.09);
            d.line(&[(-0.26, 0.1), (0.0, 0.1)]);
            d.line(&[(0.09, 0.1), (0.26, 0.1)]);
            d.line(&[(-0.26, -0.06), (0.12, -0.06)]);
        }
        Language => {
            d.closed(&[(-0.4, -0.34), (0.4, -0.34), (0.4, 0.18), (0.0, 0.18), (-0.2, 0.38), (-0.2, 0.18), (-0.4, 0.18)]);
            d.line(&[(-0.16, 0.06), (0.0, -0.24), (0.16, 0.06)]);
            d.line(&[(-0.09, -0.04), (0.09, -0.04)]);
        }
        Sliders => {
            for (y, k) in [(-0.26f32, 0.16f32), (0.0, -0.16), (0.26, 0.06)] {
                d.line(&[(-0.4, y), (0.4, y)]);
                d.p.circle_filled(d.pt(k, y), 0.1 * s, Color32::from_rgb(30, 26, 52));
                d.circle(k, y, 0.1);
            }
        }
        Gear => {
            d.circle(0.0, 0.0, 0.25);
            d.circle(0.0, 0.0, 0.09);
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                d.line(&[(0.3 * a.cos(), 0.3 * a.sin()), (0.41 * a.cos(), 0.41 * a.sin())]);
            }
        }
        Info => {
            d.circle(0.0, 0.0, 0.42);
            d.dot(0.0, -0.2, 0.05);
            d.line(&[(0.0, -0.04), (0.0, 0.24)]);
        }
        ChevronLeft => d.line(&[(0.12, -0.3), (-0.14, 0.0), (0.12, 0.3)]),
        ChevronRight => d.line(&[(-0.12, -0.3), (0.14, 0.0), (-0.12, 0.3)]),
        ChevronDown => d.line(&[(-0.3, -0.12), (0.0, 0.14), (0.3, -0.12)]),
        ChevronUp => d.line(&[(-0.3, 0.12), (0.0, -0.14), (0.3, 0.12)]),
        Folder => d.closed(&[(-0.42, -0.28), (-0.12, -0.28), (-0.04, -0.17), (0.42, -0.17), (0.42, 0.32), (-0.42, 0.32)]),
        Person => {
            d.circle(0.0, -0.17, 0.17);
            d.arc(0.0, 0.42, 0.34, 200.0, 340.0);
        }
        Key => {
            d.circle(-0.2, -0.04, 0.17);
            d.line(&[(-0.03, -0.04), (0.4, -0.04)]);
            d.line(&[(0.26, -0.04), (0.26, 0.12)]);
            d.line(&[(0.38, -0.04), (0.38, 0.09)]);
        }
        Bolt => d.closed(&[(0.08, -0.42), (-0.26, 0.06), (-0.02, 0.06), (-0.08, 0.42), (0.26, -0.08), (0.02, -0.08)]),
        Heart => {
            let pts: Vec<(f32, f32)> = (0..48).map(|i| {
                let t = i as f32 / 48.0 * std::f32::consts::TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                (x / 40.0, -y / 40.0 + 0.04)
            }).collect();
            d.closed(&pts);
        }
        Clock => {
            d.circle(0.0, 0.0, 0.4);
            d.line(&[(0.0, -0.24), (0.0, 0.0), (0.16, 0.1)]);
        }
        Plus => {
            d.line(&[(-0.3, 0.0), (0.3, 0.0)]);
            d.line(&[(0.0, -0.3), (0.0, 0.3)]);
        }
        Minus => d.line(&[(-0.3, 0.0), (0.3, 0.0)]),
        Refresh => {
            d.arc(0.0, 0.0, 0.32, -50.0, 250.0);
            let a = (-50.0f32).to_radians();
            let (ex, ey) = (0.32 * a.cos(), 0.32 * a.sin());
            d.line(&[(ex - 0.16, ey - 0.03), (ex, ey), (ex + 0.02, ey + 0.16)]);
        }
        List => {
            for y in [-0.24f32, 0.0, 0.24] {
                d.dot(-0.34, y, 0.05);
                d.line(&[(-0.16, y), (0.4, y)]);
            }
        }
        Grid => {
            for (x, y) in [(-0.38f32, -0.38f32), (0.06, -0.38), (-0.38, 0.06), (0.06, 0.06)] {
                d.rrect(x, y, x + 0.32, y + 0.32, 0.07);
            }
        }
        Chart => {
            d.rrect(-0.38, 0.02, -0.16, 0.38, 0.04);
            d.rrect(-0.11, -0.22, 0.11, 0.38, 0.04);
            d.rrect(0.16, -0.4, 0.38, 0.38, 0.04);
        }
        Network => {
            d.line(&[(-0.28, 0.22), (0.0, -0.24), (0.28, 0.22), (-0.28, 0.22)]);
            for (x, y) in [(-0.28f32, 0.22f32), (0.28, 0.22), (0.0, -0.24)] {
                d.dot(x, y, 0.11);
            }
        }
        Inbox => {
            d.line(&[(-0.4, 0.02), (-0.26, -0.32), (0.26, -0.32), (0.4, 0.02)]);
            d.closed(&[(-0.4, 0.02), (-0.14, 0.02), (-0.08, 0.14), (0.08, 0.14), (0.14, 0.02), (0.4, 0.02), (0.4, 0.36), (-0.4, 0.36)]);
        }
        Archive => {
            d.rrect(-0.42, -0.34, 0.42, -0.12, 0.05);
            d.line(&[(-0.35, -0.12), (-0.35, 0.36), (0.35, 0.36), (0.35, -0.12)]);
            d.line(&[(-0.1, 0.04), (0.1, 0.04)]);
        }
        Stop => {
            d.p.rect_filled(Rect::from_min_max(d.pt(-0.26, -0.26), d.pt(0.26, 0.26)), CornerRadius::same((0.08 * s) as u8), col);
        }
        Power => {
            d.arc(0.0, 0.04, 0.33, -55.0, 235.0);
            d.line(&[(0.0, -0.42), (0.0, -0.04)]);
        }
        Eye => {
            let mut top = d.arc_pts(0.0, 0.5, 0.64, 220.0, 320.0);
            let bot = d.arc_pts(0.0, -0.5, 0.64, 40.0, 140.0);
            top.extend(bot);
            d.closed(&top);
            d.circle(0.0, 0.0, 0.12);
        }
        Copy => {
            d.rrect(-0.38, -0.2, 0.18, 0.38, 0.07);
            d.line(&[(-0.2, -0.28), (-0.2, -0.38), (0.38, -0.38), (0.38, 0.2), (0.26, 0.2)]);
        }
        External => {
            d.line(&[(0.06, -0.36), (0.36, -0.36), (0.36, -0.06)]);
            d.line(&[(0.34, -0.34), (-0.04, 0.04)]);
            d.line(&[(-0.06, -0.3), (-0.36, -0.3), (-0.36, 0.36), (0.3, 0.36), (0.3, 0.06)]);
        }
        Warning => {
            d.closed(&[(0.0, -0.4), (0.42, 0.34), (-0.42, 0.34)]);
            d.line(&[(0.0, -0.12), (0.0, 0.1)]);
            d.dot(0.0, 0.22, 0.045);
        }
        Xmark => {
            d.line(&[(-0.26, -0.26), (0.26, 0.26)]);
            d.line(&[(0.26, -0.26), (-0.26, 0.26)]);
        }
        Star => d.fan(&star(0.0, 0.04, 0.42, 0.18, 5, -90.0)),
        Arrows => {
            d.line(&[(-0.36, -0.14), (0.36, -0.14)]);
            d.line(&[(0.2, -0.3), (0.36, -0.14), (0.2, 0.02)]);
            d.line(&[(0.36, 0.16), (-0.36, 0.16)]);
            d.line(&[(-0.2, 0.0), (-0.36, 0.16), (-0.2, 0.32)]);
        }
    }
}

pub fn for_service(id: &str) -> Icon {
    match id {
        "gluetun" => Icon::Shield,
        "qbittorrent" | "deluge" | "transmission" => Icon::Download,
        "prowlarr" | "jackett" => Icon::Search,
        "flaresolverr" => Icon::Bolt,
        "sonarr" => Icon::Tv,
        "radarr" => Icon::Film,
        "lidarr" => Icon::Music,
        "plex" | "jellyfin" | "emby" => Icon::Play,
        "maintainerr" => Icon::Trash,
        "bazarr" => Icon::Subtitles,
        "jellyseerr" | "overseerr" | "ombi" => Icon::Inbox,
        "tautulli" => Icon::Chart,
        "homepage" => Icon::Grid,
        "portainer" => Icon::Cube,
        "dozzle" => Icon::List,
        "unpackerr" => Icon::Archive,
        "recyclarr" => Icon::Sliders,
        "cloudflared" => Icon::Cloud,
        "tailscale" => Icon::Network,
        _ => Icon::Cube,
    }
}

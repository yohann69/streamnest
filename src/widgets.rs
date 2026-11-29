//! UI components: flat tiles, grouped lists, sheets, inputs and buttons. Logos are used whenever we have one.

use crate::icons::{self, Icon};
use crate::logos;
use crate::theme::*;
use eframe::egui::{self, Align2, Color32, CornerRadius, Id, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

// ---------------------------------------------------------------------------------------------
// Leading visual: a brand logo, or a colored icon badge
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum Lead {
    Icon(Icon, Color32),
    /// Logo id (see `logos`), with an icon fallback when no logo exists.
    Logo(&'static str, Icon, Color32),
}

impl From<(Icon, Color32)> for Lead {
    fn from(v: (Icon, Color32)) -> Lead {
        Lead::Icon(v.0, v.1)
    }
}

impl Lead {
    pub fn color(&self) -> Color32 {
        match self {
            Lead::Icon(_, c) | Lead::Logo(_, _, c) => *c,
        }
    }
}

pub fn paint_lead(p: &egui::Painter, rect: Rect, lead: Lead) {
    match lead {
        Lead::Logo(id, icon, color) => {
            if !logos::paint(p, id, rect) {
                badge(p, rect, icon, color);
            }
        }
        Lead::Icon(icon, color) => badge(p, rect, icon, color),
    }
}

/// Colored rounded square with a white glyph.
pub fn badge(p: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let r = rect.width() * 0.26;
    gradient_rounded(p, rect, r, lighten(color, 0.08), darken(color, 0.12), Vec2::new(0.2, 1.0));
    icons::paint(p, icon, rect.shrink(rect.width() * 0.25), Color32::WHITE);
}

/// Big centered illustration for screen headers.
pub fn hero(p: &egui::Painter, center: Pos2, size: f32, lead: Lead) {
    glow(p, center, size * 1.25, alpha(lead.color(), 0.30));
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    match lead {
        Lead::Logo(id, icon, color) => {
            if !logos::paint(p, id, rect) {
                hero_badge(p, rect, icon, color);
            }
        }
        Lead::Icon(icon, color) => hero_badge(p, rect, icon, color),
    }
}

fn hero_badge(p: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let r = rect.width() * 0.28;
    gradient_rounded(p, rect, r, lighten(color, 0.15), darken(partner(color), 0.05), Vec2::new(0.4, 1.0));
    icons::paint(p, icon, rect.shrink(rect.width() * 0.26), Color32::WHITE);
}

// ---------------------------------------------------------------------------------------------
// Sheets (details on demand)
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
pub struct Sheet {
    pub title: String,
    pub lead: Lead,
    pub body: Vec<String>,
    pub steps: Vec<String>,
    pub links: Vec<(String, String)>,
    pub code: Option<String>,
}

impl Sheet {
    pub fn new(title: &str, icon: Icon, accent: Color32) -> Sheet {
        Sheet { title: title.into(), lead: Lead::Icon(icon, accent), body: vec![], steps: vec![], links: vec![], code: None }
    }
    pub fn logo(mut self, id: &'static str) -> Sheet {
        if let Lead::Icon(i, c) = self.lead {
            self.lead = Lead::Logo(id, i, c);
        }
        self
    }
    pub fn text(mut self, t: &str) -> Sheet {
        self.body.push(t.into());
        self
    }
    pub fn steps(mut self, s: &[&str]) -> Sheet {
        self.steps = s.iter().map(|x| x.to_string()).collect();
        self
    }
    pub fn link(mut self, label: &str, url: &str) -> Sheet {
        self.links.push((label.into(), url.into()));
        self
    }
    pub fn code(mut self, c: &str) -> Sheet {
        self.code = Some(c.into());
        self
    }
}

fn sheet_id() -> Id {
    Id::new("streamnest-sheet")
}

pub fn open_sheet(ctx: &egui::Context, s: Sheet) {
    ctx.data_mut(|d| d.insert_temp(sheet_id(), Some(s)));
}

/// Small ⓘ button that opens a sheet.
pub fn info(ui: &mut Ui, make: impl FnOnce() -> Sheet) {
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    icons::paint(ui.painter(), Icon::Info, r.shrink(3.0), mix(TEXT_FAINT, TEXT, h));
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Learn more").clicked() {
        open_sheet(ui.ctx(), make());
    }
}

pub fn sheet_overlay(ctx: &egui::Context) {
    let Some(sheet) = ctx.data(|d| d.get_temp::<Option<Sheet>>(sheet_id())).flatten() else { return };
    let screen = ctx.screen_rect();
    let mut close = false;
    egui::Area::new(Id::new("sheet-dim")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let r = ui.allocate_rect(screen, Sense::click());
        ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(140));
        if r.clicked() {
            close = true;
        }
    });
    let w = 500.0f32.min(screen.width() - 80.0);
    egui::Area::new(Id::new("sheet-panel")).order(egui::Order::Tooltip).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
        ui.set_width(w);
        let where_ = ui.painter().add(Shape::Noop);
        let inner = egui::Frame::new().inner_margin(egui::Margin::same(24)).show(ui, |ui| {
            ui.set_width(w - 48.0);
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                paint_lead(ui.painter(), r, sheet.lead);
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&sheet.title).font(bold(18.0)).color(TEXT));
            });
            ui.add_space(6.0);
            let max_h = (screen.height() - 240.0).max(200.0);
            egui::ScrollArea::vertical().max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                for b in &sheet.body {
                    ui.add(egui::Label::new(egui::RichText::new(b).font(regular(14.0)).color(TEXT_DIM)).wrap());
                    ui.add_space(2.0);
                }
                for (i, s) in sheet.steps.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 10.0, sheet.lead.color());
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, (i + 1).to_string(), medium(11.5), Color32::WHITE);
                        ui.add(egui::Label::new(egui::RichText::new(s).font(regular(14.0)).color(TEXT)).wrap());
                    });
                }
                if let Some(c) = &sheet.code {
                    ui.add_space(2.0);
                    code_block(ui, "sheet-code", c, 220.0);
                    ui.horizontal(|ui| copy_button(ui, "Copy", c));
                }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                for (label, url) in &sheet.links {
                    if secondary(ui, &format!("{label}  ↗")).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary(ui, "Done", sheet.lead.color(), true).clicked() {
                        close = true;
                    }
                });
            });
        });
        let rect = inner.response.rect;
        ui.painter().set(
            where_,
            Shape::Vec(vec![
                Shape::rect_filled(rect, CornerRadius::same(16), Color32::from_rgb(30, 29, 40)),
                Shape::rect_stroke(rect, CornerRadius::same(16), Stroke::new(1.0_f32, white(22)), StrokeKind::Inside),
            ]),
        );
    });
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    }
    if close {
        ctx.data_mut(|d| d.insert_temp::<Option<Sheet>>(sheet_id(), None));
    }
}

// ---------------------------------------------------------------------------------------------
// Tiles
// ---------------------------------------------------------------------------------------------

pub fn grid(ui: &mut Ui, n: usize, min_w: f32, h: f32, mut f: impl FnMut(&mut Ui, usize, Vec2)) {
    let gap = 12.0;
    let avail = ui.available_width();
    let cols = (((avail + gap) / (min_w + gap)).floor() as usize).clamp(1, n.max(1));
    let w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let idx: Vec<usize> = (0..n).collect();
    for row in idx.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &i in row {
                f(ui, i, Vec2::new(w, h));
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}

fn check_badge(p: &egui::Painter, c: Pos2, color: Color32, t: f32) {
    if t > 0.01 {
        p.circle_filled(c, 10.0 * ease_out_back(t), color);
        icons::paint(p, Icon::Check, Rect::from_center_size(c, Vec2::splat(11.0 * t)), Color32::WHITE);
    } else {
        p.circle_stroke(c, 9.0, Stroke::new(1.5_f32, white(46)));
    }
}

/// Selectable tile, content centered: logo/icon, title, one short line, optional tag.
#[allow(clippy::too_many_arguments)]
pub fn tile(ui: &mut Ui, selected: bool, lead: Lead, title: &str, sub: &str, tag: Option<&str>, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let ctx = ui.ctx().clone();
    let hover = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let sel = ctx.animate_bool_with_time(resp.id.with("s"), selected, 0.18);
    let color = lead.color();
    let p = ui.painter();
    surface(p, rect, 14.0, if selected { Some(color) } else { None }, hover);
    check_badge(p, Pos2::new(rect.max.x - 20.0, rect.min.y + 20.0), color, sel);
    let icon = 46.0;
    let tg = p.layout(title.to_string(), bold(15.0), TEXT, rect.width() - 28.0);
    let mut job = egui::text::LayoutJob::simple(sub.to_string(), regular(12.5), TEXT_DIM, rect.width() - 32.0);
    job.halign = egui::Align::Center;
    let sg = p.fonts(|f| f.layout_job(job));
    let tag_h = if tag.is_some() { 26.0 } else { 0.0 };
    let total = icon + 12.0 + tg.size().y + 4.0 + sg.size().y + tag_h;
    let mut y = rect.center().y - total / 2.0 + 4.0;
    paint_lead(p, Rect::from_center_size(Pos2::new(rect.center().x, y + icon / 2.0), Vec2::splat(icon)), lead);
    y += icon + 12.0;
    let th = tg.size().y;
    p.galley(Pos2::new(rect.center().x - tg.size().x / 2.0, y), tg, TEXT);
    y += th + 4.0;
    let sh = sg.size().y;
    p.galley(Pos2::new(rect.center().x, y), sg, TEXT_DIM);
    if let Some(t) = tag {
        let g = p.layout_no_wrap(t.to_string(), medium(11.0), lighten(color, 0.45));
        let tr = Rect::from_center_size(Pos2::new(rect.center().x, y + sh + 16.0), g.size() + Vec2::new(16.0, 6.0));
        p.rect_filled(tr, CornerRadius::same(9), alpha(color, 0.18));
        p.galley(tr.min + Vec2::new(8.0, 3.0), g, lighten(color, 0.45));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Compact selectable tile: logo + name in a row (provider pickers, extras).
pub fn mini_tile(ui: &mut Ui, selected: bool, lead: Lead, title: &str, sub: &str, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let sel = ui.ctx().animate_bool_with_time(resp.id.with("s"), selected, 0.18);
    let p = ui.painter();
    surface(p, rect, 12.0, if selected { Some(lead.color()) } else { None }, hover);
    let s = (rect.height() - 22.0).min(34.0);
    let lr = Rect::from_min_size(Pos2::new(rect.min.x + 12.0, rect.center().y - s / 2.0), Vec2::splat(s));
    paint_lead(p, lr, lead);
    let x = lr.max.x + 10.0;
    let w = rect.max.x - x - 34.0;
    let tg = p.layout(title.to_string(), medium(13.5), TEXT, w);
    let sg = (!sub.is_empty()).then(|| p.layout(sub.to_string(), regular(11.5), TEXT_DIM, w));
    let total = tg.size().y + sg.as_ref().map(|g| g.size().y + 1.0).unwrap_or(0.0);
    let y0 = rect.center().y - total / 2.0;
    let th = tg.size().y;
    p.galley(Pos2::new(x, y0), tg, TEXT);
    if let Some(g) = sg {
        p.galley(Pos2::new(x, y0 + th + 1.0), g, TEXT_DIM);
    }
    if sel > 0.01 {
        check_badge(p, Pos2::new(rect.max.x - 18.0, rect.center().y), lead.color(), sel);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------------------------------------
// Grouped lists
// ---------------------------------------------------------------------------------------------

pub struct Group<'a> {
    pub ui: &'a mut Ui,
    n: usize,
}

pub fn group<R>(ui: &mut Ui, f: impl FnOnce(&mut Group) -> R) -> R {
    let where_ = ui.painter().add(Shape::Noop);
    let w = ui.available_width();
    let mut out = None;
    let resp = ui
        .scope(|ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut g = Group { ui, n: 0 };
            out = Some(f(&mut g));
        })
        .response;
    ui.painter().set(where_, Shape::Vec(surface_shapes(resp.rect, 12.0, None, 0.0)));
    ui.add_space(4.0);
    out.unwrap()
}

impl Group<'_> {
    fn sep(&mut self) {
        if self.n > 0 {
            let (r, _) = self.ui.allocate_exact_size(Vec2::new(self.ui.available_width(), 1.0), Sense::hover());
            self.ui.painter().line_segment([Pos2::new(r.min.x + 14.0, r.center().y), Pos2::new(r.max.x - 14.0, r.center().y)], Stroke::new(1.0_f32, white(14)));
        }
        self.n += 1;
    }

    pub fn row<R>(&mut self, lead: Option<Lead>, title: &str, sub: &str, right: impl FnOnce(&mut Ui) -> R) -> (Response, R) {
        self.sep();
        let w = self.ui.available_width();
        let mut out = None;
        let h = if sub.is_empty() { 50.0 } else { 56.0 };
        let resp = self
            .ui
            .allocate_ui_with_layout(Vec2::new(w, h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_min_size(Vec2::new(w, h));
                ui.add_space(14.0);
                if let Some(l) = lead {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    paint_lead(ui.painter(), r, l);
                    ui.add_space(4.0);
                }
                let text_w = (w * 0.52).max(170.0);
                let (tr, _) = ui.allocate_exact_size(Vec2::new(text_w, h), Sense::hover());
                let p = ui.painter();
                let tg = p.layout(title.to_string(), medium(14.0), TEXT, text_w);
                let sg = (!sub.is_empty()).then(|| p.layout(sub.to_string(), regular(12.0), TEXT_DIM, text_w));
                let total = tg.size().y + sg.as_ref().map(|g| g.size().y + 2.0).unwrap_or(0.0);
                let y0 = tr.center().y - total / 2.0;
                let th = tg.size().y;
                p.galley(Pos2::new(tr.min.x, y0), tg, TEXT);
                if let Some(g) = sg {
                    p.galley(Pos2::new(tr.min.x, y0 + th + 2.0), g, TEXT_DIM);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(14.0);
                    out = Some(right(ui));
                });
            })
            .response;
        (resp, out.unwrap())
    }

    pub fn toggle(&mut self, lead: impl Into<Lead>, title: &str, sub: &str, on: &mut bool, info_sheet: Option<Sheet>) -> bool {
        let lead = lead.into();
        let color = lead.color();
        let mut changed = false;
        self.row(Some(lead), title, sub, |ui| {
            if switch(ui, on, color).changed() {
                changed = true;
            }
            if let Some(s) = info_sheet {
                ui.add_space(4.0);
                info(ui, move || s);
            }
        });
        changed
    }

    pub fn input(&mut self, title: &str, value: &mut String, placeholder: &str, secret: bool) -> Response {
        let mut r = None;
        self.row(None, title, "", |ui| {
            let w = (ui.available_width() - 4.0).clamp(160.0, 400.0);
            r = Some(text_input(ui, value, placeholder, secret, w));
        });
        r.unwrap()
    }

    pub fn link(&mut self, lead: impl Into<Lead>, title: &str, value: &str) -> Response {
        let (resp, _) = self.row(Some(lead.into()), title, "", |ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
            icons::paint(ui.painter(), Icon::ChevronRight, r, TEXT_FAINT);
            ui.add(egui::Label::new(egui::RichText::new(value).font(regular(13.5)).color(TEXT_DIM)).truncate());
        });
        let click = self.ui.interact(resp.rect, resp.id.with("link"), Sense::click());
        if click.hovered() {
            self.ui.painter().rect_filled(resp.rect.shrink2(Vec2::new(3.0, 2.0)), 10.0, white(7));
        }
        click.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    pub fn custom<R>(&mut self, f: impl FnOnce(&mut Ui) -> R) -> R {
        self.sep();
        let mut out = None;
        egui::Frame::new().inner_margin(egui::Margin::symmetric(14, 12)).show(self.ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            out = Some(f(ui));
        });
        out.unwrap()
    }
}

// ---------------------------------------------------------------------------------------------
// Controls
// ---------------------------------------------------------------------------------------------

pub fn switch(ui: &mut Ui, on: &mut bool, color: Color32) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(40.0, 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id.with("sw"), *on, 0.16);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), mix(white(34), color, t));
    let x = egui::lerp(rect.min.x + 12.0..=rect.max.x - 12.0, t);
    p.circle_filled(Pos2::new(x, rect.center().y), 9.5, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn text_input(ui: &mut Ui, value: &mut String, placeholder: &str, secret: bool, width: f32) -> Response {
    let id = ui.id().with(("show", placeholder));
    let mut show: bool = ui.data(|d| d.get_temp(id).unwrap_or(false));
    let where_ = ui.painter().add(Shape::Noop);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 34.0), Sense::hover());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let eye_w = if secret { 26.0 } else { 0.0 };
    let te = egui::TextEdit::singleline(value)
        .frame(false)
        .hint_text(egui::RichText::new(placeholder).color(TEXT_FAINT))
        .password(secret && !show)
        .desired_width(rect.width() - 22.0 - eye_w)
        .font(regular(14.0))
        .text_color(TEXT);
    let resp = child.add(te);
    if secret {
        let (er, eresp) = child.allocate_exact_size(Vec2::splat(20.0), Sense::click());
        icons::paint(child.painter(), if show { Icon::Xmark } else { Icon::Eye }, er.shrink(3.0), if eresp.hovered() { TEXT } else { TEXT_FAINT });
        if eresp.on_hover_text(if show { "Hide" } else { "Show" }).clicked() {
            show = !show;
            ui.data_mut(|d| d.insert_temp(id, show));
        }
    }
    let focus = ui.ctx().animate_bool_with_time(resp.id.with("f"), resp.has_focus(), 0.15);
    ui.painter().set(
        where_,
        Shape::Vec(vec![
            Shape::rect_filled(rect, CornerRadius::same(8), Color32::from_black_alpha(70)),
            Shape::rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, mix(white(22), white(110), focus)), StrokeKind::Inside),
        ]),
    );
    resp
}

pub fn primary(ui: &mut Ui, text: &str, color: Color32, enabled: bool) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), bold(14.5), Color32::WHITE);
    let size = Vec2::new((g.size().x + 48.0).max(140.0), 42.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.12);
    let p = ui.painter();
    if enabled {
        gradient_rounded(p, rect, 21.0, lighten(color, 0.06 + 0.08 * hover), darken(color, 0.06), Vec2::new(0.0, 1.0));
    } else {
        p.rect_filled(rect, CornerRadius::same(21), white(14));
    }
    p.galley(rect.center() - g.size() / 2.0, g, if enabled { Color32::WHITE } else { TEXT_FAINT });
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn secondary(ui: &mut Ui, text: &str) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), medium(13.5), TEXT);
    let size = Vec2::new(g.size().x + 30.0, 34.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    ui.painter().rect_filled(rect, CornerRadius::same(17), white((16.0 + 12.0 * hover) as u8));
    ui.painter().galley(rect.center() - g.size() / 2.0, g, TEXT);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary_icon(ui: &mut Ui, text: &str, icon: Icon) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_string(), medium(13.5), TEXT);
    let size = Vec2::new(g.size().x + 50.0, 34.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    ui.painter().rect_filled(rect, CornerRadius::same(17), white((16.0 + 12.0 * hover) as u8));
    icons::paint(ui.painter(), icon, Rect::from_center_size(Pos2::new(rect.min.x + 20.0, rect.center().y), Vec2::splat(14.0)), TEXT);
    ui.painter().galley(Pos2::new(rect.min.x + 34.0, rect.center().y - g.size().y / 2.0), g, TEXT);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    ui.painter().circle_filled(rect.center(), 15.0, white((14.0 + 14.0 * hover) as u8));
    icons::paint(ui.painter(), icon, rect.shrink(9.0), mix(TEXT_DIM, TEXT, hover));
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn text_button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let resp = ui.add(egui::Label::new(egui::RichText::new(text).font(medium(13.5)).color(color)).sense(Sense::click()));
    if resp.hovered() {
        let r = resp.rect;
        ui.painter().line_segment([Pos2::new(r.min.x, r.max.y + 1.0), Pos2::new(r.max.x, r.max.y + 1.0)], Stroke::new(1.0_f32, alpha(color, 0.6)));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn disclosure(ui: &mut Ui, label: &str) -> bool {
    let id = ui.id().with(("disc", label));
    let mut open: bool = ui.data(|d| d.get_temp(id).unwrap_or(false));
    let resp = ui
        .horizontal(|ui| {
            ui.add_space(2.0);
            let r = ui.add(egui::Label::new(egui::RichText::new(label).font(medium(13.5)).color(TEXT_DIM)).sense(Sense::click()));
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
            icons::paint(ui.painter(), if open { Icon::ChevronDown } else { Icon::ChevronRight }, ir, TEXT_DIM);
            r
        })
        .inner;
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    open
}

pub fn segmented(ui: &mut Ui, options: &[&str], selected: &mut usize) -> bool {
    let mut changed = false;
    let galleys: Vec<_> = options.iter().map(|o| ui.painter().layout_no_wrap(o.to_string(), medium(13.0), TEXT)).collect();
    let w: f32 = galleys.iter().map(|g| g.size().x + 28.0).sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(9), Color32::from_black_alpha(80));
    ui.painter().rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0_f32, white(16)), StrokeKind::Inside);
    let mut x = rect.min.x + 3.0;
    let mut rects = vec![];
    for g in &galleys {
        let r = Rect::from_min_size(Pos2::new(x, rect.min.y + 3.0), Vec2::new(g.size().x + 28.0, 28.0));
        rects.push(r);
        x += r.width();
    }
    let target = rects.get(*selected).copied().unwrap_or(rects[0]);
    let id = ui.id().with(("seg", options.join("|")));
    let sx = ui.ctx().animate_value_with_time(id.with("x"), target.min.x, 0.16);
    let sw = ui.ctx().animate_value_with_time(id.with("w"), target.width(), 0.16);
    ui.painter().rect_filled(Rect::from_min_size(Pos2::new(sx, target.min.y), Vec2::new(sw, 28.0)), CornerRadius::same(7), white(34));
    for (i, (g, r)) in galleys.into_iter().zip(rects).enumerate() {
        let resp = ui.interact(r, id.with(i), Sense::click());
        if resp.clicked() && *selected != i {
            *selected = i;
            changed = true;
        }
        ui.painter().galley(r.center() - g.size() / 2.0, g, if *selected == i { TEXT } else { TEXT_DIM });
    }
    changed
}

pub fn chip(ui: &mut Ui, label: &str, on: bool, color: Color32) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), medium(13.0), TEXT);
    let (rect, resp) = ui.allocate_exact_size(g.size() + Vec2::new(26.0, 14.0), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let p = ui.painter();
    let cr = CornerRadius::same((rect.height() / 2.0) as u8);
    if on {
        p.rect_filled(rect, cr, color);
        p.galley(rect.center() - g.size() / 2.0, g, Color32::WHITE);
    } else {
        p.rect_filled(rect, cr, white((12.0 + 10.0 * hover) as u8));
        p.galley(rect.center() - g.size() / 2.0, g, TEXT_DIM);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn stepper(ui: &mut Ui, value: &mut u32, min: u32, max: u32, step: u32, suffix: &str) -> bool {
    let mut changed = false;
    ui.spacing_mut().item_spacing.x = 4.0;
    if icon_button(ui, Icon::Plus, "More").clicked() && *value < max {
        *value = (*value + step).min(max);
        changed = true;
    }
    let g = ui.painter().layout_no_wrap(format!("{} {suffix}", value), medium(13.5), TEXT);
    let (r, _) = ui.allocate_exact_size(Vec2::new(g.size().x.max(56.0), 28.0), Sense::hover());
    ui.painter().galley(r.center() - g.size() / 2.0, g, TEXT);
    if icon_button(ui, Icon::Minus, "Less").clicked() && *value > min {
        *value = value.saturating_sub(step).max(min);
        changed = true;
    }
    changed
}

pub fn spinner(ui: &Ui, center: Pos2, r: f32, color: Color32) {
    let t = ui.input(|i| i.time) as f32;
    ring(ui.painter(), center, r, 2.5, t * 5.0, 0.28, alpha(color, 0.15), color);
    ui.ctx().request_repaint();
}

pub fn status_dot(ui: &mut Ui, color: Color32, pulse: bool) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
    let c = r.center();
    if pulse {
        let t = (ui.input(|i| i.time) as f32 * 1.2).fract();
        ui.painter().circle_filled(c, 3.5 + 5.0 * t, alpha(color, 0.35 * (1.0 - t)));
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
    }
    ui.painter().circle_filled(c, 4.0, color);
}

pub fn hint(ui: &mut Ui, icon: Icon, color: Color32, text: &str) {
    ui.horizontal_top(|ui| {
        ui.add_space(2.0);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
        icons::paint(ui.painter(), icon, r.shrink(1.5), color);
        ui.add(egui::Label::new(egui::RichText::new(text).font(regular(13.0)).color(TEXT_DIM)).wrap());
    });
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(title).font(medium(12.5)).color(TEXT_FAINT));
    });
    ui.add_space(-2.0);
}

pub fn copy_button(ui: &mut Ui, label: &str, text: &str) {
    let id = ui.id().with(("copy", label, text.len()));
    let now = ui.input(|i| i.time);
    let t: f64 = ui.data(|d| d.get_temp(id).unwrap_or(-10.0));
    let copied = now - t < 1.5;
    if secondary_icon(ui, if copied { "Copied" } else { label }, if copied { Icon::Check } else { Icon::Copy }).clicked() {
        ui.ctx().copy_text(text.to_string());
        ui.data_mut(|d| d.insert_temp(id, now));
    }
    if copied {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    }
}

pub fn code_block(ui: &mut Ui, id: &str, text: &str, max_h: f32) {
    egui::Frame::new()
        .fill(Color32::from_rgb(12, 11, 18))
        .stroke(Stroke::new(1.0_f32, white(14)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::both().id_salt(id).max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::Label::new(egui::RichText::new(text).font(mono(12.0)).color(TEXT_DIM)).extend());
            });
        });
}

use crate::app::State;
use crate::deploy::Status;
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::widgets::{self, Lead};
use eframe::egui::{self, Align2, Pos2, Rect, Vec2};

pub enum Action {
    Dashboard,
    Back,
    Retry,
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) -> Option<Action> {
    let mut action = None;
    let d = st.deploy.lock().unwrap();
    let progress = d.progress();
    let finished = d.finished;
    let failed = d.failed;
    let warn = d.steps.iter().any(|s| s.status == Status::Warn);
    let steps = d.steps.clone();
    let logs = d.logs.clone();
    let results = d.results.clone();
    let elapsed = match (d.started, d.ended) {
        (Some(s), Some(e)) => e.duration_since(s).as_secs(),
        (Some(s), None) => s.elapsed().as_secs(),
        _ => 0,
    };
    let current = d.current().map(|s| s.title.clone());
    let done_n = steps.iter().filter(|s| matches!(s.status, Status::Ok | Status::Warn | Status::Fail)).count();
    drop(d);
    if !finished {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(40));
    }

    let full = ui.max_rect();
    let p = ui.painter().clone();
    let center = Pos2::new(full.center().x, full.min.y + full.height() * 0.32);
    let shown = ui.ctx().animate_value_with_time(ui.id().with("prog"), progress, 0.6);
    let (c1, c2) = if failed { (RED, ORANGE) } else if finished { (GREEN, TEAL) } else { (PINK, INDIGO) };
    glow(&p, center, 220.0, alpha(c1, 0.22));
    p.circle_stroke(center, 92.0, egui::Stroke::new(10.0_f32, white(16)));
    ring(&p, center, 92.0, 10.0, -std::f32::consts::FRAC_PI_2, shown.max(0.004), c1, c2);
    if finished && !failed {
        icons::paint(&p, Icon::Check, Rect::from_center_size(center, Vec2::splat(60.0)), egui::Color32::WHITE);
    } else if failed {
        icons::paint(&p, Icon::Warning, Rect::from_center_size(center, Vec2::splat(54.0)), egui::Color32::WHITE);
    } else {
        p.text(center - Vec2::new(0.0, 4.0), Align2::CENTER_CENTER, format!("{}%", (shown * 100.0).round() as i32), bold(38.0), TEXT);
        p.text(center + Vec2::new(0.0, 28.0), Align2::CENTER_CENTER, format!("{}:{:02}", elapsed / 60, elapsed % 60), regular(13.0), TEXT_DIM);
    }

    let title = if failed {
        "Something needs your attention"
    } else if finished && warn {
        "Installed, with a few things to check"
    } else if finished {
        "Your streaming service is ready"
    } else {
        "Setting everything up"
    };
    let sub = if let Some(ct) = &current {
        format!("{ct}…  {done_n}/{}", steps.len())
    } else if failed {
        steps.iter().find(|s| s.status == Status::Fail).map(|s| s.detail.clone()).unwrap_or_default()
    } else if finished {
        format!("Done in {}:{:02}.", elapsed / 60, elapsed % 60)
    } else {
        String::new()
    };
    let below = Rect::from_min_max(Pos2::new(full.min.x, center.y + 124.0), full.max);
    let mut lui = ui.new_child(egui::UiBuilder::new().max_rect(below).layout(egui::Layout::top_down(egui::Align::Center)));
    lui.label(egui::RichText::new(title).font(bold(24.0)).color(TEXT));
    lui.add(egui::Label::new(egui::RichText::new(sub).font(regular(14.5)).color(TEXT_DIM)).wrap());
    lui.add_space(16.0);
    if finished {
        if failed {
            lui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 260.0) / 2.0);
                if widgets::secondary(ui, "Back to review").clicked() {
                    action = Some(Action::Back);
                }
                if widgets::primary(ui, "Try again", ORANGE, true).clicked() {
                    action = Some(Action::Retry);
                }
            });
        } else if widgets::primary(&mut lui, "Open Mission control", GREEN, true).clicked() {
            action = Some(Action::Dashboard);
        }
        lui.add_space(8.0);
    }

    let w = 560.0f32.min(below.width() - 40.0);
    let det_rect = Rect::from_min_max(Pos2::new(full.center().x - w / 2.0, lui.min_rect().max.y + 4.0), Pos2::new(full.center().x + w / 2.0, full.max.y));
    let mut dui = ui.new_child(egui::UiBuilder::new().max_rect(det_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    let open = st.show_logs || failed || (finished && warn);
    dui.vertical_centered(|ui| {
        if widgets::text_button(ui, if open { "Hide details" } else { "Show details" }, TEXT_DIM).clicked() {
            st.show_logs = !open;
        }
    });
    if open {
        egui::ScrollArea::vertical().id_salt("install-details").auto_shrink([false, false]).show(&mut dui, |ui| {
            widgets::group(ui, |g| {
                for s in &steps {
                    let (col, icon) = match s.status {
                        Status::Ok => (GREEN, Icon::Check),
                        Status::Warn => (ORANGE, Icon::Warning),
                        Status::Fail => (RED, Icon::Xmark),
                        Status::Running => (PINK, Icon::Clock),
                        Status::Pending => (GREY, Icon::Clock),
                    };
                    g.row(Some(Lead::Icon(icon, col)), &s.title, &crate::util::truncate(&s.detail, 120), |_| {});
                }
            });
            if !results.indexers.is_empty() {
                widgets::group(ui, |g| {
                    for (name, ok, msg) in &results.indexers {
                        g.row(Some(Lead::Icon(if *ok { Icon::Check } else { Icon::Warning }, if *ok { GREEN } else { ORANGE })), name, msg, |_| {});
                    }
                });
            }
            let text = logs.iter().rev().take(400).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
            ui.horizontal(|ui| widgets::copy_button(ui, "Copy full log", &text));
        });
    }
    action
}

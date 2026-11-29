use crate::app::State;
use crate::catalog::{service, MediaKind, CLEANUP_PRESETS};
use crate::icons::Icon;
use crate::model::CleanupRule;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let col = service("maintainerr").color;
    let c = &mut st.cfg;
    widgets::group(ui, |g| {
        g.toggle(Lead::Logo("maintainerr", Icon::Trash, col), "Maintainerr", "Frees space automatically", &mut c.maintainerr, Some(
            Sheet::new("Maintainerr", Icon::Trash, col).logo("maintainerr").text("Removes movies and seasons based on your rules, with a 'Leaving soon' row first. Music is never touched."),
        ));
    });
    if !c.maintainerr {
        return;
    }
    ui.add_space(6.0);
    let movies = c.use_radarr();
    let shows = c.use_sonarr();
    for p in CLEANUP_PRESETS {
        if !c.cleanup.iter().any(|r| r.id == p.id) {
            c.cleanup.push(CleanupRule { id: p.id.into(), enabled: p.default_on, days: p.default_days });
        }
    }
    widgets::group(ui, |g| {
        for p in CLEANUP_PRESETS {
            if (p.kind == MediaKind::Movies && !movies) || (p.kind == MediaKind::Shows && !shows) {
                continue;
            }
            let r = c.cleanup.iter_mut().find(|r| r.id == p.id).unwrap();
            let (rc, icon) = match p.kind {
                MediaKind::Movies => (rgb(0xF59E0B), Icon::Film),
                MediaKind::Shows => (rgb(0x22B8F0), Icon::Tv),
                MediaKind::Any => (col, if p.id == "keep_favorites" { Icon::Heart } else { Icon::Clock }),
            };
            let sub = match p.id {
                "movies_watched" => "Days after watching",
                "movies_stale" => "If unwatched after",
                "shows_watched" => "After the last episode",
                "shows_ended" => "If nobody watched for",
                "leaving_soon" => "Notice before removal",
                _ => "Never removed",
            };
            g.row(Some(Lead::Icon(icon, rc)), p.title, sub, |ui| {
                widgets::switch(ui, &mut r.enabled, rc);
                if r.enabled && p.has_days {
                    ui.add_space(8.0);
                    let step = if r.days >= 30 { 10 } else { 1 };
                    widgets::stepper(ui, &mut r.days, 1, 365, step, "days");
                }
            });
        }
    });
}

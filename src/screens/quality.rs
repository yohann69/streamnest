use crate::app::State;
use crate::catalog::QUALITIES;
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let p = &mut st.cfg.prefs;
    let colors = [TEAL, rgb(0x4F7CFF), rgb(0xF59E0B)];
    let mut pick = None;
    widgets::grid(ui, 3, 180.0, 160.0, |ui, i, size| {
        let (id, label, _, desc) = QUALITIES[i];
        let icon = match id {
            "space" => Icon::Archive,
            "balanced" => Icon::Tv,
            _ => Icon::Sparkles,
        };
        let short = desc.split(" · ").collect::<Vec<_>>().join("\n");
        if widgets::tile(ui, p.quality == id, Lead::Icon(icon, colors[i]), label, &short, if id == "balanced" { Some("Recommended") } else { None }, size).clicked() {
            pick = Some(id);
        }
    });
    if let Some(id) = pick {
        p.quality = id.to_string();
    }
    widgets::group(ui, |g| {
        g.toggle(Lead::Icon(Icon::Refresh, rgb(0xF59E0B)), "Upgrade over time", "Replace a file when a better one appears", &mut p.upgrades, Some(
            Sheet::new("Upgrades", Icon::Refresh, rgb(0xF59E0B)).text("StreamNest creates a profile named 'StreamNest' in Sonarr and Radarr with these settings. Pick it when you add a title."),
        ));
    });
}

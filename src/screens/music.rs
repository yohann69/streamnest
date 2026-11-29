use crate::app::State;
use crate::catalog::{service, MUSIC_QUALITIES};
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    let s = service("lidarr");
    widgets::group(ui, |g| {
        g.toggle(Lead::Logo("lidarr", Icon::Music, s.color), "Lidarr", "Follows your artists", &mut c.lidarr, Some(
            Sheet::new("Lidarr", Icon::Music, s.color).logo("lidarr").text("Add the artists you love. New and missing albums are downloaded and filed with clean tags and cover art."),
        ));
    });
    if !c.lidarr {
        return;
    }
    ui.add_space(6.0);
    let colors = [GREEN, TEAL, GREY];
    let mut pick = None;
    widgets::grid(ui, 3, 180.0, 150.0, |ui, i, size| {
        let (id, label, _, desc) = MUSIC_QUALITIES[i];
        let icon = match id {
            "lossless" => Icon::Sparkles,
            "high" => Icon::Music,
            _ => Icon::Download,
        };
        let short = desc.split(" · ").next().unwrap_or(desc).split(',').next().unwrap_or(desc);
        if widgets::tile(ui, c.prefs.music_quality == id, Lead::Icon(icon, colors[i]), label, short, if id == "high" { Some("Recommended") } else { None }, size).clicked() {
            pick = Some(id);
        }
    });
    if let Some(id) = pick {
        c.prefs.music_quality = id.to_string();
    }
    widgets::group(ui, |g| {
        g.toggle(Lead::Icon(Icon::List, s.color), "EPs, singles & live albums", "", &mut c.prefs.music_all_types, None);
    });
}

use crate::app::State;
use crate::catalog::service;
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    widgets::group(ui, |g| {
        if c.tv {
            let s = service("sonarr");
            g.toggle(Lead::Logo("sonarr", Icon::Tv, s.color), "Sonarr", "TV shows · grabs new episodes as they air", &mut c.sonarr, Some(
                Sheet::new("Sonarr", Icon::Tv, s.color).logo("sonarr").text("Follow a show and every new episode is downloaded, renamed and filed as soon as it's available. Library folder, download client and sources are set up for you."),
            ));
        }
        if c.movies {
            let s = service("radarr");
            g.toggle(Lead::Logo("radarr", Icon::Film, s.color), "Radarr", "Movies · grabs titles from your wishlist", &mut c.radarr, Some(
                Sheet::new("Radarr", Icon::Film, s.color).logo("radarr").text("Add a movie to your wishlist. It's downloaded as soon as a good copy exists, then upgraded when a better one appears."),
            ));
        }
        if c.use_sonarr() || c.use_radarr() {
            let mut on = c.extras.contains("recyclarr");
            let col = service("recyclarr").color;
            if g.toggle(Lead::Logo("recyclarr", Icon::Sliders, col), "Recyclarr", "Optional · community quality tuning", &mut on, Some(
                Sheet::new("Recyclarr", Icon::Sliders, col).logo("recyclarr").text("Applies the community TRaSH-Guides settings every day. Optional: StreamNest already creates a profile from your choices on the next screens."),
            )) {
                if on {
                    c.extras.insert("recyclarr".into());
                } else {
                    c.extras.remove("recyclarr");
                }
            }
        }
    });
    if !(c.use_sonarr() || c.use_radarr()) {
        widgets::hint(ui, Icon::Info, TEXT_FAINT, "Without these, you add downloads by hand.");
    }
}

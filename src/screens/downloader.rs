use crate::app::State;
use crate::catalog::service;
use crate::icons::Icon;
use crate::model::Torrent;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    let opts = [
        (Torrent::Qbittorrent, Some("Recommended"), "Best integration with everything."),
        (Torrent::Deluge, None, "Light and stable."),
        (Torrent::Transmission, None, "The most minimal."),
    ];
    let mut pick = None;
    widgets::grid(ui, 3, 180.0, 160.0, |ui, i, size| {
        let (t, tag, desc) = opts[i];
        let s = service(t.id());
        if widgets::tile(ui, c.torrent == t, Lead::Logo(s.id, Icon::Download, s.color), s.name, desc, tag, size).clicked() {
            pick = Some(t);
        }
    });
    if let Some(t) = pick {
        c.torrent = t;
    }
    ui.horizontal(|ui| {
        widgets::hint(ui, Icon::Check, GREEN, "Login, folders and categories are set up for you.");
        widgets::info(ui, || {
            Sheet::new("What gets configured", Icon::Download, BLUE)
                .text("Your account replaces the default password. Downloads go to data/torrents, one folder per category, and seeding stops at a 2.0 ratio.")
                .text("Only download content you have the right to. With public sources, others can see your IP address, which the VPN step protects.")
        });
    });
}

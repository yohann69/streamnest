use crate::app::State;
use crate::catalog::service;
use crate::icons::Icon;
use crate::model::{Streaming, TargetKind};
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    let opts = [
        (Streaming::Jellyfin, "Free. Set up for you.", Some("Recommended")),
        (Streaming::Plex, "Polished apps. Free account.", None),
        (Streaming::Emby, "Some features are paid.", None),
        (Streaming::None, "Just collect files.", None),
    ];
    let mut pick = None;
    widgets::grid(ui, 4, 140.0, 160.0, |ui, i, size| {
        let (s, desc, tag) = opts[i];
        let (lead, name) = match s.id() {
            Some(id) => (Lead::Logo(service(id).id, Icon::Play, service(id).color), service(id).name),
            None => (Lead::Icon(Icon::Folder, GREY), "None"),
        };
        if widgets::tile(ui, c.streaming == s, lead, name, desc, tag, size).clicked() {
            pick = Some(s);
        }
    });
    if let Some(s) = pick {
        c.streaming = s;
    }

    if c.streaming == Streaming::Plex {
        widgets::group(ui, |g| {
            g.input("Plex claim code", &mut c.plex_claim, "claim-…", false);
        });
        ui.horizontal(|ui| {
            widgets::hint(ui, Icon::Clock, TEXT_FAINT, "Optional now. It expires after 4 minutes.");
            widgets::info(ui, || {
                Sheet::new("Plex claim code", Icon::Play, service("plex").color)
                    .logo("plex")
                    .text("Links the new server to your Plex account so it shows up in all your Plex apps.")
                    .steps(&["Sign in at plex.tv.", "Open plex.tv/claim and copy the code.", "Paste it here or on the last screen."])
                    .link("Get my code", "https://www.plex.tv/claim/")
            });
        });
    }
    let linux = c.target == TargetKind::Remote || cfg!(target_os = "linux");
    if c.streaming != Streaming::None && linux && widgets::disclosure(ui, "Advanced") {
        widgets::group(ui, |g| {
            g.toggle(Lead::Icon(Icon::Bolt, PINK), "Hardware transcoding", "Intel / AMD graphics", &mut c.hw_accel, None);
        });
    }
}

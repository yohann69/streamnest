use crate::app::{Screen, State};
use crate::catalog::{self, service};
use crate::compose;
use crate::icons::Icon;
use crate::model::{RemoteAccess, Streaming, TargetKind};
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

/// Find local ports already used by another program and move ours to free ones.
pub fn check_ports(st: &mut State) {
    st.ports_checked = true;
    if st.demo {
        return;
    }
    st.port_conflicts = crate::deploy::free_ports(&mut st.cfg);
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    if !st.ports_checked {
        check_ports(st);
    }
    let c = st.cfg.clone();

    let place = match c.target {
        TargetKind::Local => "This computer".to_string(),
        TargetKind::Remote => c.remote.host.clone(),
    };
    let library = [(c.movies, "Movies"), (c.tv, "TV"), (c.music, "Music")].iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>().join(", ");
    let tor = service(c.torrent.id());
    let vpn = catalog::vpn(&c.vpn.provider);
    let mut items: Vec<(Lead, String, &str, Screen)> = vec![
        (Lead::Icon(Icon::Monitor, INDIGO), place, "Location", Screen::Destination),
        (Lead::Icon(Icon::Sparkles, VIOLET), library, "Library", Screen::Library),
        (Lead::Logo(tor.id, Icon::Download, tor.color), tor.name.to_string(), "Downloads", Screen::Downloader),
        (
            vpn.map(|p| Lead::Logo(p.id, Icon::Shield, p.color)).unwrap_or(Lead::Icon(Icon::Xmark, GREY)),
            vpn.map(|p| p.name.to_string()).unwrap_or("No VPN".into()),
            "VPN",
            Screen::Vpn,
        ),
        (Lead::Logo("prowlarr", Icon::Search, ORANGE), format!("{} sources", c.indexers.len()), "Sources", Screen::Indexers),
    ];
    if c.movies || c.tv {
        let subs = if c.prefs.subs.is_empty() { "no subtitles".to_string() } else { format!("{} subs", c.prefs.subs.join("/")) };
        items.push((Lead::Icon(Icon::Language, rgb(0x4F7CFF)), format!("{} · {subs}", c.prefs.audio), "Languages", Screen::Languages));
    }
    if c.use_sonarr() || c.use_radarr() {
        let q = catalog::QUALITIES.iter().find(|q| q.0 == c.prefs.quality).map(|q| q.1).unwrap_or("");
        items.push((Lead::Icon(Icon::Sliders, rgb(0xF59E0B)), q.to_string(), "Quality", Screen::Quality));
    }
    items.push(match c.streaming.id() {
        Some(id) => (Lead::Logo(service(id).id, Icon::Play, service(id).color), service(id).name.to_string(), "Streaming", Screen::Streaming),
        None => (Lead::Icon(Icon::Folder, GREY), "None".to_string(), "Streaming", Screen::Streaming),
    });
    items.push(match c.remote_access {
        RemoteAccess::Cloudflare => (Lead::Logo("cloudflare", Icon::Cloud, ORANGE), "Cloudflare".to_string(), "Remote access", Screen::Remote),
        RemoteAccess::Tailscale => (Lead::Logo("tailscale", Icon::Network, BLUE), "Tailscale".to_string(), "Remote access", Screen::Remote),
        RemoteAccess::None => (Lead::Icon(Icon::Home, GREY), "Home only".to_string(), "Remote access", Screen::Remote),
    });

    let mut jump = None;
    widgets::grid(ui, items.len(), 280.0, 52.0, |ui, i, size| {
        let (lead, value, label, screen) = &items[i];
        if widgets::mini_tile(ui, false, *lead, value, label, size).on_hover_text("Change").clicked() {
            jump = Some(*screen);
        }
    });
    if let Some(j) = jump {
        st.jump = Some(j);
    }

    if c.streaming == Streaming::Plex {
        widgets::group(ui, |g| {
            g.input("Fresh Plex claim code", &mut st.cfg.plex_claim, "claim-…", false);
        });
    }
    ui.horizontal(|ui| {
        let n = c.services().len();
        let mut text = format!("{n} apps · about 5 minutes");
        if !st.port_conflicts.is_empty() {
            text.push_str(" · busy ports moved automatically");
        }
        widgets::hint(ui, Icon::Cube, TEXT_FAINT, &text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::text_button(ui, "Technical details", TEXT_DIM).clicked() {
                let mut preview = st.cfg.clone();
                if preview.keys.sonarr.is_empty() {
                    for k in [&mut preview.keys.sonarr, &mut preview.keys.radarr, &mut preview.keys.lidarr, &mut preview.keys.prowlarr, &mut preview.keys.gluetun] {
                        *k = "<generated>".into();
                    }
                }
                let g = compose::generate(&preview);
                widgets::open_sheet(ui.ctx(), Sheet::new("docker-compose.yml", Icon::Cube, BLUE).logo("docker").text("Exactly what StreamNest will run. It's saved in your settings folder.").code(&g.compose));
            }
        });
    });
}

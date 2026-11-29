//! Brand logos (embedded PNGs from the open dashboard-icons set; trademarks belong to their owners).

use eframe::egui::{self, Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static FILES: &[(&str, &[u8])] = &[
    ("airvpn", include_bytes!("../assets/logos/airvpn.png")),
    ("bazarr", include_bytes!("../assets/logos/bazarr.png")),
    ("cloudflare", include_bytes!("../assets/logos/cloudflare.png")),
    ("deluge", include_bytes!("../assets/logos/deluge.png")),
    ("docker", include_bytes!("../assets/logos/docker.png")),
    ("dozzle", include_bytes!("../assets/logos/dozzle.png")),
    ("emby", include_bytes!("../assets/logos/emby.png")),
    ("expressvpn", include_bytes!("../assets/logos/expressvpn.png")),
    ("flaresolverr", include_bytes!("../assets/logos/flaresolverr.png")),
    ("gluetun", include_bytes!("../assets/logos/gluetun.png")),
    ("homepage", include_bytes!("../assets/logos/homepage.png")),
    ("jackett", include_bytes!("../assets/logos/jackett.png")),
    ("jellyfin", include_bytes!("../assets/logos/jellyfin.png")),
    ("jellyseerr", include_bytes!("../assets/logos/jellyseerr.png")),
    ("lidarr", include_bytes!("../assets/logos/lidarr.png")),
    ("maintainerr", include_bytes!("../assets/logos/maintainerr.png")),
    ("mullvad", include_bytes!("../assets/logos/mullvad.png")),
    ("nordvpn", include_bytes!("../assets/logos/nordvpn.png")),
    ("ombi", include_bytes!("../assets/logos/ombi.png")),
    ("overseerr", include_bytes!("../assets/logos/overseerr.png")),
    ("plex", include_bytes!("../assets/logos/plex.png")),
    ("portainer", include_bytes!("../assets/logos/portainer.png")),
    ("private-internet-access", include_bytes!("../assets/logos/private-internet-access.png")),
    ("proton-vpn", include_bytes!("../assets/logos/proton-vpn.png")),
    ("prowlarr", include_bytes!("../assets/logos/prowlarr.png")),
    ("qbittorrent", include_bytes!("../assets/logos/qbittorrent.png")),
    ("radarr", include_bytes!("../assets/logos/radarr.png")),
    ("recyclarr", include_bytes!("../assets/logos/recyclarr.png")),
    ("sonarr", include_bytes!("../assets/logos/sonarr.png")),
    ("surfshark", include_bytes!("../assets/logos/surfshark.png")),
    ("tailscale", include_bytes!("../assets/logos/tailscale.png")),
    ("tautulli", include_bytes!("../assets/logos/tautulli.png")),
    ("transmission", include_bytes!("../assets/logos/transmission.png")),
    ("unpackerr", include_bytes!("../assets/logos/unpackerr.png")),
    ("wireguard", include_bytes!("../assets/logos/wireguard.png")),
];

/// Our ids → logo file names.
fn file_for(id: &str) -> &str {
    match id {
        "protonvpn" => "proton-vpn",
        "pia" => "private-internet-access",
        "custom" => "wireguard",
        "cloudflared" => "cloudflare",
        other => other,
    }
}

#[allow(dead_code)]
pub fn has(id: &str) -> bool {
    let f = file_for(id);
    FILES.iter().any(|(n, _)| *n == f)
}

fn cache() -> &'static Mutex<HashMap<String, Option<TextureHandle>>> {
    static C: OnceLock<Mutex<HashMap<String, Option<TextureHandle>>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn texture(ctx: &egui::Context, id: &str) -> Option<TextureHandle> {
    let f = file_for(id).to_string();
    let mut c = cache().lock().unwrap();
    if let Some(t) = c.get(&f) {
        return t.clone();
    }
    let tex = FILES.iter().find(|(n, _)| *n == f).and_then(|(_, bytes)| {
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let ci = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        Some(ctx.load_texture(format!("logo-{f}"), ci, TextureOptions::LINEAR))
    });
    c.insert(f, tex.clone());
    tex
}

/// Draws the logo fitted inside `rect`. Returns false if there is no logo for `id`.
pub fn paint(p: &Painter, id: &str, rect: Rect) -> bool {
    let Some(t) = texture(p.ctx(), id) else { return false };
    let [w, h] = t.size();
    let s = (rect.width() / w as f32).min(rect.height() / h as f32);
    let r = Rect::from_center_size(rect.center(), egui::vec2(w as f32 * s, h as f32 * s));
    p.image(t.id(), r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    true
}

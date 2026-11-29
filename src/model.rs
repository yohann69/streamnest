//! The user's choices (persisted as JSON) plus the generated secrets.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TargetKind {
    #[default]
    Local,
    Remote,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RemoteKind {
    #[default]
    Lan,
    Online,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct RemoteCfg {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub key_path: String,
    pub kind: RemoteKind,
}

impl Default for RemoteCfg {
    fn default() -> Self {
        Self { host: String::new(), port: 22, user: String::new(), key_path: String::new(), kind: RemoteKind::Lan }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Torrent {
    #[default]
    Qbittorrent,
    Deluge,
    Transmission,
}

impl Torrent {
    pub fn id(self) -> &'static str {
        match self {
            Torrent::Qbittorrent => "qbittorrent",
            Torrent::Deluge => "deluge",
            Torrent::Transmission => "transmission",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Streaming {
    None,
    Plex,
    #[default]
    Jellyfin,
    Emby,
}

impl Streaming {
    pub fn id(self) -> Option<&'static str> {
        match self {
            Streaming::None => None,
            Streaming::Plex => Some("plex"),
            Streaming::Jellyfin => Some("jellyfin"),
            Streaming::Emby => Some("emby"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RemoteAccess {
    #[default]
    None,
    Cloudflare,
    Tailscale,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct VpnCfg {
    /// Provider id from `catalog::VPN_PROVIDERS`, or "none".
    pub provider: String,
    pub values: BTreeMap<String, String>,
    pub countries: String,
    pub port_forwarding: bool,
    pub route_prowlarr: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct SelectedIndexer {
    pub id: String,
    pub creds: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct CleanupRule {
    pub id: String,
    pub enabled: bool,
    pub days: u32,
}

impl Default for CleanupRule {
    fn default() -> Self {
        Self { id: String::new(), enabled: false, days: 30 }
    }
}

/// Language & quality preferences, applied to Sonarr/Radarr/Lidarr/Bazarr and the media server.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Prefs {
    /// "Original", "Any" or a language name from `catalog::LANGS`.
    pub audio: String,
    /// Only grab releases in that language (instead of just preferring them).
    pub audio_strict: bool,
    /// Subtitle languages (names from `catalog::LANGS`), empty = no subtitles.
    pub subs: Vec<String>,
    /// Skip subtitles when the audio is already in one of those languages.
    pub subs_only_foreign: bool,
    /// "space" (720p), "balanced" (1080p) or "best" (4K).
    pub quality: String,
    pub upgrades: bool,
    /// "lossless", "high" or "any".
    pub music_quality: String,
    /// Also grab EPs, singles, live albums…
    pub music_all_types: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            audio: "Original".into(),
            audio_strict: false,
            subs: vec!["English".into()],
            subs_only_foreign: true,
            quality: "balanced".into(),
            upgrades: true,
            music_quality: "high".into(),
            music_all_types: false,
        }
    }
}

impl Prefs {
    /// Language used for titles, summaries and artwork in the media server.
    pub fn metadata_lang(&self) -> &'static crate::catalog::Lang {
        crate::catalog::lang(&self.audio).or_else(|| self.subs.first().and_then(|s| crate::catalog::lang(s))).unwrap_or(&crate::catalog::LANGS[0])
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Keys {
    pub sonarr: String,
    pub radarr: String,
    pub lidarr: String,
    pub prowlarr: String,
    pub gluetun: String,
    pub jellyfin: String,
    pub emby: String,
    pub plex_token: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub target: TargetKind,
    pub remote: RemoteCfg,
    pub stack_dir: String,
    pub data_dir: String,

    pub admin_user: String,
    pub admin_pass: String,
    pub tz: String,
    pub puid: u32,
    pub pgid: u32,

    pub movies: bool,
    pub tv: bool,
    pub music: bool,
    pub prefs: Prefs,

    pub torrent: Torrent,
    pub vpn: VpnCfg,
    pub indexers: Vec<SelectedIndexer>,
    pub flaresolverr: bool,

    pub sonarr: bool,
    pub radarr: bool,
    pub lidarr: bool,

    pub streaming: Streaming,
    pub plex_claim: String,
    pub hw_accel: bool,

    pub maintainerr: bool,
    pub cleanup: Vec<CleanupRule>,

    pub extras: BTreeSet<String>,

    pub remote_access: RemoteAccess,
    pub cf_token: String,
    pub cf_domain: String,
    pub cf_expose: BTreeSet<String>,
    pub ts_authkey: String,

    pub keys: Keys,
    #[serde(default)]
    pub bazarr_key: String,
    /// Host-side port overrides (service id -> host port).
    pub ports: BTreeMap<String, u16>,
    pub installed: bool,
}

impl Default for Config {
    fn default() -> Self {
        let mut extras = BTreeSet::new();
        extras.insert("homepage".to_string());
        extras.insert("bazarr".to_string());
        let cleanup = crate::catalog::CLEANUP_PRESETS
            .iter()
            .map(|p| CleanupRule { id: p.id.into(), enabled: p.default_on, days: p.default_days })
            .collect();
        Self {
            target: TargetKind::Local,
            remote: RemoteCfg::default(),
            stack_dir: default_stack_dir(TargetKind::Local),
            data_dir: "./data".into(),
            admin_user: "admin".into(),
            admin_pass: crate::util::friendly_password(),
            tz: iana_time_zone::get_timezone().unwrap_or_else(|_| "Etc/UTC".into()),
            puid: crate::util::local_uid(),
            pgid: crate::util::local_gid(),
            movies: true,
            tv: true,
            music: false,
            prefs: Prefs::default(),
            torrent: Torrent::Qbittorrent,
            vpn: VpnCfg { provider: String::new(), port_forwarding: true, ..Default::default() },
            indexers: vec![],
            flaresolverr: false,
            sonarr: true,
            radarr: true,
            lidarr: true,
            streaming: Streaming::Jellyfin,
            plex_claim: String::new(),
            hw_accel: false,
            maintainerr: true,
            cleanup,
            extras,
            remote_access: RemoteAccess::None,
            cf_token: String::new(),
            cf_domain: String::new(),
            cf_expose: ["homepage", "sonarr", "radarr", "prowlarr"].iter().map(|s| s.to_string()).collect(),
            ts_authkey: String::new(),
            keys: Keys::default(),
            bazarr_key: String::new(),
            ports: BTreeMap::new(),
            installed: false,
        }
    }
}

pub fn default_stack_dir(kind: TargetKind) -> String {
    match kind {
        TargetKind::Local => crate::util::home_dir().join("StreamNest").to_string_lossy().to_string(),
        TargetKind::Remote => "~/streamnest".into(),
    }
}

impl Config {
    pub fn has_vpn(&self) -> bool {
        !self.vpn.provider.is_empty() && self.vpn.provider != "none"
    }
    pub fn use_sonarr(&self) -> bool {
        self.tv && self.sonarr
    }
    pub fn use_radarr(&self) -> bool {
        self.movies && self.radarr
    }
    pub fn use_lidarr(&self) -> bool {
        self.music && self.lidarr
    }
    pub fn any_arr(&self) -> bool {
        self.use_sonarr() || self.use_radarr() || self.use_lidarr()
    }
    pub fn maintainerr_possible(&self) -> bool {
        matches!(self.streaming, Streaming::Plex | Streaming::Jellyfin) && (self.use_sonarr() || self.use_radarr())
    }
    pub fn use_maintainerr(&self) -> bool {
        self.maintainerr && self.maintainerr_possible()
    }
    pub fn needs_flaresolverr(&self) -> bool {
        // Cloudflare protection can appear on any site at any time: always install FlareSolverr.
        true
    }
    pub fn use_flaresolverr(&self) -> bool {
        self.flaresolverr || self.needs_flaresolverr()
    }
    pub fn extra(&self, id: &str) -> bool {
        self.extras.contains(id) && crate::catalog::extra_available(self, id)
    }
    pub fn use_homepage(&self) -> bool {
        self.extra("homepage") || self.remote_access != RemoteAccess::None
    }
    pub fn prowlarr_behind_vpn(&self) -> bool {
        self.has_vpn() && self.vpn.route_prowlarr
    }
    pub fn bind_localhost_only(&self) -> bool {
        self.target == TargetKind::Remote && self.remote.kind == RemoteKind::Online
    }

    /// Every container id that will be part of the stack, in a stable order.
    pub fn services(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = vec![];
        if self.has_vpn() {
            v.push("gluetun");
        }
        v.push(self.torrent.id());
        v.push("prowlarr");
        if self.use_flaresolverr() {
            v.push("flaresolverr");
        }
        if self.use_sonarr() {
            v.push("sonarr");
        }
        if self.use_radarr() {
            v.push("radarr");
        }
        if self.use_lidarr() {
            v.push("lidarr");
        }
        if let Some(s) = self.streaming.id() {
            v.push(s);
        }
        if self.use_maintainerr() {
            v.push("maintainerr");
        }
        for e in crate::catalog::EXTRAS {
            if self.extra(e.id) && e.id != "homepage" {
                v.push(e.id);
            }
        }
        if self.use_homepage() {
            v.push("homepage");
        }
        match self.remote_access {
            RemoteAccess::Cloudflare => v.push("cloudflared"),
            RemoteAccess::Tailscale if self.tailscale_container() => v.push("tailscale"),
            _ => {}
        }
        v
    }

    pub fn tailscale_container(&self) -> bool {
        self.target == TargetKind::Remote || cfg!(target_os = "linux")
    }

    pub fn host_port(&self, id: &str) -> Option<u16> {
        let def = crate::catalog::service(id).port?;
        Some(*self.ports.get(id).unwrap_or(&def))
    }

    pub fn cleanup_rule(&self, id: &str) -> Option<&CleanupRule> {
        self.cleanup.iter().find(|r| r.id == id)
    }
}

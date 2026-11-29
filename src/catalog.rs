//! Static knowledge: services, indexers, VPN providers (with guided steps) and cleanup presets.

use crate::model::{Config, Streaming};
use crate::theme::rgb;
use eframe::egui::Color32;

pub struct ServiceInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub color: Color32,
    #[allow(dead_code)]
    pub glyph: &'static str,
    /// Default host port of the web UI (None = no web UI).
    pub port: Option<u16>,
    /// Port inside the container.
    pub cport: u16,
    pub image: &'static str,
    pub path: &'static str,
    pub https: bool,
}

macro_rules! svc {
    ($id:expr, $name:expr, $tag:expr, $col:expr, $gl:expr, $port:expr, $cport:expr, $img:expr) => {
        ServiceInfo { id: $id, name: $name, tagline: $tag, color: rgb($col), glyph: $gl, port: $port, cport: $cport, image: $img, path: "", https: false }
    };
}

pub static SERVICES: &[ServiceInfo] = &[
    svc!("gluetun", "Gluetun VPN", "Private tunnel with a built-in kill switch", 0x14B8A6, "🛡", None, 8000, "qmcgaw/gluetun:latest"),
    svc!("qbittorrent", "qBittorrent", "Fast, feature-rich torrent client", 0x3B82F6, "qB", Some(8080), 8080, "lscr.io/linuxserver/qbittorrent:latest"),
    svc!("deluge", "Deluge", "Lightweight, plugin-friendly torrent client", 0x4C9BD6, "De", Some(8112), 8112, "lscr.io/linuxserver/deluge:latest"),
    svc!("transmission", "Transmission", "Minimal and very light on resources", 0xE5484D, "Tr", Some(9091), 9091, "lscr.io/linuxserver/transmission:latest"),
    svc!("prowlarr", "Prowlarr", "One place for all your sources", 0xF97316, "Pr", Some(9696), 9696, "lscr.io/linuxserver/prowlarr:latest"),
    svc!("flaresolverr", "FlareSolverr", "Gets past Cloudflare checks on some sites", 0xF59E0B, "FS", Some(8191), 8191, "ghcr.io/flaresolverr/flaresolverr:latest"),
    svc!("sonarr", "Sonarr", "Finds and grabs new TV episodes", 0x22C5F4, "So", Some(8989), 8989, "lscr.io/linuxserver/sonarr:latest"),
    svc!("radarr", "Radarr", "Finds and grabs movies", 0xFFC230, "Ra", Some(7878), 7878, "lscr.io/linuxserver/radarr:latest"),
    svc!("lidarr", "Lidarr", "Finds and grabs music albums", 0x22C55E, "Li", Some(8686), 8686, "lscr.io/linuxserver/lidarr:latest"),
    ServiceInfo { id: "plex", name: "Plex", tagline: "Polished streaming with apps everywhere", color: rgb(0xE5A00D), glyph: "▶", port: Some(32400), cport: 32400, image: "lscr.io/linuxserver/plex:latest", path: "/web", https: false },
    svc!("jellyfin", "Jellyfin", "100% free and open-source streaming", 0xAA5CC3, "▶", Some(8096), 8096, "lscr.io/linuxserver/jellyfin:latest"),
    svc!("emby", "Emby", "Streaming server with optional premium", 0x52B54B, "▶", Some(8096), 8096, "lscr.io/linuxserver/emby:latest"),
    svc!("maintainerr", "Maintainerr", "Cleans up what you've already watched", 0xEC4899, "Mt", Some(6246), 6246, "ghcr.io/maintainerr/maintainerr:latest"),
    svc!("bazarr", "Bazarr", "Downloads subtitles automatically", 0xA78BFA, "Ba", Some(6767), 6767, "lscr.io/linuxserver/bazarr:latest"),
    svc!("jackett", "Jackett", "Classic indexer proxy (Prowlarr alternative)", 0xC2410C, "Ja", Some(9117), 9117, "lscr.io/linuxserver/jackett:latest"),
    svc!("jellyseerr", "Jellyseerr", "Beautiful request page for family & friends", 0x8B5CF6, "Je", Some(5055), 5055, "fallenbagel/jellyseerr:latest"),
    svc!("overseerr", "Overseerr", "Request page for Plex users", 0x6366F1, "Ov", Some(5055), 5055, "lscr.io/linuxserver/overseerr:latest"),
    svc!("ombi", "Ombi", "Request system with user management", 0x3D8BFD, "Om", Some(3579), 3579, "lscr.io/linuxserver/ombi:latest"),
    svc!("tautulli", "Tautulli", "Rich stats about who watches what on Plex", 0xE5A00D, "Ta", Some(8181), 8181, "lscr.io/linuxserver/tautulli:latest"),
    svc!("homepage", "Homepage", "Status dashboard for every service", 0x0EA5E9, "Hp", Some(3000), 3000, "ghcr.io/gethomepage/homepage:latest"),
    ServiceInfo { id: "portainer", name: "Portainer", tagline: "Visual manager for your containers", color: rgb(0x13BEF9), glyph: "Po", port: Some(9443), cport: 9443, image: "portainer/portainer-ce:latest", path: "", https: true },
    svc!("dozzle", "Dozzle", "Live logs of every container in the browser", 0x5EEAD4, "Dz", Some(8888), 8080, "amir20/dozzle:latest"),
    svc!("unpackerr", "Unpackerr", "Extracts archived downloads automatically", 0x84CC16, "Un", None, 0, "golift/unpackerr:latest"),
    svc!("recyclarr", "Recyclarr", "Applies TRaSH-Guides quality profiles", 0x10B981, "Re", None, 0, "ghcr.io/recyclarr/recyclarr:latest"),
    svc!("cloudflared", "Cloudflare Tunnel", "Secure remote access without opening ports", 0xF38020, "☁", None, 0, "cloudflare/cloudflared:latest"),
    svc!("tailscale", "Tailscale", "Private network between your devices", 0x5B6CFF, "TS", None, 0, "tailscale/tailscale:latest"),
];

pub fn service(id: &str) -> &'static ServiceInfo {
    SERVICES.iter().find(|s| s.id == id).unwrap_or(&SERVICES[0])
}

// ---------------------------------------------------------------------------------------------
// Extras
// ---------------------------------------------------------------------------------------------

pub struct Extra {
    pub id: &'static str,
    pub why: &'static str,
    #[allow(dead_code)]
    pub recommended: bool,
}

pub static EXTRAS: &[Extra] = &[
    Extra { id: "homepage", why: "A single page showing the health of everything, with live stats. Also used for remote access.", recommended: true },
    Extra { id: "bazarr", why: "Grabs subtitles in your languages for every movie and episode.", recommended: true },
    Extra { id: "jellyseerr", why: "Lets family pick what to watch next; requests go straight to Sonarr/Radarr.", recommended: false },
    Extra { id: "overseerr", why: "Lets Plex friends request movies & shows; requests go straight to Sonarr/Radarr.", recommended: false },
    Extra { id: "ombi", why: "Another request system, with fine-grained user permissions.", recommended: false },
    Extra { id: "tautulli", why: "Watch history, graphs and notifications for your Plex server.", recommended: false },
    Extra { id: "unpackerr", why: "Some releases come zipped; this extracts them so Sonarr/Radarr can import.", recommended: true },
    Extra { id: "recyclarr", why: "Keeps quality settings tuned with the community's TRaSH-Guides profiles.", recommended: false },
    Extra { id: "jackett", why: "Only if you need an indexer Prowlarr lacks. Most people don't need it.", recommended: false },
    Extra { id: "portainer", why: "Click-around web UI to see, start, stop and inspect containers.", recommended: false },
    Extra { id: "dozzle", why: "Real-time logs of every container in your browser — great for troubleshooting.", recommended: false },
];

pub fn extra_available(c: &Config, id: &str) -> bool {
    match id {
        "bazarr" => c.use_sonarr() || c.use_radarr(),
        "jellyseerr" => matches!(c.streaming, Streaming::Jellyfin | Streaming::Emby) && (c.use_sonarr() || c.use_radarr()),
        "overseerr" => c.streaming == Streaming::Plex && (c.use_sonarr() || c.use_radarr()),
        "ombi" => c.streaming != Streaming::None && (c.use_sonarr() || c.use_radarr()),
        "tautulli" => c.streaming == Streaming::Plex,
        "unpackerr" | "recyclarr" => c.use_sonarr() || c.use_radarr(),
        _ => true,
    }
}

// ---------------------------------------------------------------------------------------------
// Indexers: the full Prowlarr torrent catalog (generated from Prowlarr's own schema, embedded)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum Cat {
    Movies,
    Tv,
    Music,
    Anime,
}

impl Cat {
    pub fn label(self) -> &'static str {
        match self {
            Cat::Movies => "Movies",
            Cat::Tv => "TV",
            Cat::Music => "Music",
            Cat::Anime => "Anime",
        }
    }
}

pub struct CredField {
    /// Prowlarr field name (set as-is on the indexer).
    pub key: String,
    pub label: String,
    pub secret: bool,
}

pub struct IndexerInfo {
    pub id: String,
    /// Prowlarr definition name.
    pub def: String,
    pub name: String,
    pub private: bool,
    /// Free registration needed.
    pub semi: bool,
    pub lang: String,
    pub cats: Vec<Cat>,
    pub desc: String,
    pub url: String,
    pub creds: Vec<CredField>,
    pub popular: bool,
}

#[derive(serde::Deserialize)]
struct RawIndexer {
    id: String,
    def: String,
    name: String,
    privacy: String,
    lang: String,
    cats: Vec<String>,
    desc: String,
    url: String,
    creds: Vec<(String, String, bool)>,
    popular: bool,
}

pub fn indexers() -> &'static [IndexerInfo] {
    static LIST: std::sync::OnceLock<Vec<IndexerInfo>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let raw: Vec<RawIndexer> = serde_json::from_str(include_str!("../assets/indexers.json")).unwrap_or_default();
        raw.into_iter()
            .map(|r| IndexerInfo {
                id: r.id,
                def: r.def,
                name: r.name,
                private: r.privacy == "private",
                semi: r.privacy == "semiPrivate",
                lang: r.lang,
                cats: r
                    .cats
                    .iter()
                    .filter_map(|c| match c.as_str() {
                        "movies" => Some(Cat::Movies),
                        "tv" => Some(Cat::Tv),
                        "music" => Some(Cat::Music),
                        "anime" => Some(Cat::Anime),
                        _ => None,
                    })
                    .collect(),
                desc: r.desc,
                url: r.url,
                creds: r.creds.into_iter().map(|(key, label, secret)| CredField { key, label, secret }).collect(),
                popular: r.popular,
            })
            .collect()
    })
}

pub fn indexer(id: &str) -> Option<&'static IndexerInfo> {
    let id = match id {
        "aither" => "aither-api",
        "rutracker" => "rutracker.org",
        "filelist" => "filelist.io",
        other => other,
    };
    indexers().iter().find(|i| i.id.eq_ignore_ascii_case(id))
}

// ---------------------------------------------------------------------------------------------
// VPN providers (Gluetun)
// ---------------------------------------------------------------------------------------------

pub struct VpnField {
    pub env: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub secret: bool,
    pub optional: bool,
}

pub struct VpnProvider {
    pub id: &'static str,
    pub name: &'static str,
    pub gluetun: &'static str,
    pub vpn_type: &'static str,
    pub color: Color32,
    #[allow(dead_code)]
    pub glyph: &'static str,
    pub url: &'static str,
    pub steps: &'static [&'static str],
    pub fields: &'static [VpnField],
    /// Fixed extra env lines.
    pub fixed: &'static [(&'static str, &'static str)],
    pub port_forwarding: bool,
    /// A WireGuard .conf can be pasted to fill the fields.
    pub wg_paste: bool,
    pub country_env: &'static str,
}

const fn f(env: &'static str, label: &'static str, hint: &'static str, secret: bool) -> VpnField {
    VpnField { env, label, hint, secret, optional: false }
}
const fn fo(env: &'static str, label: &'static str, hint: &'static str, secret: bool) -> VpnField {
    VpnField { env, label, hint, secret, optional: true }
}

pub static VPN_PROVIDERS: &[VpnProvider] = &[
    VpnProvider {
        id: "protonvpn", name: "Proton VPN", gluetun: "protonvpn", vpn_type: "wireguard", color: rgb(0x6D4AFF), glyph: "Pv",
        url: "https://account.protonvpn.com/downloads",
        steps: &[
            "Sign in at account.protonvpn.com (a paid plan is needed for P2P/torrents).",
            "Open Downloads → WireGuard configuration.",
            "Name the device (e.g. StreamNest), choose platform 'GNU/Linux' and turn ON 'NAT-PMP (Port Forwarding)'.",
            "Pick a server marked P2P (double arrows) and click Create.",
            "Copy the whole config text and paste it below — StreamNest extracts the private key for you.",
        ],
        fields: &[f("WIREGUARD_PRIVATE_KEY", "WireGuard private key", "PrivateKey = … line of the config", true)],
        fixed: &[("WIREGUARD_ADDRESSES", "10.2.0.2/32")],
        port_forwarding: true, wg_paste: true, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "mullvad", name: "Mullvad", gluetun: "mullvad", vpn_type: "wireguard", color: rgb(0xFFD524), glyph: "Mv",
        url: "https://mullvad.net/en/account/wireguard-config",
        steps: &[
            "Sign in at mullvad.net with your account number.",
            "Go to WireGuard configuration and click 'Generate key'.",
            "Pick 'Linux', choose any country, then download or view one config file.",
            "Paste the config below (or copy PrivateKey and Address by hand).",
        ],
        fields: &[
            f("WIREGUARD_PRIVATE_KEY", "WireGuard private key", "PrivateKey = …", true),
            f("WIREGUARD_ADDRESSES", "WireGuard address", "Address = 10.x.x.x/32 (IPv4 part only)", false),
        ],
        fixed: &[], port_forwarding: false, wg_paste: true, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "nordvpn", name: "NordVPN", gluetun: "nordvpn", vpn_type: "openvpn", color: rgb(0x4687FF), glyph: "Nv",
        url: "https://my.nordaccount.com/dashboard/nordvpn/manual-configuration/",
        steps: &[
            "Sign in at my.nordaccount.com.",
            "Open NordVPN → Manual setup (you may need to verify your email).",
            "Copy the 'Service credentials' username and password — these are NOT your login.",
        ],
        fields: &[f("OPENVPN_USER", "Service username", "From Manual setup → Service credentials", false), f("OPENVPN_PASSWORD", "Service password", "", true)],
        fixed: &[], port_forwarding: false, wg_paste: false, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "surfshark", name: "Surfshark", gluetun: "surfshark", vpn_type: "openvpn", color: rgb(0x1EBFBF), glyph: "Ss",
        url: "https://my.surfshark.com/vpn/manual-setup/main/openvpn",
        steps: &[
            "Sign in at my.surfshark.com.",
            "Go to VPN → Manual setup → Desktop or mobile → OpenVPN.",
            "Copy the service username and password shown under 'Credentials'.",
        ],
        fields: &[f("OPENVPN_USER", "Service username", "", false), f("OPENVPN_PASSWORD", "Service password", "", true)],
        fixed: &[], port_forwarding: false, wg_paste: false, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "pia", name: "Private Internet Access", gluetun: "private internet access", vpn_type: "openvpn", color: rgb(0x4BB749), glyph: "PIA",
        url: "https://www.privateinternetaccess.com/account/client-control-panel",
        steps: &[
            "Use the same username (starts with 'p') and password you use to sign into the PIA app.",
            "Optional: choose a region that supports port forwarding (most outside the US) for better speeds.",
        ],
        fields: &[f("OPENVPN_USER", "PIA username", "p1234567", false), f("OPENVPN_PASSWORD", "PIA password", "", true)],
        fixed: &[], port_forwarding: true, wg_paste: false, country_env: "SERVER_REGIONS",
    },
    VpnProvider {
        id: "airvpn", name: "AirVPN", gluetun: "airvpn", vpn_type: "wireguard", color: rgb(0x2D8CF0), glyph: "Air",
        url: "https://airvpn.org/generator/",
        steps: &[
            "Sign in at airvpn.org and open Client Area → Config Generator.",
            "Choose Linux, tick WireGuard, select one server or country, and generate.",
            "Paste the generated .conf below. For incoming connections, forward a port in Client Area → Ports and type it below.",
        ],
        fields: &[
            f("WIREGUARD_PRIVATE_KEY", "Private key", "PrivateKey = …", true),
            f("WIREGUARD_PRESHARED_KEY", "Preshared key", "PresharedKey = …", true),
            f("WIREGUARD_ADDRESSES", "Address", "Address = 10.x.x.x/32", false),
            fo("FIREWALL_VPN_INPUT_PORTS", "Forwarded port (optional)", "e.g. 41234", false),
        ],
        fixed: &[], port_forwarding: false, wg_paste: true, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "windscribe", name: "Windscribe", gluetun: "windscribe", vpn_type: "wireguard", color: rgb(0x2F8FD8), glyph: "Ws",
        url: "https://windscribe.com/getconfig/wireguard",
        steps: &[
            "Sign in at windscribe.com and open Config Generators → WireGuard.",
            "Pick a location, click 'Get Config' and download it.",
            "Paste the config below.",
        ],
        fields: &[
            f("WIREGUARD_PRIVATE_KEY", "Private key", "PrivateKey = …", true),
            f("WIREGUARD_PRESHARED_KEY", "Preshared key", "PresharedKey = …", true),
            f("WIREGUARD_ADDRESSES", "Address", "Address = 100.x.x.x/32", false),
        ],
        fixed: &[], port_forwarding: false, wg_paste: true, country_env: "SERVER_REGIONS",
    },
    VpnProvider {
        id: "expressvpn", name: "ExpressVPN", gluetun: "expressvpn", vpn_type: "openvpn", color: rgb(0xDA3940), glyph: "Ex",
        url: "https://www.expressvpn.com/setup#manual",
        steps: &[
            "Sign in at expressvpn.com → Set up other devices → Manual configuration.",
            "Select OpenVPN and copy the username and password shown on the right.",
        ],
        fields: &[f("OPENVPN_USER", "Username", "", false), f("OPENVPN_PASSWORD", "Password", "", true)],
        fixed: &[], port_forwarding: false, wg_paste: false, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "ivpn", name: "IVPN", gluetun: "ivpn", vpn_type: "wireguard", color: rgb(0x3A9BD9), glyph: "IV",
        url: "https://www.ivpn.net/en/account/wireguard-config",
        steps: &[
            "Sign in at ivpn.net and open WireGuard → Configuration file generator.",
            "Generate a key, pick a server and download the config.",
            "Paste it below.",
        ],
        fields: &[f("WIREGUARD_PRIVATE_KEY", "Private key", "", true), f("WIREGUARD_ADDRESSES", "Address", "", false)],
        fixed: &[], port_forwarding: false, wg_paste: true, country_env: "SERVER_COUNTRIES",
    },
    VpnProvider {
        id: "custom", name: "Other (WireGuard file)", gluetun: "custom", vpn_type: "wireguard", color: rgb(0x88171A), glyph: "WG",
        url: "https://github.com/qdm12/gluetun-wiki/blob/main/setup/providers/custom.md",
        steps: &[
            "Download a WireGuard configuration file from your VPN provider's website.",
            "Paste its full content below; every field is filled in automatically.",
        ],
        fields: &[
            f("WIREGUARD_PRIVATE_KEY", "Private key", "", true),
            f("WIREGUARD_ADDRESSES", "Address", "", false),
            f("WIREGUARD_PUBLIC_KEY", "Server public key", "", false),
            f("WIREGUARD_ENDPOINT_IP", "Endpoint IP", "", false),
            f("WIREGUARD_ENDPOINT_PORT", "Endpoint port", "", false),
            fo("WIREGUARD_PRESHARED_KEY", "Preshared key", "", true),
        ],
        fixed: &[], port_forwarding: false, wg_paste: true, country_env: "",
    },
];

pub fn vpn(id: &str) -> Option<&'static VpnProvider> {
    VPN_PROVIDERS.iter().find(|p| p.id == id)
}

// ---------------------------------------------------------------------------------------------
// Cleanup presets (Maintainerr)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum MediaKind {
    Movies,
    Shows,
    Any,
}

pub struct CleanupPreset {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub kind: MediaKind,
    pub has_days: bool,
    pub default_days: u32,
    pub default_on: bool,
    /// How to recreate it in Maintainerr (shown in the guide).
    pub rule: &'static str,
}

pub static CLEANUP_PRESETS: &[CleanupPreset] = &[
    CleanupPreset { id: "movies_watched", title: "Watched movies", desc: "Delete a movie this many days after it was watched.", kind: MediaKind::Movies, has_days: true, default_days: 14, default_on: true, rule: "Library: Movies · Rule: Plex/Jellyfin 'Last view date' before {d} days ago AND 'Times viewed' > 0 · Action: delete (Radarr)" },
    CleanupPreset { id: "movies_stale", title: "Never-watched movies", desc: "Remove movies nobody started within this many days of being added.", kind: MediaKind::Movies, has_days: true, default_days: 90, default_on: false, rule: "Library: Movies · Rule: 'Date added' before {d} days ago AND 'Times viewed' = 0 · Action: delete (Radarr)" },
    CleanupPreset { id: "shows_watched", title: "Finished TV seasons", desc: "Delete a season this many days after its last episode was watched.", kind: MediaKind::Shows, has_days: true, default_days: 21, default_on: true, rule: "Library: TV · Type: Seasons · Rule: 'All episodes viewed' = true AND 'Last view date' before {d} days ago · Action: unmonitor & delete season (Sonarr)" },
    CleanupPreset { id: "shows_ended", title: "Ended, abandoned shows", desc: "Remove shows that have ended and nobody watched for this many days.", kind: MediaKind::Shows, has_days: true, default_days: 120, default_on: false, rule: "Library: TV · Type: Shows · Rule: Sonarr 'Show status' = ended AND 'Last view date' before {d} days ago · Action: delete show (Sonarr)" },
    CleanupPreset { id: "leaving_soon", title: "'Leaving soon' collection", desc: "Show items in a 'Leaving soon' row this many days before they're deleted.", kind: MediaKind::Any, has_days: true, default_days: 7, default_on: true, rule: "In each rule: enable 'Show on home screen' and set 'Take action after' = {d} days" },
    CleanupPreset { id: "keep_favorites", title: "Protect favourites", desc: "Never delete anything someone marked as favourite or put on a watchlist.", kind: MediaKind::Any, has_days: false, default_days: 0, default_on: true, rule: "In each rule add: 'Is favourite' = false AND 'On watchlist' = false (Plex) / 'Is favourite' = false (Jellyfin)" },
];

// ---------------------------------------------------------------------------------------------
// Languages
// ---------------------------------------------------------------------------------------------

pub struct Lang {
    pub name: &'static str,
    /// ISO 639-1 (Bazarr).
    pub code: &'static str,
    /// Culture for Jellyfin/Emby/Plex metadata.
    pub culture: &'static str,
    pub country: &'static str,
}

pub static LANGS: &[Lang] = &[
    Lang { name: "English", code: "en", culture: "en-US", country: "US" },
    Lang { name: "French", code: "fr", culture: "fr-FR", country: "FR" },
    Lang { name: "Spanish", code: "es", culture: "es-ES", country: "ES" },
    Lang { name: "German", code: "de", culture: "de-DE", country: "DE" },
    Lang { name: "Italian", code: "it", culture: "it-IT", country: "IT" },
    Lang { name: "Portuguese", code: "pt", culture: "pt-BR", country: "BR" },
    Lang { name: "Dutch", code: "nl", culture: "nl-NL", country: "NL" },
    Lang { name: "Japanese", code: "ja", culture: "ja-JP", country: "JP" },
    Lang { name: "Korean", code: "ko", culture: "ko-KR", country: "KR" },
    Lang { name: "Chinese", code: "zh", culture: "zh-CN", country: "CN" },
    Lang { name: "Russian", code: "ru", culture: "ru-RU", country: "RU" },
    Lang { name: "Polish", code: "pl", culture: "pl-PL", country: "PL" },
    Lang { name: "Swedish", code: "sv", culture: "sv-SE", country: "SE" },
    Lang { name: "Turkish", code: "tr", culture: "tr-TR", country: "TR" },
    Lang { name: "Arabic", code: "ar", culture: "ar-SA", country: "SA" },
    Lang { name: "Hindi", code: "hi", culture: "hi-IN", country: "IN" },
];

pub fn lang(name: &str) -> Option<&'static Lang> {
    LANGS.iter().find(|l| l.name.eq_ignore_ascii_case(name))
}

/// (id, label, resolution range, short description)
pub static QUALITIES: &[(&str, &str, (u32, u32), &str)] = &[
    ("space", "Save space", (480, 720), "720p · about 1–2 GB per movie"),
    ("balanced", "Full HD", (720, 1080), "1080p · about 4–10 GB per movie"),
    ("best", "Best quality", (1080, 2160), "4K when available · 20–60 GB per movie"),
];

pub static MUSIC_QUALITIES: &[(&str, &str, &str, &str)] = &[
    // id, label, Lidarr profile name, description
    ("lossless", "Lossless", "Lossless", "FLAC · studio quality, ~30 MB per song"),
    ("high", "High quality", "Standard", "MP3/AAC up to 320 kbps, ~8 MB per song"),
    ("any", "Any quality", "Any", "Whatever is available first"),
];

//! Generates docker-compose.yml, env files and pre-seeded app configs from the user's choices.

use crate::catalog::{self, service};
use crate::model::{Config, RemoteAccess, Streaming, TargetKind, Torrent};
use std::fmt::Write as _;

pub struct GenFile {
    pub path: String,
    pub content: String,
    /// Only write when the file does not exist yet (keeps user changes / existing keys).
    pub if_missing: bool,
}

pub struct Generated {
    pub compose: String,
    pub files: Vec<GenFile>,
    pub dirs: Vec<String>,
}

/// Container hostname other containers should use to reach `id`.
/// Private network for the stack. Every container gets a fixed address so that apps living
/// inside the VPN (which can't resolve container names) can still reach the others.
pub const SUBNET: &str = "172.29.86.0/24";

pub fn ip(id: &str) -> String {
    const ORDER: &[&str] = &[
        "gluetun", "qbittorrent", "deluge", "transmission", "prowlarr", "flaresolverr", "sonarr", "radarr", "lidarr", "plex", "jellyfin", "emby", "maintainerr", "bazarr", "jackett",
        "jellyseerr", "overseerr", "ombi", "tautulli", "homepage", "portainer", "dozzle", "unpackerr", "recyclarr", "cloudflared",
    ];
    let n = ORDER.iter().position(|x| *x == id).unwrap_or(40) + 10;
    format!("172.29.86.{n}")
}

/// Services that live inside Gluetun's network namespace.
pub fn behind_vpn(c: &Config, id: &str) -> bool {
    c.has_vpn() && (id == c.torrent.id() || (c.prowlarr_behind_vpn() && (id == "prowlarr" || id == "flaresolverr")))
}

/// How Prowlarr reaches another service (by fixed IP when Prowlarr sits inside the VPN).
pub fn url_from_prowlarr(c: &Config, id: &str) -> String {
    let s = service(id);
    if c.prowlarr_behind_vpn() {
        if behind_vpn(c, id) {
            format!("http://127.0.0.1:{}", s.cport)
        } else {
            format!("http://{}:{}", ip(id), s.cport)
        }
    } else {
        internal_url(c, id)
    }
}

pub fn internal_host(c: &Config, id: &str) -> &'static str {
    let behind = behind_vpn(c, id);
    if behind {
        "gluetun"
    } else {
        service(id).id
    }
}

pub fn internal_url(c: &Config, id: &str) -> String {
    let s = service(id);
    format!("http://{}:{}", internal_host(c, id), s.cport)
}

/// The address a browser on the LAN would use.
pub fn browse_host(c: &Config) -> String {
    match c.target {
        TargetKind::Local => crate::util::local_ip(),
        TargetKind::Remote => {
            if c.bind_localhost_only() {
                "localhost".into()
            } else {
                c.remote.host.trim().to_string()
            }
        }
    }
}

pub fn public_url(c: &Config, id: &str) -> String {
    let s = service(id);
    if c.remote_access == RemoteAccess::Cloudflare && c.cf_expose.contains(id) && !c.cf_domain.trim().is_empty() {
        return format!("https://{}.{}", cf_sub(id), c.cf_domain.trim());
    }
    let port = c.host_port(id).unwrap_or(s.cport);
    format!("{}://{}:{}{}", if s.https { "https" } else { "http" }, browse_host(c), port, s.path)
}

pub fn cf_sub(id: &str) -> &str {
    match id {
        "homepage" => "dash",
        "qbittorrent" | "deluge" | "transmission" => "downloads",
        other => other,
    }
}

/// Services that may be published through Cloudflare (never the streaming server itself).
pub fn cf_candidates(c: &Config) -> Vec<&'static str> {
    c.services()
        .into_iter()
        .filter(|id| service(id).port.is_some())
        .filter(|id| !matches!(*id, "plex" | "jellyfin" | "emby" | "flaresolverr" | "jellyseerr" | "overseerr" | "ombi"))
        .collect()
}

pub fn cf_routes(c: &Config) -> Vec<(String, String, &'static str)> {
    let dom = c.cf_domain.trim();
    cf_candidates(c)
        .into_iter()
        .filter(|id| c.cf_expose.contains(*id))
        .map(|id| {
            let s = service(id);
            let svc = if s.https { format!("https://{}:{}", internal_host(c, id), s.cport) } else { internal_url(c, id) };
            (format!("{}.{}", cf_sub(id), if dom.is_empty() { "yourdomain.com" } else { dom }), svc, id)
        })
        .collect()
}

fn port_line(c: &Config, host: u16, cport: u16, proto: &str) -> String {
    let bind = if c.bind_localhost_only() { "127.0.0.1:" } else { "" };
    let p = if proto.is_empty() { String::new() } else { format!("/{proto}") };
    format!("      - \"{bind}{host}:{cport}{p}\"\n")
}

fn web_port(c: &Config, id: &str) -> String {
    match (c.host_port(id), service(id).port) {
        (Some(h), Some(_)) => port_line(c, h, service(id).cport, ""),
        _ => String::new(),
    }
}

fn env_quote(v: &str) -> String {
    if v.contains('\'') {
        format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "$$"))
    } else {
        format!("'{v}'")
    }
}

fn yaml_str(v: &str) -> String {
    format!("'{}'", v.replace('\'', "''"))
}

pub fn generate(c: &Config) -> Generated {
    let mut y = String::new();
    let mut files: Vec<GenFile> = vec![];
    let mut dirs: Vec<String> = vec![];
    let lsio = "    environment:\n      - PUID=${PUID}\n      - PGID=${PGID}\n      - TZ=${TZ}\n";
    let restart = "    restart: unless-stopped\n";
    let data = "      - ${DATA_DIR}:/data\n";
    let vpn = c.has_vpn();
    let tor = c.torrent.id();

    y.push_str("# Generated by StreamNest — edit freely, then run `docker compose up -d`.\n");
    y.push_str("name: streamnest\n\nservices:\n");

    // ----- Gluetun -----
    if vpn {
        let mut ports = String::new();
        ports.push_str(&web_port(c, tor));
        if c.prowlarr_behind_vpn() {
            ports.push_str(&web_port(c, "prowlarr"));
            ports.push_str(&web_port(c, "flaresolverr"));
        }
        let _ = write!(
            y,
            "  gluetun:\n    image: {}\n    container_name: gluetun\n    cap_add:\n      - NET_ADMIN\n    devices:\n      - /dev/net/tun:/dev/net/tun\n    env_file:\n      - ./gluetun.env\n",
            service("gluetun").image
        );
        if c.torrent == Torrent::Qbittorrent && c.vpn.port_forwarding && catalog::vpn(&c.vpn.provider).map(|p| p.port_forwarding).unwrap_or(false) {
            let qport = service("qbittorrent").cport;
            let cmd = format!(
                "VPN_PORT_FORWARDING_UP_COMMAND=/bin/sh -c 'wget -O- --retry-connrefused --post-data \"json={{\\\"listen_port\\\":{{{{PORTS}}}}}}\" http://127.0.0.1:{qport}/api/v2/app/setPreferences 2>&1'"
            );
            let _ = write!(y, "    environment:\n      - {}\n", yaml_str(&cmd));
        }
        let _ = write!(y, "    volumes:\n      - ./config/gluetun:/gluetun\n");
        if !ports.is_empty() {
            let _ = write!(y, "    ports:\n{ports}");
        }
        y.push_str(restart);
        y.push('\n');
        dirs.push("config/gluetun/auth".into());
        files.push(GenFile { path: "gluetun.env".into(), content: gluetun_env(c), if_missing: false });
        files.push(GenFile {
            path: "config/gluetun/auth/config.toml".into(),
            content: format!(
                "[[roles]]\nname = \"streamnest\"\nroutes = [\"GET /v1/publicip/ip\", \"GET /v1/vpn/status\", \"GET /v1/openvpn/status\", \"GET /v1/portforward\", \"GET /v1/openvpn/portforwarded\"]\nauth = \"apikey\"\napikey = \"{}\"\n",
                c.keys.gluetun
            ),
            if_missing: false,
        });
    }

    let vpn_net = "    network_mode: \"service:gluetun\"\n    depends_on:\n      gluetun:\n        condition: service_healthy\n";

    // ----- Torrent client -----
    {
        let s = service(tor);
        let _ = write!(y, "  {tor}:\n    image: {}\n    container_name: {tor}\n{lsio}", s.image);
        match c.torrent {
            Torrent::Qbittorrent => {
                let _ = writeln!(y, "      - WEBUI_PORT={}\n      - TORRENTING_PORT=6881", s.cport);
            }
            Torrent::Transmission => {
                let _ = writeln!(y, "      - USER=${{ADMIN_USER}}\n      - PASS=${{ADMIN_PASS}}\n      - PEERPORT=51413");
            }
            Torrent::Deluge => {
                y.push_str("      - DELUGE_LOGLEVEL=error\n");
            }
        }
        let _ = write!(y, "    volumes:\n      - ./config/{tor}:/config\n{data}");
        if vpn {
            y.push_str(vpn_net);
        } else {
            let peer = if c.torrent == Torrent::Transmission { 51413 } else { 6881 };
            let _ = write!(y, "    ports:\n{}{}{}", web_port(c, tor), port_line(c, peer, peer, "tcp"), port_line(c, peer, peer, "udp"));
        }
        y.push_str(restart);
        y.push('\n');
        dirs.push(format!("config/{tor}"));
        if c.torrent == Torrent::Qbittorrent {
            files.push(GenFile { path: "config/qbittorrent/qBittorrent/qBittorrent.conf".into(), content: qbit_conf(c), if_missing: true });
        }
    }

    // ----- *arr family -----
    let arr = |y: &mut String, files: &mut Vec<GenFile>, dirs: &mut Vec<String>, id: &str, key: &str, behind: bool| {
        let s = service(id);
        let _ = write!(y, "  {id}:\n    image: {}\n    container_name: {id}\n{lsio}    volumes:\n      - ./config/{id}:/config\n", s.image);
        if id != "prowlarr" {
            y.push_str(data);
        }
        if behind {
            y.push_str(vpn_net);
        } else {
            let _ = write!(y, "    ports:\n{}", web_port(c, id));
        }
        y.push_str(restart);
        y.push('\n');
        dirs.push(format!("config/{id}"));
        files.push(GenFile { path: format!("config/{id}/config.xml"), content: arr_config(s.name, s.cport, key), if_missing: true });
    };
    arr(&mut y, &mut files, &mut dirs, "prowlarr", &c.keys.prowlarr, c.prowlarr_behind_vpn());
    if c.use_flaresolverr() {
        // FlareSolverr must browse from the same IP as Prowlarr, or Cloudflare rejects the cookies.
        let net = if behind_vpn(c, "flaresolverr") { vpn_net.to_string() } else { format!("    ports:\n{}", web_port(c, "flaresolverr")) };
        let _ = write!(
            y,
            "  flaresolverr:\n    image: {}\n    container_name: flaresolverr\n    environment:\n      - LOG_LEVEL=info\n      - TZ=${{TZ}}\n{net}{restart}\n",
            service("flaresolverr").image,
        );
    }
    if c.use_sonarr() {
        arr(&mut y, &mut files, &mut dirs, "sonarr", &c.keys.sonarr, false);
    }
    if c.use_radarr() {
        arr(&mut y, &mut files, &mut dirs, "radarr", &c.keys.radarr, false);
    }
    if c.use_lidarr() {
        arr(&mut y, &mut files, &mut dirs, "lidarr", &c.keys.lidarr, false);
    }

    // ----- Streaming -----
    if let Some(id) = c.streaming.id() {
        let s = service(id);
        let _ = write!(y, "  {id}:\n    image: {}\n    container_name: {id}\n{lsio}", s.image);
        if c.streaming == Streaming::Plex {
            y.push_str("      - VERSION=docker\n      - PLEX_CLAIM=${PLEX_CLAIM}\n");
        }
        if c.streaming == Streaming::Jellyfin {
            let _ = writeln!(y, "      - JELLYFIN_PublishedServerUrl={}", public_url(c, "jellyfin"));
        }
        let _ = write!(y, "    volumes:\n      - ./config/{id}:/config\n{data}");
        if c.hw_accel {
            y.push_str("    devices:\n      - /dev/dri:/dev/dri\n");
        }
        let _ = write!(y, "    ports:\n{}", web_port(c, id));
        if c.streaming == Streaming::Jellyfin {
            y.push_str(&port_line(c, 7359, 7359, "udp"));
        }
        y.push_str(restart);
        y.push('\n');
        dirs.push(format!("config/{id}"));
    }

    // ----- Maintainerr -----
    if c.use_maintainerr() {
        let _ = write!(
            y,
            "  maintainerr:\n    image: {}\n    container_name: maintainerr\n    user: \"${{PUID}}:${{PGID}}\"\n    environment:\n      - TZ=${{TZ}}\n    volumes:\n      - ./config/maintainerr:/opt/data\n    ports:\n{}{restart}\n",
            service("maintainerr").image,
            web_port(c, "maintainerr")
        );
        dirs.push("config/maintainerr".into());
        files.push(GenFile { path: "MAINTAINERR-RULES.md".into(), content: maintainerr_doc(c), if_missing: false });
    }

    // ----- Extras -----
    for e in catalog::EXTRAS {
        if !c.extra(e.id) || e.id == "homepage" {
            continue;
        }
        let id = e.id;
        let s = service(id);
        match id {
            "bazarr" => {
                let _ = write!(y, "  bazarr:\n    image: {}\n    container_name: bazarr\n{lsio}    volumes:\n      - ./config/bazarr:/config\n{data}    ports:\n{}{restart}\n", s.image, web_port(c, id));
            }
            "jackett" | "ombi" | "tautulli" | "overseerr" => {
                let _ = write!(y, "  {id}:\n    image: {}\n    container_name: {id}\n{lsio}    volumes:\n      - ./config/{id}:/config\n    ports:\n{}{restart}\n", s.image, web_port(c, id));
            }
            "jellyseerr" => {
                let _ = write!(y, "  jellyseerr:\n    image: {}\n    container_name: jellyseerr\n    environment:\n      - TZ=${{TZ}}\n      - LOG_LEVEL=info\n    volumes:\n      - ./config/jellyseerr:/app/config\n    ports:\n{}{restart}\n", s.image, web_port(c, id));
            }
            "portainer" => {
                let _ = write!(y, "  portainer:\n    image: {}\n    container_name: portainer\n    volumes:\n      - /var/run/docker.sock:/var/run/docker.sock\n      - ./config/portainer:/data\n    ports:\n{}{restart}\n", s.image, web_port(c, id));
            }
            "dozzle" => {
                let _ = write!(y, "  dozzle:\n    image: {}\n    container_name: dozzle\n    volumes:\n      - /var/run/docker.sock:/var/run/docker.sock:ro\n    ports:\n{}{restart}\n", s.image, web_port(c, id));
            }
            "unpackerr" => {
                let _ = write!(y, "  unpackerr:\n    image: {}\n    container_name: unpackerr\n    user: \"${{PUID}}:${{PGID}}\"\n    volumes:\n{data}    environment:\n      - TZ=${{TZ}}\n", s.image);
                if c.use_sonarr() {
                    let _ = writeln!(y, "      - UN_SONARR_0_URL=http://sonarr:8989\n      - UN_SONARR_0_API_KEY={}\n      - UN_SONARR_0_PATHS_0=/data/torrents/tv", c.keys.sonarr);
                }
                if c.use_radarr() {
                    let _ = writeln!(y, "      - UN_RADARR_0_URL=http://radarr:7878\n      - UN_RADARR_0_API_KEY={}\n      - UN_RADARR_0_PATHS_0=/data/torrents/movies", c.keys.radarr);
                }
                if c.use_lidarr() {
                    let _ = writeln!(y, "      - UN_LIDARR_0_URL=http://lidarr:8686\n      - UN_LIDARR_0_API_KEY={}\n      - UN_LIDARR_0_PATHS_0=/data/torrents/music", c.keys.lidarr);
                }
                y.push_str(restart);
                y.push('\n');
            }
            "recyclarr" => {
                let _ = write!(y, "  recyclarr:\n    image: {}\n    container_name: recyclarr\n    user: \"${{PUID}}:${{PGID}}\"\n    environment:\n      - TZ=${{TZ}}\n      - CRON_SCHEDULE=@daily\n    volumes:\n      - ./config/recyclarr:/config\n{restart}\n", s.image);
                files.push(GenFile { path: "config/recyclarr/recyclarr.yml".into(), content: recyclarr_yml(c), if_missing: false });
            }
            _ => {}
        }
        dirs.push(format!("config/{id}"));
    }

    // ----- Homepage -----
    if c.use_homepage() {
        let hosts = format!("localhost:{p},127.0.0.1:{p},{}:{p}{}", browse_host(c), cf_host_suffix(c), p = c.host_port("homepage").unwrap_or(3000));
        let _ = write!(
            y,
            "  homepage:\n    image: {}\n    container_name: homepage\n    environment:\n      - PUID=${{PUID}}\n      - PGID=${{PGID}}\n      - HOMEPAGE_ALLOWED_HOSTS={}\n    volumes:\n      - ./config/homepage:/app/config\n      - /var/run/docker.sock:/var/run/docker.sock:ro\n    ports:\n{}{restart}\n",
            service("homepage").image,
            hosts,
            web_port(c, "homepage")
        );
        dirs.push("config/homepage".into());
        for (name, content) in homepage_files(c) {
            files.push(GenFile { path: format!("config/homepage/{name}"), content, if_missing: false });
        }
    }

    // ----- Remote access -----
    match c.remote_access {
        RemoteAccess::Cloudflare => {
            let _ = write!(
                y,
                "  cloudflared:\n    image: {}\n    container_name: cloudflared\n    command: tunnel --no-autoupdate run\n    environment:\n      - TUNNEL_TOKEN=${{CF_TUNNEL_TOKEN}}\n{restart}\n",
                service("cloudflared").image
            );
        }
        RemoteAccess::Tailscale if c.tailscale_container() => {
            let _ = write!(
                y,
                "  tailscale:\n    image: {}\n    container_name: tailscale\n    hostname: streamnest\n    network_mode: host\n    cap_add:\n      - NET_ADMIN\n      - SYS_MODULE\n    devices:\n      - /dev/net/tun:/dev/net/tun\n    environment:\n      - TS_AUTHKEY=${{TS_AUTHKEY}}\n      - TS_STATE_DIR=/var/lib/tailscale\n      - TS_USERSPACE=false\n    volumes:\n      - ./config/tailscale:/var/lib/tailscale\n{restart}\n",
                service("tailscale").image
            );
            dirs.push("config/tailscale".into());
        }
        _ => {}
    }

    // ----- .env -----
    let mut env = String::new();
    env.push_str("# StreamNest settings. Keep this file private: it contains passwords.\n");
    let _ = writeln!(env, "PUID={}\nPGID={}\nTZ={}\nDATA_DIR={}", c.puid, c.pgid, c.tz.trim(), env_quote(c.data_dir.trim()));
    let _ = writeln!(env, "ADMIN_USER={}\nADMIN_PASS={}", env_quote(c.admin_user.trim()), env_quote(&c.admin_pass));
    if c.streaming == Streaming::Plex {
        let _ = writeln!(env, "PLEX_CLAIM={}", env_quote(c.plex_claim.trim()));
    }
    if c.remote_access == RemoteAccess::Cloudflare {
        let _ = writeln!(env, "CF_TUNNEL_TOKEN={}", env_quote(c.cf_token.trim()));
    }
    if c.remote_access == RemoteAccess::Tailscale {
        let _ = writeln!(env, "TS_AUTHKEY={}", env_quote(c.ts_authkey.trim()));
    }
    files.insert(0, GenFile { path: ".env".into(), content: env, if_missing: false });
    files.insert(0, GenFile { path: "docker-compose.yml".into(), content: y.clone(), if_missing: false });
    files.push(GenFile { path: "STREAMNEST.md".into(), content: readme(c), if_missing: false });

    // ----- media folders (TRaSH layout => hardlinks, no double disk usage) -----
    let d = c.data_dir.trim().trim_end_matches('/').to_string();
    for sub in ["torrents/incomplete"] {
        dirs.push(format!("{d}/{sub}"));
    }
    let mut kinds = vec![];
    if c.movies {
        kinds.push("movies");
    }
    if c.tv {
        kinds.push("tv");
    }
    if c.music {
        kinds.push("music");
    }
    for k in kinds {
        dirs.push(format!("{d}/torrents/{k}"));
        dirs.push(format!("{d}/media/{k}"));
    }

    let y = attach_network(&y);
    if let Some(f) = files.iter_mut().find(|f| f.path == "docker-compose.yml") {
        f.content = y.clone();
    }
    Generated { compose: y, files, dirs }
}

fn cf_host_suffix(c: &Config) -> String {
    if c.remote_access == RemoteAccess::Cloudflare && !c.cf_domain.trim().is_empty() {
        format!(",dash.{}", c.cf_domain.trim())
    } else {
        String::new()
    }
}

pub fn gluetun_env(c: &Config) -> String {
    let mut s = String::from("# Gluetun VPN settings (generated by StreamNest)\n");
    if let Some(p) = catalog::vpn(&c.vpn.provider) {
        let _ = writeln!(s, "VPN_SERVICE_PROVIDER={}\nVPN_TYPE={}", env_quote(p.gluetun), p.vpn_type);
        for f in p.fields {
            if let Some(v) = c.vpn.values.get(f.env) {
                if !v.trim().is_empty() {
                    let _ = writeln!(s, "{}={}", f.env, env_quote(v.trim()));
                }
            }
        }
        for (k, v) in p.fixed {
            if !c.vpn.values.get(*k).map(|v| !v.trim().is_empty()).unwrap_or(false) {
                let _ = writeln!(s, "{k}={}", env_quote(v));
            }
        }
        if !p.country_env.is_empty() && !c.vpn.countries.trim().is_empty() {
            let _ = writeln!(s, "{}={}", p.country_env, env_quote(c.vpn.countries.trim()));
        }
        if p.port_forwarding && c.vpn.port_forwarding {
            s.push_str("VPN_PORT_FORWARDING=on\n");
            if p.id == "protonvpn" {
                s.push_str("PORT_FORWARD_ONLY=on\n");
            }
        }
    }
    let _ = writeln!(s, "TZ={}", c.tz.trim());
    s.push_str("FIREWALL_OUTBOUND_SUBNETS=172.16.0.0/12,192.168.0.0/16\n");
    s.push_str("HTTP_CONTROL_SERVER_ADDRESS=:8000\n");
    s.push_str("UPDATER_PERIOD=24h\n");
    s
}

fn arr_config(name: &str, port: u16, key: &str) -> String {
    format!(
        "<Config>\n  <BindAddress>*</BindAddress>\n  <Port>{port}</Port>\n  <SslPort>{}</SslPort>\n  <EnableSsl>False</EnableSsl>\n  <LaunchBrowser>False</LaunchBrowser>\n  <ApiKey>{key}</ApiKey>\n  <AuthenticationMethod>Forms</AuthenticationMethod>\n  <AuthenticationRequired>Enabled</AuthenticationRequired>\n  <Branch>main</Branch>\n  <LogLevel>info</LogLevel>\n  <UrlBase></UrlBase>\n  <InstanceName>{name}</InstanceName>\n  <AnalyticsEnabled>False</AnalyticsEnabled>\n  <UpdateMechanism>Docker</UpdateMechanism>\n</Config>\n",
        port as u32 + 1
    )
}

fn qbit_conf(c: &Config) -> String {
    let user = c.admin_user.trim();
    let hash = crate::util::qbit_password_hash(&c.admin_pass);
    // No interface binding needed: behind Gluetun the client lives in the VPN's network namespace (built-in kill switch).
    let iface = "";
    format!(
        "[AutoRun]\nenabled=false\n\n[BitTorrent]\nSession\\DefaultSavePath=/data/torrents\nSession\\TempPath=/data/torrents/incomplete\nSession\\TempPathEnabled=true\nSession\\DisableAutoTMMByDefault=false\nSession\\Port=6881\nSession\\QueueingSystemEnabled=true\nSession\\MaxActiveDownloads=5\nSession\\GlobalMaxRatio=2\n{iface}\n[LegalNotice]\nAccepted=true\n\n[Preferences]\nConnection\\PortRangeMin=6881\nDownloads\\SavePath=/data/torrents\nDownloads\\TempPath=/data/torrents/incomplete\nWebUI\\Address=*\nWebUI\\Port={}\nWebUI\\Username={user}\nWebUI\\Password_PBKDF2=\"{hash}\"\nWebUI\\LocalHostAuth=false\nWebUI\\HostHeaderValidation=false\nWebUI\\CSRFProtection=false\nWebUI\\AuthSubnetWhitelistEnabled=false\nWebUI\\UseUPnP=false\n",
        service("qbittorrent").cport
    )
}

fn recyclarr_yml(c: &Config) -> String {
    let mut s = String::from("# Recyclarr — syncs TRaSH-Guides quality settings. Docs: https://recyclarr.dev\n");
    if c.use_sonarr() {
        let _ = write!(
            s,
            "sonarr:\n  main:\n    base_url: http://sonarr:8989\n    api_key: {}\n    include:\n      - template: sonarr-quality-definition-series\n      - template: sonarr-v4-quality-profile-web-1080p\n      - template: sonarr-v4-custom-formats-web-1080p\n",
            c.keys.sonarr
        );
    }
    if c.use_radarr() {
        let _ = write!(
            s,
            "radarr:\n  main:\n    base_url: http://radarr:7878\n    api_key: {}\n    include:\n      - template: radarr-quality-definition\n      - template: radarr-quality-profile-hd-bluray-web\n      - template: radarr-custom-formats-hd-bluray-web\n",
            c.keys.radarr
        );
    }
    s
}

/// Homepage dashboard config with live widgets (we know every API key).
pub fn homepage_files(c: &Config) -> Vec<(&'static str, String)> {
    let mut groups: Vec<(&str, Vec<String>)> = vec![("Watch", vec![]), ("Automation", vec![]), ("Downloads", vec![]), ("System", vec![])];
    let mut add = |g: usize, id: &str, widget: String| {
        let s = service(id);
        let mut e = format!(
            "    - {}:\n        icon: {}.png\n        href: {}\n        description: {}\n        server: local\n        container: {}\n",
            s.name, id, public_url(c, id), s.tagline, id
        );
        if !widget.is_empty() {
            e.push_str("        widget:\n");
            e.push_str(&widget);
        }
        groups[g].1.push(e);
    };
    let w = |ty: &str, id: &str, extra: &str| format!("          type: {ty}\n          url: {}\n{extra}", internal_url(c, id));
    match c.streaming {
        Streaming::Jellyfin => add(0, "jellyfin", if c.keys.jellyfin.is_empty() { String::new() } else { w("jellyfin", "jellyfin", &format!("          key: {}\n          enableBlocks: true\n", c.keys.jellyfin)) }),
        Streaming::Emby => add(0, "emby", if c.keys.emby.is_empty() { String::new() } else { w("emby", "emby", &format!("          key: {}\n          enableBlocks: true\n", c.keys.emby)) }),
        Streaming::Plex => add(0, "plex", if c.keys.plex_token.is_empty() { String::new() } else { w("plex", "plex", &format!("          key: {}\n", c.keys.plex_token)) }),
        Streaming::None => {}
    }
    for id in ["jellyseerr", "overseerr", "ombi", "tautulli"] {
        if c.extra(id) {
            add(0, id, String::new());
        }
    }
    if c.use_sonarr() {
        add(1, "sonarr", w("sonarr", "sonarr", &format!("          key: {}\n", c.keys.sonarr)));
    }
    if c.use_radarr() {
        add(1, "radarr", w("radarr", "radarr", &format!("          key: {}\n", c.keys.radarr)));
    }
    if c.use_lidarr() {
        add(1, "lidarr", w("lidarr", "lidarr", &format!("          key: {}\n", c.keys.lidarr)));
    }
    if c.extra("bazarr") {
        add(1, "bazarr", String::new());
    }
    if c.use_maintainerr() {
        add(1, "maintainerr", String::new());
    }
    add(2, "prowlarr", w("prowlarr", "prowlarr", &format!("          key: {}\n", c.keys.prowlarr)));
    let tor = c.torrent.id();
    let tw = match c.torrent {
        Torrent::Qbittorrent => w("qbittorrent", tor, &format!("          username: {}\n          password: {}\n", yaml_str(c.admin_user.trim()), yaml_str(&c.admin_pass))),
        Torrent::Deluge => w("deluge", tor, &format!("          password: {}\n", yaml_str(&c.admin_pass))),
        Torrent::Transmission => w("transmission", tor, &format!("          username: {}\n          password: {}\n          rpcUrl: /transmission/\n", yaml_str(c.admin_user.trim()), yaml_str(&c.admin_pass))),
    };
    add(2, tor, tw);
    if c.extra("jackett") {
        add(2, "jackett", String::new());
    }
    for id in ["portainer", "dozzle"] {
        if c.extra(id) {
            add(3, id, String::new());
        }
    }
    if c.has_vpn() {
        let s = service("gluetun");
        groups[3].1.insert(0, format!(
            "    - {}:\n        icon: gluetun.png\n        description: {}\n        server: local\n        container: gluetun\n        widget:\n          type: gluetun\n          url: http://gluetun:8000\n          key: {}\n",
            s.name, s.tagline, c.keys.gluetun
        ));
    }

    let mut services = String::new();
    for (g, items) in groups {
        if items.is_empty() {
            continue;
        }
        let _ = writeln!(services, "- {g}:");
        for i in items {
            services.push_str(&i);
        }
    }
    let settings = "title: StreamNest\ntheme: dark\ncolor: violet\nheaderStyle: clean\nhideVersion: true\nstatusStyle: dot\nlayout:\n  Watch:\n    style: row\n    columns: 3\n  Automation:\n    style: row\n    columns: 3\n  Downloads:\n    style: row\n    columns: 3\n  System:\n    style: row\n    columns: 3\n".to_string();
    let widgets = "- resources:\n    cpu: true\n    memory: true\n    disk: /\n- datetime:\n    text_size: xl\n    format:\n      timeStyle: short\n".to_string();
    let docker = "local:\n  socket: /var/run/docker.sock\n".to_string();
    vec![
        ("settings.yaml", settings),
        ("services.yaml", services),
        ("widgets.yaml", widgets),
        ("docker.yaml", docker),
        ("bookmarks.yaml", "[]\n".into()),
    ]
}

fn maintainerr_doc(c: &Config) -> String {
    let mut s = String::from("# Your Maintainerr cleanup rules\n\nOpen Maintainerr, go to **Rules → Add rule**, and recreate each rule below.\n\n");
    for p in catalog::CLEANUP_PRESETS {
        let Some(r) = c.cleanup_rule(p.id) else { continue };
        if !r.enabled {
            continue;
        }
        if p.kind == catalog::MediaKind::Movies && !c.use_radarr() || p.kind == catalog::MediaKind::Shows && !c.use_sonarr() {
            continue;
        }
        let _ = writeln!(s, "## {}\n{}\n\n- {}\n", p.title, p.desc.replace("this many", &r.days.to_string()), p.rule.replace("{d}", &r.days.to_string()));
    }
    s
}

fn readme(c: &Config) -> String {
    let mut s = String::from("# StreamNest\n\nThis folder holds your whole media stack.\n\n- Start everything: `docker compose up -d`\n- Stop everything: `docker compose down`\n- Update images: `docker compose pull && docker compose up -d`\n\n## Your services\n\n| Service | Address |\n|---|---|\n");
    for id in c.services() {
        if service(id).port.is_some() {
            let _ = writeln!(s, "| {} | {} |", service(id).name, public_url(c, id));
        }
    }
    let _ = writeln!(s, "\nAll web apps use the admin account you chose in StreamNest (user `{}`).", c.admin_user.trim());
    s.push_str("\n## Folders\n\n- `config/` — settings of every app (back this up)\n- `data/torrents` — downloads in progress / seeding\n- `data/media` — your library (movies, tv, music)\n\nDownloads and library live on the same disk so files are hardlinked, not copied.\n");
    s
}

/// Put every service that has its own network stack on the private network with a fixed IP.
fn attach_network(y: &str) -> String {
    let mut out = String::new();
    let mut current: Option<String> = None;
    let mut own_net = true;
    for line in y.lines() {
        let is_header = line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_header {
            current = Some(line.trim().trim_end_matches(':').to_string());
            own_net = true;
        }
        if line.trim_start().starts_with("network_mode:") {
            own_net = false;
        }
        if line == "    restart: unless-stopped" {
            if let Some(id) = &current {
                if own_net {
                    out.push_str(&format!("    networks:\n      streamnest:\n        ipv4_address: {}\n", ip(id)));
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&format!("\nnetworks:\n  streamnest:\n    name: streamnest\n    ipam:\n      config:\n        - subnet: {SUBNET}\n"));
    out
}

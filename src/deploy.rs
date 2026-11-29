//! The install pipeline: write files, start containers, then wire every app together through their APIs.

use crate::api::{self, find_impl, set_field, Api, Endpoints};
use crate::catalog::{self, service};
use crate::compose::{self, internal_host, internal_url};
use crate::model::{Config, Streaming, Torrent};
use crate::target::Target;
use crate::util::{gen_key, url_encode, Shared};
use eframe::egui;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    Pending,
    Running,
    Ok,
    Warn,
    Fail,
}

#[derive(Clone)]
pub struct Step {
    pub id: &'static str,
    pub title: String,
    pub status: Status,
    pub detail: String,
}

#[derive(Clone, Default)]
pub struct Results {
    pub vpn_ip: String,
    pub indexers: Vec<(String, bool, String)>,
    pub notes: Vec<String>,
}

#[derive(Default)]
pub struct DeployState {
    pub steps: Vec<Step>,
    pub logs: Vec<String>,
    pub running: bool,
    pub finished: bool,
    pub failed: bool,
    pub started: Option<Instant>,
    pub ended: Option<Instant>,
    pub results: Results,
    /// Config with final keys, to merge back into the app when finished.
    pub final_config: Option<Config>,
}

impl DeployState {
    pub fn progress(&self) -> f32 {
        if self.steps.is_empty() {
            return 0.0;
        }
        let done = self.steps.iter().filter(|s| matches!(s.status, Status::Ok | Status::Warn | Status::Fail)).count() as f32;
        let running = self.steps.iter().any(|s| s.status == Status::Running) as u8 as f32 * 0.5;
        ((done + running) / self.steps.len() as f32).clamp(0.0, 1.0)
    }
    pub fn current(&self) -> Option<&Step> {
        self.steps.iter().find(|s| s.status == Status::Running)
    }
}

pub fn plan(c: &Config) -> Vec<Step> {
    let mut v: Vec<(&'static str, String)> = vec![
        ("connect", format!("Connecting to {}", if c.target == crate::model::TargetKind::Local { "this computer".to_string() } else { c.remote.host.clone() })),
        ("docker", "Checking Docker".into()),
        ("files", "Writing your configuration".into()),
        ("pull", "Downloading apps".into()),
        ("start", "Starting containers".into()),
        ("health", "Waiting for apps to wake up".into()),
    ];
    if c.has_vpn() {
        v.push(("vpn", "Verifying the VPN tunnel".into()));
    }
    v.push(("downloader", format!("Setting up {}", service(c.torrent.id()).name)));
    v.push(("prowlarr", "Connecting your sources in Prowlarr".into()));
    if c.any_arr() {
        v.push(("arrs", "Wiring Sonarr / Radarr / Lidarr".into()));
    }
    if c.use_sonarr() || c.use_radarr() || (c.extra("bazarr") && !c.prefs.subs.is_empty()) {
        v.push(("prefs", "Applying your language & quality choices".into()));
    }
    if c.streaming != Streaming::None {
        v.push(("streaming", format!("Preparing {}", service(c.streaming.id().unwrap_or("jellyfin")).name)));
    }
    if c.use_homepage() {
        v.push(("dashboard", "Building your status dashboard".into()));
    }
    v.into_iter().map(|(id, title)| Step { id, title, status: Status::Pending, detail: String::new() }).collect()
}

struct Ctx {
    st: Shared<DeployState>,
    ui: egui::Context,
}

impl Ctx {
    fn log(&self, s: impl Into<String>) {
        let s = s.into();
        let mut st = self.st.lock().unwrap();
        st.logs.push(s);
        if st.logs.len() > 4000 {
            st.logs.drain(0..1000);
        }
        drop(st);
        self.ui.request_repaint();
    }
    fn begin(&self, id: &str) {
        let mut st = self.st.lock().unwrap();
        if let Some(s) = st.steps.iter_mut().find(|s| s.id == id) {
            s.status = Status::Running;
            let t = s.title.clone();
            st.logs.push(format!("▸ {t}"));
        }
        drop(st);
        self.ui.request_repaint();
    }
    fn end(&self, id: &str, status: Status, detail: impl Into<String>) {
        let detail = detail.into();
        let mut st = self.st.lock().unwrap();
        if let Some(s) = st.steps.iter_mut().find(|s| s.id == id) {
            s.status = status;
            s.detail = detail.clone();
        }
        if !detail.is_empty() {
            let mark = match status {
                Status::Ok => "✔",
                Status::Warn => "⚠",
                Status::Fail => "✖",
                _ => "·",
            };
            st.logs.push(format!("  {mark} {detail}"));
        }
        drop(st);
        self.ui.request_repaint();
    }
    fn note(&self, s: impl Into<String>) {
        self.st.lock().unwrap().results.notes.push(s.into());
    }
}

pub fn start(cfg: Config, st: Shared<DeployState>, ui: egui::Context) {
    {
        let mut s = st.lock().unwrap();
        *s = DeployState { steps: plan(&cfg), running: true, started: Some(Instant::now()), ..Default::default() };
    }
    std::thread::spawn(move || {
        let cx = Ctx { st: st.clone(), ui: ui.clone() };
        let res = run(cfg, &cx);
        let mut s = st.lock().unwrap();
        s.running = false;
        s.finished = true;
        s.ended = Some(Instant::now());
        match res {
            Ok(c) => s.final_config = Some(c),
            Err(e) => {
                s.failed = true;
                s.logs.push(format!("✖ Installation stopped: {e}"));
            }
        }
        drop(s);
        ui.request_repaint();
    });
}

fn fail(cx: &Ctx, id: &str, e: String) -> Result<Config, String> {
    cx.end(id, Status::Fail, e.clone());
    Err(e)
}

fn extract_xml_key(xml: &str) -> Option<String> {
    let a = xml.find("<ApiKey>")? + 8;
    let b = xml[a..].find("</ApiKey>")? + a;
    let k = xml[a..b].trim().to_string();
    if k.len() >= 16 {
        Some(k)
    } else {
        None
    }
}

fn run(mut c: Config, cx: &Ctx) -> Result<Config, String> {
    let target = Target::from_config(&c);

    // 1. connect
    cx.begin("connect");
    match target.test() {
        Ok(s) => cx.end("connect", Status::Ok, format!("Connected · {s}")),
        Err(e) => return fail(cx, "connect", e),
    }

    // 2. docker
    cx.begin("docker");
    match target.docker(&["compose", "version", "--short"]) {
        Ok(o) if o.ok() => {
            let info = target.docker(&["info", "--format", "{{.ServerVersion}}"]);
            match info {
                Ok(i) if i.ok() => cx.end("docker", Status::Ok, format!("Docker {} · Compose {}", i.stdout.trim(), o.stdout.trim())),
                Ok(i) => {
                    let t = i.text();
                    let hint = if t.contains("permission denied") {
                        "Docker is installed but your user can't use it. Run: sudo usermod -aG docker $USER, then log out and back in."
                    } else {
                        "Docker is installed but not running. Start Docker (or OrbStack) and try again."
                    };
                    return fail(cx, "docker", hint.into());
                }
                Err(e) => return fail(cx, "docker", e),
            }
        }
        Ok(o) => return fail(cx, "docker", format!("Docker Compose is missing: {}", crate::util::truncate(&o.text(), 160))),
        Err(e) => return fail(cx, "docker", e),
    }

    // 3. files
    cx.begin("files");
    for (id, slot) in [("sonarr", 0), ("radarr", 1), ("lidarr", 2), ("prowlarr", 3)] {
        let existing = target.read_file(&format!("config/{id}/config.xml")).and_then(|x| extract_xml_key(&x));
        let k = match slot {
            0 => &mut c.keys.sonarr,
            1 => &mut c.keys.radarr,
            2 => &mut c.keys.lidarr,
            _ => &mut c.keys.prowlarr,
        };
        if let Some(e) = existing {
            *k = e;
        } else if k.is_empty() {
            *k = gen_key();
        }
    }
    if c.keys.gluetun.is_empty() {
        c.keys.gluetun = gen_key();
    }
    for (id, old, new) in free_ports(&mut c) {
        cx.log(format!("  · port {old} is busy, {} will use {new}", service(&id).name));
    }
    let g = compose::generate(&c);
    if let Err(e) = target.mkdirs(&g.dirs) {
        return fail(cx, "files", e);
    }
    let mut written = 0;
    for f in &g.files {
        if f.if_missing && target.exists(&f.path) {
            cx.log(format!("  · kept existing {}", f.path));
            continue;
        }
        if let Err(e) = target.write_file(&f.path, f.content.as_bytes()) {
            return fail(cx, "files", e);
        }
        written += 1;
    }
    cx.end("files", Status::Ok, format!("{written} files and {} folders ready", g.dirs.len()));

    // 4. pull
    cx.begin("pull");
    let total = c.services().len();
    let mut pulled = 0usize;
    let code = target.docker_stream(&["compose", "pull"], |line| {
        let l = line.to_ascii_lowercase();
        if l.contains("pulled") {
            pulled += 1;
            cx.log(format!("  ⬇ {line}"));
            let mut st = cx.st.lock().unwrap();
            if let Some(s) = st.steps.iter_mut().find(|s| s.id == "pull") {
                s.detail = format!("{pulled} of {total} apps downloaded");
            }
        } else if l.contains("error") || l.contains("denied") || l.contains("not found") || l.contains("pulling") && !l.contains("fs layer") {
            cx.log(format!("  {line}"));
        }
    });
    match code {
        Ok(0) => cx.end("pull", Status::Ok, format!("{total} apps downloaded")),
        Ok(n) => return fail(cx, "pull", format!("Downloading images failed (exit {n}). Check your internet connection and the log.")),
        Err(e) => return fail(cx, "pull", e),
    }

    // 5. start
    cx.begin("start");
    let code = target.docker_stream(&["compose", "up", "-d", "--remove-orphans"], |line| cx.log(format!("  {line}")));
    match code {
        Ok(0) => cx.end("start", Status::Ok, format!("{total} containers running")),
        Ok(n) => {
            let hint = "Starting failed. A port may already be used by another app, or the VPN settings are wrong — see the log.";
            return fail(cx, "start", format!("{hint} (exit {n})"));
        }
        Err(e) => return fail(cx, "start", e),
    }

    // 6. health
    cx.begin("health");
    let mut ep = match Endpoints::new(&c) {
        Ok(e) => e,
        Err(e) => return fail(cx, "health", e),
    };
    let deadline = Instant::now() + Duration::from_secs(240);
    let mut waiting: Vec<&'static str> = c.services().into_iter().filter(|id| service(id).port.is_some()).collect();
    while !waiting.is_empty() && Instant::now() < deadline {
        waiting.retain(|id| {
            let Some(b) = ep.base(&c, id) else { return false };
            !Api::new(&b).alive("/")
        });
        {
            let mut st = cx.st.lock().unwrap();
            if let Some(s) = st.steps.iter_mut().find(|s| s.id == "health") {
                s.detail = if waiting.is_empty() { String::new() } else { format!("Waiting for {}", waiting.iter().map(|i| service(i).name).collect::<Vec<_>>().join(", ")) };
            }
        }
        cx.ui.request_repaint();
        if !waiting.is_empty() {
            std::thread::sleep(Duration::from_secs(3));
        }
    }
    if waiting.is_empty() {
        cx.end("health", Status::Ok, "Every app answers");
    } else {
        cx.end("health", Status::Warn, format!("Still starting: {} — they usually finish within a few minutes.", waiting.iter().map(|i| service(i).name).collect::<Vec<_>>().join(", ")));
    }

    // 7. vpn
    if c.has_vpn() {
        cx.begin("vpn");
        let mut ok = false;
        for _ in 0..40 {
            let o = target.docker(&["exec", "gluetun", "wget", "-qO-", "--header", &format!("X-API-Key: {}", c.keys.gluetun), "http://127.0.0.1:8000/v1/publicip/ip"]);
            if let Ok(o) = o {
                if let Ok(v) = serde_json::from_str::<Value>(o.stdout.trim()) {
                    let ip = v.get("public_ip").and_then(|x| x.as_str()).unwrap_or("").to_string();
                    if !ip.is_empty() {
                        let place = [v.get("city"), v.get("country")].iter().filter_map(|x| x.and_then(|x| x.as_str())).collect::<Vec<_>>().join(", ");
                        cx.st.lock().unwrap().results.vpn_ip = format!("{ip} {place}").trim().to_string();
                        cx.end("vpn", Status::Ok, format!("Protected · public IP {ip} {}", if place.is_empty() { String::new() } else { format!("({place})") }));
                        ok = true;
                        break;
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(3));
        }
        if !ok {
            let logs = target.docker(&["logs", "--tail", "15", "gluetun"]).map(|o| o.text()).unwrap_or_default();
            for l in logs.lines() {
                cx.log(format!("  gluetun │ {l}"));
            }
            cx.end("vpn", Status::Warn, "The VPN hasn't connected yet. Downloads stay paused until it does (kill switch). Double-check the VPN keys.");
        }
    }

    // 8. downloader
    cx.begin("downloader");
    match setup_downloader(&c, &ep, &target, cx) {
        Ok(m) => cx.end("downloader", Status::Ok, m),
        Err(e) => cx.end("downloader", Status::Warn, e),
    }

    // 9. prowlarr
    cx.begin("prowlarr");
    match setup_prowlarr(&c, &ep, cx) {
        Ok(m) => cx.end("prowlarr", Status::Ok, m),
        Err(e) => cx.end("prowlarr", Status::Warn, e),
    }

    // 10. arrs
    if c.any_arr() {
        cx.begin("arrs");
        let mut msgs = vec![];
        let mut warn = false;
        for (id, on) in [("sonarr", c.use_sonarr()), ("radarr", c.use_radarr()), ("lidarr", c.use_lidarr())] {
            if !on {
                continue;
            }
            match setup_arr(&c, &ep, id, cx) {
                Ok(m) => msgs.push(format!("{}: {m}", service(id).name)),
                Err(e) => {
                    warn = true;
                    msgs.push(format!("{}: {e}", service(id).name));
                }
            }
        }
        cx.end("arrs", if warn { Status::Warn } else { Status::Ok }, msgs.join(" · "));
    }

    // 10b. language & quality preferences
    if c.use_sonarr() || c.use_radarr() || (c.extra("bazarr") && !c.prefs.subs.is_empty()) {
        cx.begin("prefs");
        let mut msgs = vec![];
        let mut warn = false;
        for (id, on) in [("sonarr", c.use_sonarr()), ("radarr", c.use_radarr())] {
            if !on {
                continue;
            }
            match apply_video_prefs(&c, &ep, id, cx) {
                Ok(m) => msgs.push(format!("{}: {m}", service(id).name)),
                Err(e) => {
                    warn = true;
                    msgs.push(format!("{}: {e}", service(id).name));
                }
            }
        }
        if c.extra("bazarr") && !c.prefs.subs.is_empty() {
            match setup_bazarr(&mut c, &ep, &target, cx) {
                Ok(m) => msgs.push(format!("Bazarr: {m}")),
                Err(e) => {
                    warn = true;
                    msgs.push(format!("Bazarr: {e}"));
                }
            }
        }
        cx.end("prefs", if warn { Status::Warn } else { Status::Ok }, msgs.join(" · "));
    }

    // 11. streaming
    if c.streaming != Streaming::None {
        cx.begin("streaming");
        let r = match c.streaming {
            Streaming::Jellyfin => setup_jellyfin_like(&mut c, &ep, cx, false),
            Streaming::Emby => setup_jellyfin_like(&mut c, &ep, cx, true),
            Streaming::Plex => setup_plex(&mut c, &ep, &target, cx),
            Streaming::None => Ok(String::new()),
        };
        match r {
            Ok(m) => cx.end("streaming", Status::Ok, m),
            Err(e) => cx.end("streaming", Status::Warn, e),
        }
    }

    // 12. dashboard
    if c.use_homepage() {
        cx.begin("dashboard");
        let mut err = None;
        for (name, content) in compose::homepage_files(&c) {
            if let Err(e) = target.write_file(&format!("config/homepage/{name}"), content.as_bytes()) {
                err = Some(e);
            }
        }
        match err {
            None => cx.end("dashboard", Status::Ok, format!("Live at {}", compose::public_url(&c, "homepage"))),
            Some(e) => cx.end("dashboard", Status::Warn, e),
        }
    }

    // follow-up notes
    if c.use_maintainerr() {
        cx.note("Maintainerr: open it, connect your media server, then add the cleanup rules listed in MAINTAINERR-RULES.md (in your StreamNest folder).");
    }
    if c.extra("bazarr") {
        cx.note("Bazarr: open it → Settings → Languages to pick subtitle languages, and Settings → Sonarr/Radarr (use host 'sonarr' / 'radarr' and the API keys shown in StreamNest).");
    }
    if c.extra("jellyseerr") || c.extra("overseerr") {
        cx.note("Requests app: open it once and sign in with your media server account; it will find Sonarr and Radarr at http://sonarr:8989 and http://radarr:7878.");
    }
    if c.remote_access == crate::model::RemoteAccess::Cloudflare {
        cx.note("Cloudflare: add the public hostnames shown in StreamNest to your tunnel, and protect them with a Cloudflare Access policy.");
    }
    c.installed = true;
    let _ = ep.tunnel_alive();
    Ok(c)
}

fn wait_ready(api: &Api, path: &str, secs: u64) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(secs);
    let mut last = String::new();
    while Instant::now() < deadline {
        match api.get(path) {
            Ok(v) => return Ok(v),
            Err(e) => last = e,
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    Err(format!("not ready ({last})"))
}

fn set_auth(api: &Api, ver: &str, c: &Config) -> Result<(), String> {
    let mut host = api.get(&format!("/api/{ver}/config/host"))?;
    host["authenticationMethod"] = json!("forms");
    // Recent *arr versions refuse "disabled for local addresses" without an Allowed Hosts list.
    host["authenticationRequired"] = json!("enabled");
    host["username"] = json!(c.admin_user.trim());
    host["password"] = json!(c.admin_pass);
    host["passwordConfirmation"] = json!(c.admin_pass);
    let id = host.get("id").and_then(|i| i.as_i64()).unwrap_or(1);
    api.put(&format!("/api/{ver}/config/host/{id}"), &host).map(|_| ())
}

// ----- download client -----

fn setup_downloader(c: &Config, ep: &Endpoints, target: &Target, cx: &Ctx) -> Result<String, String> {
    let tor = c.torrent.id();
    let base = ep.base(c, tor).ok_or("no address")?;
    let user = c.admin_user.trim();
    match c.torrent {
        Torrent::Qbittorrent => {
            let api = Api::new(&base).header("Referer", &base);
            let mut last = String::new();
            for _ in 0..10 {
                match api.post_form("/api/v2/auth/login", &[("username", user), ("password", &c.admin_pass)]) {
                    // qBittorrent < 5.1 answers "Ok."; newer versions answer 204 + a session cookie.
                    Ok((b, ck)) if b.contains("Ok") || (b.trim().is_empty() && ck.as_deref().map(|c| c.contains("SID")).unwrap_or(false)) => {
                        return Ok("Signed in with your admin account; downloads go to data/torrents".into())
                    }
                    Ok((b, _)) => last = b,
                    Err(e) => last = e,
                }
                std::thread::sleep(Duration::from_secs(3));
            }
            // An older config existed: fall back to the temporary password printed in the logs.
            cx.log(format!("  qBittorrent refused the admin login ({last}); trying the temporary password"));
            let logs = target.docker(&["logs", "qbittorrent"]).map(|o| o.text()).unwrap_or_default();
            let temp = logs.lines().rev().find(|l| l.to_ascii_lowercase().contains("temporary password")).and_then(|l| l.split_whitespace().last()).map(|s| s.to_string());
            let Some(temp) = temp else {
                return Err("Couldn't sign in to qBittorrent. Open it and set the username/password from StreamNest under Tools → Options → Web UI.".into());
            };
            let (_, cookie) = api.post_form("/api/v2/auth/login", &[("username", "admin"), ("password", &temp)])?;
            let cookie = cookie.ok_or("qBittorrent login failed")?;
            let prefs = json!({"web_ui_username": user, "web_ui_password": c.admin_pass, "save_path": "/data/torrents", "temp_path_enabled": true, "temp_path": "/data/torrents/incomplete", "auto_tmm_enabled": true});
            let api2 = Api::new(&base).header("Referer", &base).header("Cookie", &cookie);
            api2.post_form("/api/v2/app/setPreferences", &[("json", &prefs.to_string())])?;
            Ok("Admin account applied (replaced the temporary password)".into())
        }
        Torrent::Deluge => {
            let agent = api::agent(20);
            let rpc = |cookie: &Option<String>, method: &str, params: Value| -> Result<(Value, Option<String>), String> {
                let mut r = agent.post(&format!("{base}/json")).set("Content-Type", "application/json");
                if let Some(ck) = cookie {
                    r = r.set("Cookie", ck);
                }
                match r.send_json(json!({"method": method, "params": params, "id": 1})) {
                    Ok(resp) => {
                        let ck = resp.header("set-cookie").map(|s| s.split(';').next().unwrap_or("").to_string());
                        let v: Value = resp.into_json().map_err(|e| e.to_string())?;
                        Ok((v, ck))
                    }
                    Err(e) => Err(e.to_string()),
                }
            };
            let mut cookie = None;
            let mut changed = false;
            for pw in ["deluge", c.admin_pass.as_str()] {
                if let Ok((v, ck)) = rpc(&None, "auth.login", json!([pw])) {
                    if v.get("result").and_then(|r| r.as_bool()) == Some(true) {
                        cookie = ck;
                        if pw == "deluge" {
                            let _ = rpc(&cookie, "auth.change_password", json!(["deluge", c.admin_pass]));
                            changed = true;
                        }
                        break;
                    }
                }
            }
            if cookie.is_none() {
                return Err("Couldn't sign in to Deluge (default password 'deluge').".into());
            }
            if let Ok((hosts, _)) = rpc(&cookie, "web.get_hosts", json!([])) {
                if let Some(id) = hosts.get("result").and_then(|r| r.get(0)).and_then(|h| h.get(0)).and_then(|i| i.as_str()) {
                    let _ = rpc(&cookie, "web.connect", json!([id]));
                    std::thread::sleep(Duration::from_secs(1));
                    let _ = rpc(&cookie, "core.set_config", json!([{"download_location": "/data/torrents", "move_completed": false}]));
                }
            }
            Ok(if changed { "Password set to your admin password; downloads go to data/torrents".into() } else { "Connected".into() })
        }
        Torrent::Transmission => {
            let api = Api::new(&base);
            if api.alive("/transmission/web/") {
                Ok("Protected with your admin account".into())
            } else {
                Err("Transmission isn't answering yet".into())
            }
        }
    }
}

fn downloader_impl(t: Torrent) -> &'static str {
    match t {
        Torrent::Qbittorrent => "QBittorrent",
        Torrent::Deluge => "Deluge",
        Torrent::Transmission => "Transmission",
    }
}

// ----- prowlarr -----

fn setup_prowlarr(c: &Config, ep: &Endpoints, cx: &Ctx) -> Result<String, String> {
    let base = ep.base(c, "prowlarr").ok_or("no address")?;
    let api = Api::new(&base).header("X-Api-Key", &c.keys.prowlarr);
    wait_ready(&api, "/api/v1/system/status", 180)?;
    if let Err(e) = set_auth(&api, "v1", c) {
        cx.log(format!("  · couldn't set Prowlarr login: {e}"));
    }

    // FlareSolverr: one proxy + one tag, applied to every source.
    let fs_url = format!("{}/", compose::url_from_prowlarr(c, "flaresolverr"));
    let mut fs_tag: Option<i64> = None;
    if c.use_flaresolverr() {
        let tags = api.get("/api/v1/tag").unwrap_or(Value::Null);
        fs_tag = tags.as_array().and_then(|a| a.iter().find(|t| t["label"] == "flaresolverr")).and_then(|t| t["id"].as_i64());
        if fs_tag.is_none() {
            fs_tag = api.post("/api/v1/tag", &json!({"label": "flaresolverr"})).ok().and_then(|t| t["id"].as_i64());
        }
        let proxies = api.get("/api/v1/indexerProxy").unwrap_or(Value::Null);
        match find_impl(&proxies, "FlareSolverr") {
            Some(existing) => {
                // repair older installs (wrong address, missing tag)
                let mut p = existing.clone();
                set_field(&mut p, "host", json!(fs_url));
                p["tags"] = json!(fs_tag.into_iter().collect::<Vec<_>>());
                let id = p["id"].as_i64().unwrap_or(0);
                if p != *existing {
                    match api.put(&format!("/api/v1/indexerProxy/{id}"), &p) {
                        Ok(_) => cx.log("  ✔ FlareSolverr address updated"),
                        Err(e) => cx.log(format!("  ⚠ FlareSolverr: {e}")),
                    }
                }
            }
            None => {
                if let Ok(schema) = api.get("/api/v1/indexerProxy/schema") {
                    if let Some(s) = find_impl(&schema, "FlareSolverr") {
                        let mut p = s.clone();
                        p["name"] = json!("FlareSolverr");
                        set_field(&mut p, "host", json!(fs_url));
                        p["tags"] = json!(fs_tag.into_iter().collect::<Vec<_>>());
                        match api.post("/api/v1/indexerProxy", &p) {
                            Ok(_) => cx.log("  ✔ FlareSolverr connected"),
                            Err(e) => cx.log(format!("  ⚠ FlareSolverr: {e}")),
                        }
                    }
                }
            }
        }
    }

    // Apps (Sonarr/Radarr/Lidarr) — Prowlarr then pushes every indexer to them.
    let existing = api.get("/api/v1/applications").unwrap_or(json!([]));
    let schema = api.get("/api/v1/applications/schema")?;
    let mut apps = 0;
    for (id, imp, key, on) in [
        ("sonarr", "Sonarr", &c.keys.sonarr, c.use_sonarr()),
        ("radarr", "Radarr", &c.keys.radarr, c.use_radarr()),
        ("lidarr", "Lidarr", &c.keys.lidarr, c.use_lidarr()),
    ] {
        if !on {
            continue;
        }
        let (mut a, update) = match find_impl(&existing, imp) {
            Some(e) => (e.clone(), true),
            None => match find_impl(&schema, imp) {
                Some(s) => (s.clone(), false),
                None => continue,
            },
        };
        let before = a.clone();
        a["name"] = json!(imp);
        a["syncLevel"] = json!("fullSync");
        set_field(&mut a, "prowlarrUrl", json!(internal_url(c, "prowlarr")));
        set_field(&mut a, "baseUrl", json!(compose::url_from_prowlarr(c, id)));
        set_field(&mut a, "apiKey", json!(key));
        if update && a == before {
            continue;
        }
        let mut res = Err(String::new());
        for _ in 0..10 {
            res = if update { api.put(&format!("/api/v1/applications/{}", a["id"].as_i64().unwrap_or(0)), &a) } else { api.post("/api/v1/applications", &a) };
            if res.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_secs(4));
        }
        match res {
            Ok(_) => {
                apps += 1;
                cx.log(format!("  ✔ Prowlarr › {imp} {}", if update { "link repaired" } else { "linked" }));
            }
            Err(e) => cx.log(format!("  ⚠ Prowlarr › {imp}: {e}")),
        }
    }

    // Indexers
    let mut added = 0;
    let mut failed = 0;
    let mut already = 0;
    if !c.indexers.is_empty() {
        let current = api.get("/api/v1/indexer").unwrap_or(json!([]));
        let profile = api.get("/api/v1/appprofile").ok().and_then(|v| v.get(0).and_then(|p| p["id"].as_i64())).unwrap_or(1);
        // make sure every existing source uses FlareSolverr
        if let (Some(t), Some(arr)) = (fs_tag, current.as_array()) {
            for ix in arr {
                let has = ix["tags"].as_array().map(|a| a.iter().any(|x| x.as_i64() == Some(t))).unwrap_or(false);
                if !has {
                    let mut u = ix.clone();
                    let mut tags = u["tags"].as_array().cloned().unwrap_or_default();
                    tags.push(json!(t));
                    u["tags"] = json!(tags);
                    let _ = api.put(&format!("/api/v1/indexer/{}?forceSave=true", u["id"].as_i64().unwrap_or(0)), &u);
                }
            }
        }
        let existing: Vec<String> = current
            .as_array()
            .map(|a| a.iter().flat_map(|i| [i["name"].as_str().unwrap_or("").to_ascii_lowercase(), i["definitionName"].as_str().unwrap_or("").to_ascii_lowercase()]).collect())
            .unwrap_or_default();
        cx.log("  · loading Prowlarr's indexer catalog…");
        let schema = Api::new(&base).header("X-Api-Key", &c.keys.prowlarr).get("/api/v1/indexer/schema")?;
        let list = schema.as_array().cloned().unwrap_or_default();
        for (i, sel) in c.indexers.iter().enumerate() {
            let Some(info) = catalog::indexer(&sel.id) else {
                cx.st.lock().unwrap().results.indexers.push((sel.id.clone(), false, "Unknown source".into()));
                continue;
            };
            if existing.contains(&info.def.to_ascii_lowercase()) || existing.contains(&info.name.to_ascii_lowercase()) {
                already += 1;
                cx.st.lock().unwrap().results.indexers.push((info.name.clone(), true, "Already configured".into()));
                continue;
            }
            let found = list.iter().find(|d| d["definitionName"].as_str().map(|n| n.eq_ignore_ascii_case(&info.def)).unwrap_or(false)).or_else(|| {
                list.iter().find(|d| d["name"].as_str().map(|n| n.eq_ignore_ascii_case(&info.name)).unwrap_or(false))
            });
            let Some(def) = found else {
                failed += 1;
                cx.log(format!("  ⚠ {} isn't in this Prowlarr version's catalog", info.name));
                cx.st.lock().unwrap().results.indexers.push((info.name.clone(), false, "Not in this Prowlarr version — add it by hand".into()));
                continue;
            };
            let mut ix = def.clone();
            ix["name"] = json!(info.name);
            ix["enable"] = json!(true);
            ix["appProfileId"] = json!(profile);
            ix["priority"] = json!((1 + i as i64 * 2).clamp(1, 50));
            if let Some(t) = fs_tag {
                ix["tags"] = json!([t]);
            }
            for (k, v) in &sel.creds {
                if !set_field(&mut ix, k, json!(v.trim())) {
                    cx.log(format!("  · {}: field '{k}' not found", info.name));
                }
            }
            let test = api.post("/api/v1/indexer/test", &ix);
            let mut save = api.post("/api/v1/indexer?forceSave=true", &ix);
            let mut disabled = false;
            if save.is_err() {
                // Site unreachable right now: keep it, switched off, so it's one click to enable later.
                ix["enable"] = json!(false);
                if api.post("/api/v1/indexer?forceSave=true", &ix).is_ok() {
                    save = Ok(Value::Null);
                    disabled = true;
                }
            }
            let (ok, msg) = match (&test, &save) {
                (Ok(_), Ok(_)) => (true, "Connected and tested".to_string()),
                (Err(t), Ok(_)) if disabled => (false, format!("Added but switched off: the site didn't answer ({})", crate::util::truncate(t, 100))),
                (Err(t), Ok(_)) => (false, format!("Added, but the test failed: {}", crate::util::truncate(t, 120))),
                (_, Err(e)) => (false, format!("Couldn't add: {}", crate::util::truncate(e, 120))),
            };
            if save.is_ok() {
                added += 1;
            }
            if !ok {
                failed += 1;
            }
            cx.log(format!("  {} {} — {msg}", if ok { "✔" } else { "⚠" }, info.name));
            cx.st.lock().unwrap().results.indexers.push((info.name.clone(), ok, msg));
        }
        let _ = api.post("/api/v1/command", &json!({"name": "ApplicationIndexerSync"}));
    }
    let msg = if added == 0 && apps == 0 && already > 0 {
        format!("Already set up · {already} source{} ready", if already == 1 { "" } else { "s" })
    } else {
        format!("{added} source{} added, {apps} app{} linked", if added == 1 { "" } else { "s" }, if apps == 1 { "" } else { "s" })
    };
    if failed > 0 {
        Err(format!("{msg} · {failed} need attention (see below)"))
    } else {
        Ok(msg)
    }
}

// ----- sonarr / radarr / lidarr -----

fn setup_arr(c: &Config, ep: &Endpoints, id: &str, cx: &Ctx) -> Result<String, String> {
    let (key, ver, root, cat, cat_field) = match id {
        "sonarr" => (&c.keys.sonarr, "v3", "/data/media/tv", "tv", "tvCategory"),
        "radarr" => (&c.keys.radarr, "v3", "/data/media/movies", "movies", "movieCategory"),
        _ => (&c.keys.lidarr, "v1", "/data/media/music", "music", "musicCategory"),
    };
    let base = ep.base(c, id).ok_or("no address")?;
    let api = Api::new(&base).header("X-Api-Key", key);
    wait_ready(&api, &format!("/api/{ver}/system/status"), 180)?;
    let mut done = vec![];
    if let Err(e) = set_auth(&api, ver, c) {
        cx.log(format!("  · {}: couldn't set login ({e})", service(id).name));
    } else {
        done.push("login");
    }

    // root folder
    let roots = api.get(&format!("/api/{ver}/rootfolder")).unwrap_or(json!([]));
    let has_root = roots.as_array().map(|a| a.iter().any(|r| r["path"].as_str().map(|p| p.trim_end_matches('/') == root).unwrap_or(false))).unwrap_or(false);
    if !has_root {
        let body = if id == "lidarr" {
            let want = catalog::MUSIC_QUALITIES.iter().find(|q| q.0 == c.prefs.music_quality).map(|q| q.2).unwrap_or("Standard");
            let profiles = api.get("/api/v1/qualityprofile").unwrap_or(json!([]));
            let qp = profiles
                .as_array()
                .and_then(|a| a.iter().find(|p| p["name"].as_str().map(|n| n.eq_ignore_ascii_case(want)).unwrap_or(false)).or(a.first()).and_then(|p| p["id"].as_i64()))
                .unwrap_or(1);
            let mp = lidarr_metadata_profile(&api, c.prefs.music_all_types);
            json!({"name": "Music", "path": root, "defaultQualityProfileId": qp, "defaultMetadataProfileId": mp, "defaultMonitorOption": "all", "defaultNewItemMonitorOption": "all", "defaultTags": []})
        } else {
            json!({"path": root})
        };
        api.post(&format!("/api/{ver}/rootfolder"), &body).map_err(|e| format!("library folder: {e}"))?;
    }
    done.push("library folder");

    // download client
    let imp = downloader_impl(c.torrent);
    let clients = api.get(&format!("/api/{ver}/downloadclient")).unwrap_or(json!([]));
    if find_impl(&clients, imp).is_none() {
        let schema = api.get(&format!("/api/{ver}/downloadclient/schema"))?;
        let s = find_impl(&schema, imp).ok_or("download client type not found")?;
        let mut d = s.clone();
        d["name"] = json!(service(c.torrent.id()).name);
        d["enable"] = json!(true);
        d["priority"] = json!(1);
        set_field(&mut d, "host", json!(internal_host(c, c.torrent.id())));
        set_field(&mut d, "port", json!(service(c.torrent.id()).cport));
        set_field(&mut d, "username", json!(c.admin_user.trim()));
        set_field(&mut d, "password", json!(c.admin_pass));
        if c.torrent == Torrent::Transmission {
            set_field(&mut d, "urlBase", json!("/transmission/"));
        }
        set_field(&mut d, cat_field, json!(cat));
        let mut res = Err(String::new());
        for _ in 0..6 {
            res = api.post(&format!("/api/{ver}/downloadclient"), &d);
            if res.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_secs(4));
        }
        res.map_err(|e| format!("download client: {e}"))?;
    }
    done.push("download client");
    Ok(done.join(", ") + " ✓")
}

// ----- Jellyfin / Emby -----

fn setup_jellyfin_like(c: &mut Config, ep: &Endpoints, cx: &Ctx, emby: bool) -> Result<String, String> {
    let id = if emby { "emby" } else { "jellyfin" };
    let base = ep.base(c, id).ok_or("no address")?;
    let client = r#"Client="StreamNest", Device="StreamNest", DeviceId="streamnest-setup", Version="1.0""#;
    let auth_name = if emby { "X-Emby-Authorization" } else { "Authorization" };
    let auth_val = if emby { format!("Emby {client}") } else { format!("MediaBrowser {client}") };
    let api = Api::new(&base).header(auth_name, &auth_val);
    let info = wait_ready(&api, "/System/Info/Public", 240)?;
    let user = c.admin_user.trim().to_string();
    let pass = c.admin_pass.clone();

    if info.get("StartupWizardCompleted").and_then(|v| v.as_bool()) == Some(false) {
        cx.log("  · running the first-time wizard");
        let l = c.prefs.metadata_lang();
        api.post("/Startup/Configuration", &json!({"UICulture": l.culture, "MetadataCountryCode": l.country, "PreferredMetadataLanguage": l.code}))?;
        let _ = api.get("/Startup/User");
        api.post("/Startup/User", &json!({"Name": user, "Password": pass}))?;
        let _ = api.post("/Startup/RemoteAccess", &json!({"EnableRemoteAccess": true, "EnableAutomaticPortMapping": false}));
        api.post_empty("/Startup/Complete")?;
        std::thread::sleep(Duration::from_secs(2));
    }

    let auth = api.post("/Users/AuthenticateByName", &json!({"Username": user, "Pw": pass, "Password": pass}))?;
    let token = auth["AccessToken"].as_str().ok_or("sign-in failed (is the admin password different?)")?.to_string();
    let api = if emby {
        Api::new(&base).header(auth_name, &auth_val).header("X-Emby-Token", &token)
    } else {
        Api::new(&base).header(auth_name, &format!("{auth_val}, Token=\"{token}\""))
    };

    let existing = api.get("/Library/VirtualFolders").unwrap_or(json!([]));
    let names: Vec<String> = existing.as_array().map(|a| a.iter().filter_map(|l| l["Name"].as_str().map(String::from)).collect()).unwrap_or_default();
    let mut libs = vec![];
    for (on, name, ctype, path) in [(c.movies, "Movies", "movies", "/data/media/movies"), (c.tv, "TV Shows", "tvshows", "/data/media/tv"), (c.music, "Music", "music", "/data/media/music")] {
        if !on || names.iter().any(|n| n == name) {
            continue;
        }
        let q = format!("/Library/VirtualFolders?name={}&collectionType={ctype}&refreshLibrary=true&paths={}", url_encode(name), url_encode(path));
        match api.post(&q, &json!({"LibraryOptions": {"PathInfos": [{"Path": path}]}})) {
            Ok(_) => libs.push(name),
            Err(e) => cx.log(format!("  ⚠ library {name}: {e}")),
        }
    }

    // API key for the dashboard & companion apps
    let find_key = |v: &Value| v["Items"].as_array().and_then(|a| a.iter().find(|k| k["AppName"] == "StreamNest").and_then(|k| k["AccessToken"].as_str().map(String::from)));
    let mut key = api.get("/Auth/Keys").ok().and_then(|v| find_key(&v));
    if key.is_none() {
        let _ = api.post_empty(if emby { "/Auth/Keys?App=StreamNest" } else { "/Auth/Keys?app=StreamNest" });
        key = api.get("/Auth/Keys").ok().and_then(|v| find_key(&v));
    }
    if let Some(k) = key {
        if emby {
            c.keys.emby = k;
        } else {
            c.keys.jellyfin = k;
        }
    }
    Ok(format!(
        "Admin '{user}' ready{}",
        if libs.is_empty() { String::new() } else { format!(" · libraries: {}", libs.join(", ")) }
    ))
}

// ----- Plex -----

fn setup_plex(c: &mut Config, ep: &Endpoints, target: &Target, cx: &Ctx) -> Result<String, String> {
    let prefs = "config/plex/Library/Application Support/Plex Media Server/Preferences.xml";
    let mut token = None;
    for _ in 0..30 {
        if let Some(x) = target.read_file(prefs) {
            if let Some(a) = x.find("PlexOnlineToken=\"") {
                let rest = &x[a + 17..];
                if let Some(b) = rest.find('"') {
                    token = Some(rest[..b].to_string());
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    let Some(token) = token else {
        return Err(format!(
            "Plex isn't linked to your account yet. Open {} and sign in to claim it (claim tokens expire after 4 minutes).",
            compose::public_url(c, "plex")
        ));
    };
    c.keys.plex_token = token.clone();
    let base = ep.base(c, "plex").ok_or("no address")?;
    let api = Api::new(&base).header("Accept", "application/json");
    let sections = api.get(&format!("/library/sections?X-Plex-Token={token}")).map(|v| v.to_string()).unwrap_or_default();
    let mut libs = vec![];
    for (on, name, ty, agent, scanner, path) in [
        (c.movies, "Movies", "movie", "tv.plex.agents.movie", "Plex Movie", "/data/media/movies"),
        (c.tv, "TV Shows", "show", "tv.plex.agents.series", "Plex TV Series", "/data/media/tv"),
        (c.music, "Music", "artist", "tv.plex.agents.music", "Plex Music", "/data/media/music"),
    ] {
        if !on || sections.contains(path) {
            continue;
        }
        let q = format!(
            "/library/sections?name={}&type={ty}&agent={agent}&scanner={}&language={}&location={}&X-Plex-Token={token}",
            url_encode(name),
            url_encode(scanner),
            c.prefs.metadata_lang().culture,
            url_encode(path)
        );
        match api.post_empty(&q) {
            Ok(_) => libs.push(name),
            Err(e) => cx.log(format!("  ⚠ Plex library {name}: {e}")),
        }
    }
    Ok(format!("Linked to your Plex account{}", if libs.is_empty() { String::new() } else { format!(" · libraries: {}", libs.join(", ")) }))
}

// ----- language & quality preferences -----

fn lidarr_metadata_profile(api: &Api, all_types: bool) -> i64 {
    let list = api.get("/api/v1/metadataprofile").unwrap_or(json!([]));
    let arr = list.as_array().cloned().unwrap_or_default();
    let standard = arr.iter().find(|p| p["name"] == "Standard").or_else(|| arr.iter().find(|p| p["name"] != "None")).cloned();
    if !all_types {
        return standard.and_then(|p| p["id"].as_i64()).unwrap_or(1);
    }
    if let Some(p) = arr.iter().find(|p| p["name"] == "Everything") {
        return p["id"].as_i64().unwrap_or(1);
    }
    let Some(mut p) = standard else { return 1 };
    p["name"] = json!("Everything");
    if let Some(o) = p.as_object_mut() {
        o.remove("id");
    }
    for key in ["primaryAlbumTypes", "secondaryAlbumTypes"] {
        if let Some(items) = p[key].as_array_mut() {
            for it in items.iter_mut() {
                it["allowed"] = json!(true);
            }
        }
    }
    api.post("/api/v1/metadataprofile", &p).ok().and_then(|v| v["id"].as_i64()).unwrap_or(1)
}

fn item_resolution(item: &Value) -> i64 {
    if let Some(r) = item["quality"]["resolution"].as_i64() {
        return r;
    }
    item["items"].as_array().and_then(|a| a.iter().filter_map(|i| i["quality"]["resolution"].as_i64()).max()).unwrap_or(0)
}

fn item_name(item: &Value) -> String {
    item["quality"]["name"].as_str().or(item["name"].as_str()).unwrap_or("").to_string()
}

/// Creates/updates a "StreamNest" quality profile (resolution range + language) in Sonarr or Radarr.
fn apply_video_prefs(c: &Config, ep: &Endpoints, id: &str, cx: &Ctx) -> Result<String, String> {
    let key = if id == "sonarr" { &c.keys.sonarr } else { &c.keys.radarr };
    let base = ep.base(c, id).ok_or("no address")?;
    let api = Api::new(&base).header("X-Api-Key", key);
    let (lo, hi) = catalog::QUALITIES.iter().find(|q| q.0 == c.prefs.quality).map(|q| q.2).unwrap_or((720, 1080));
    let best = c.prefs.quality == "best";

    // 1. Language custom format
    let langs = api.get("/api/v3/language").unwrap_or(json!([]));
    let lang_id = |name: &str| -> Option<i64> {
        langs.as_array()?.iter().find(|l| l["name"].as_str().map(|n| n.eq_ignore_ascii_case(name)).unwrap_or(false)).and_then(|l| l["id"].as_i64())
    };
    let wanted = if c.prefs.audio.eq_ignore_ascii_case("any") { None } else { lang_id(&c.prefs.audio).or(if c.prefs.audio == "Original" { Some(-2) } else { None }) };
    let mut cf_id: Option<i64> = None;
    if let Some(lid) = wanted {
        let cf_name = format!("Language: {}", c.prefs.audio);
        let existing = api.get("/api/v3/customformat").unwrap_or(json!([]));
        cf_id = existing.as_array().and_then(|a| a.iter().find(|f| f["name"] == cf_name.as_str())).and_then(|f| f["id"].as_i64());
        if cf_id.is_none() {
            let body = json!({
                "name": cf_name,
                "includeCustomFormatWhenRenaming": false,
                "specifications": [{
                    "name": "Language", "implementation": "LanguageSpecification", "negate": false, "required": true,
                    "fields": [{"name": "value", "value": lid}]
                }]
            });
            match api.post("/api/v3/customformat", &body) {
                Ok(v) => cf_id = v["id"].as_i64(),
                Err(e) => cx.log(format!("  · {}: language format not created ({e})", service(id).name)),
            }
        }
    }

    // 2. Quality profile cloned from the built-in one that allows everything
    let profiles = api.get("/api/v3/qualityprofile")?;
    let list = profiles.as_array().cloned().unwrap_or_default();
    let existing = list.iter().find(|p| p["name"] == "StreamNest").cloned();
    let template = existing.clone().or_else(|| list.iter().find(|p| p["name"] == "Any").cloned()).or_else(|| list.first().cloned()).ok_or("no quality profiles")?;
    let mut prof = template;
    prof["name"] = json!("StreamNest");
    prof["upgradeAllowed"] = json!(c.prefs.upgrades);
    let mut cutoff: Option<(i64, i64)> = None; // (resolution, id)
    if let Some(items) = prof["items"].as_array_mut() {
        for it in items.iter_mut() {
            let res = item_resolution(it);
            let name = item_name(it).to_ascii_lowercase();
            let junk = name.contains("raw-hd") || name.contains("br-disk") || name.contains("workprint") || name.contains("cam") || name.contains("telesync") || name.contains("telecine") || name.contains("regional") || name.contains("dvdscr");
            let remux = name.contains("remux");
            let ok = !junk && res as u32 >= lo && res as u32 <= hi && (best || !remux) && res > 0;
            it["allowed"] = json!(ok);
            if let Some(sub) = it["items"].as_array_mut() {
                for s in sub.iter_mut() {
                    s["allowed"] = json!(ok);
                }
            }
            if ok {
                let iid = it["quality"]["id"].as_i64().or(it["id"].as_i64()).unwrap_or(0);
                if cutoff.map(|(r, _)| res >= r).unwrap_or(true) {
                    cutoff = Some((res, iid));
                }
            }
        }
    }
    if let Some((_, cid)) = cutoff {
        prof["cutoff"] = json!(cid);
    }
    let score = if cf_id.is_some() { 100 } else { 0 };
    if let Some(fi) = prof["formatItems"].as_array_mut() {
        for f in fi.iter_mut() {
            if Some(f["format"].as_i64().unwrap_or(-99)) == cf_id {
                f["score"] = json!(score);
            }
        }
        if let Some(cid) = cf_id {
            if !fi.iter().any(|f| f["format"].as_i64() == Some(cid)) {
                fi.push(json!({"format": cid, "name": format!("Language: {}", c.prefs.audio), "score": score}));
            }
        }
    }
    prof["minFormatScore"] = json!(if c.prefs.audio_strict && cf_id.is_some() { 100 } else { 0 });
    prof["cutoffFormatScore"] = json!(score);
    // Radarr profiles also carry a language: let the custom format decide.
    if id == "radarr" {
        let any = langs.as_array().and_then(|a| a.iter().find(|l| l["name"] == "Any").cloned()).unwrap_or(json!({"id": -1, "name": "Any"}));
        prof["language"] = any;
    }
    let res = if let Some(e) = existing {
        let pid = e["id"].as_i64().unwrap_or(0);
        api.put(&format!("/api/v3/qualityprofile/{pid}"), &prof)
    } else {
        if let Some(o) = prof.as_object_mut() {
            o.remove("id");
        }
        api.post("/api/v3/qualityprofile", &prof)
    };
    res.map_err(|e| format!("quality profile: {e}"))?;
    let qlabel = catalog::QUALITIES.iter().find(|q| q.0 == c.prefs.quality).map(|q| q.1).unwrap_or("Full HD");
    Ok(format!("'StreamNest' profile · {qlabel}{}", if cf_id.is_some() { format!(" · {} audio", c.prefs.audio) } else { String::new() }))
}

/// Configures Bazarr: languages, subtitle profile, Sonarr/Radarr connection, free providers.
fn setup_bazarr(c: &mut Config, ep: &Endpoints, target: &Target, cx: &Ctx) -> Result<String, String> {
    let mut key = None;
    for _ in 0..40 {
        if let Some(y) = target.read_file("config/bazarr/config/config.yaml") {
            if let Some(a) = y.find("\nauth:") {
                let rest = &y[a..];
                if let Some(k) = rest.find("apikey:") {
                    let v = rest[k + 7..].lines().next().unwrap_or("").trim().trim_matches(|ch| ch == '\'' || ch == '"').to_string();
                    if v.len() >= 16 {
                        key = Some(v);
                        break;
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_secs(3));
    }
    let key = key.ok_or("couldn't read Bazarr's API key yet — open Bazarr to finish subtitles setup")?;
    c.bazarr_key = key.clone();
    let base = ep.base(c, "bazarr").ok_or("no address")?;
    let api = Api::new(&base).header("X-API-KEY", &key);
    wait_ready(&api, "/api/system/status", 120)?;

    let codes: Vec<&str> = c.prefs.subs.iter().filter_map(|n| catalog::lang(n)).map(|l| l.code).collect();
    let foreign = if c.prefs.subs_only_foreign { "True" } else { "False" };
    let items: Vec<Value> = codes.iter().enumerate().map(|(i, code)| json!({"id": i + 1, "language": code, "audio_exclude": foreign, "hi": "False", "forced": "False"})).collect();
    let profile = json!([{"profileId": 1, "name": "StreamNest", "items": items, "cutoff": null, "mustContain": [], "mustNotContain": [], "originalFormat": false, "tag": null}]);
    let mut form: Vec<(String, String)> = vec![];
    for code in &codes {
        form.push(("languages-enabled".into(), code.to_string()));
    }
    form.push(("languages-profiles".into(), profile.to_string()));
    for (k, v) in [
        ("settings-general-serie_default_enabled", "true"),
        ("settings-general-serie_default_profile", "1"),
        ("settings-general-movie_default_enabled", "true"),
        ("settings-general-movie_default_profile", "1"),
    ] {
        form.push((k.into(), v.into()));
    }
    if c.use_sonarr() {
        form.push(("settings-general-use_sonarr".into(), "true".into()));
        form.push(("settings-sonarr-ip".into(), "sonarr".into()));
        form.push(("settings-sonarr-port".into(), "8989".into()));
        form.push(("settings-sonarr-apikey".into(), c.keys.sonarr.clone()));
    }
    if c.use_radarr() {
        form.push(("settings-general-use_radarr".into(), "true".into()));
        form.push(("settings-radarr-ip".into(), "radarr".into()));
        form.push(("settings-radarr-port".into(), "7878".into()));
        form.push(("settings-radarr-apikey".into(), c.keys.radarr.clone()));
    }
    for p in ["podnapisi", "yifysubtitles", "gestdown", "embeddedsubtitles"] {
        form.push(("settings-general-enabled_providers".into(), p.into()));
    }
    let pairs: Vec<(&str, &str)> = form.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    api.post_form("/api/system/settings", &pairs).map_err(|e| format!("settings: {e}"))?;
    cx.log(format!("  ✔ Bazarr: subtitles in {}", c.prefs.subs.join(", ")));
    Ok(format!("subtitles in {}", c.prefs.subs.join(", ")))
}

fn port_busy(p: u16) -> bool {
    std::net::TcpListener::bind(("0.0.0.0", p)).is_err() || std::net::TcpListener::bind(("127.0.0.1", p)).is_err()
}

/// On this computer, move any service whose port is taken by another program to a free one.
/// Returns (service, old port, new port) for each move.
pub fn free_ports(c: &mut Config) -> Vec<(String, u16, u16)> {
    let mut moved = vec![];
    if c.target != crate::model::TargetKind::Local {
        return moved;
    }
    let ours: Vec<String> = Target::from_config(c)
        .docker(&["ps", "--format", "{{.Names}}"])
        .map(|o| o.stdout.lines().map(|l| l.trim().to_string()).collect())
        .unwrap_or_default();
    let mut taken: Vec<u16> = vec![];
    for id in c.services() {
        let Some(p) = c.host_port(id) else { continue };
        let busy = taken.contains(&p) || (port_busy(p) && !ours.iter().any(|n| n == id));
        if busy {
            let mut alt = p + 1;
            while port_busy(alt) || taken.contains(&alt) {
                alt += 1;
            }
            c.ports.insert(id.to_string(), alt);
            moved.push((id.to_string(), p, alt));
            taken.push(alt);
        } else {
            taken.push(p);
        }
    }
    moved
}

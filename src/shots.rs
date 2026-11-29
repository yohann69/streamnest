//! Development helper: `STREAMNEST_SHOTS=<dir>` walks every screen with demo data and saves PNG screenshots.

use crate::app::{flow, App, DockerCheck, Screen, State};
use crate::deploy::{DeployState, Status, Step};
use crate::model::*;
use eframe::egui;
use std::path::PathBuf;

pub struct Shots {
    dir: PathBuf,
    queue: Vec<Screen>,
    idx: usize,
    entered: Option<f64>,
    waiting: bool,
}

impl Shots {
    pub fn from_env() -> Option<Shots> {
        let dir = std::env::var("STREAMNEST_SHOTS").ok()?;
        let _ = std::fs::create_dir_all(&dir);
        Some(Shots { dir: dir.into(), queue: vec![], idx: 0, entered: None, waiting: false })
    }

    pub fn prepare(&mut self, st: &mut State) {
        st.demo = true;
        let mut c = Config::default();
        c.admin_pass = "Coral-Falcon-4821".into();
        c.tz = "Europe/Paris".into();
        c.music = true;
        c.vpn.provider = "protonvpn".into();
        c.vpn.values.insert("WIREGUARD_PRIVATE_KEY".into(), "aGVsbG8gd29ybGQgdGhpcyBpcyBhIGtleQ==".into());
        c.vpn.countries = "Netherlands".into();
        for id in ["knaben", "1337x", "yts", "torrentleech", "redacted"] {
            let mut s = SelectedIndexer { id: id.into(), ..Default::default() };
            if id == "torrentleech" {
                s.creds.insert("username".into(), "moviefan".into());
                s.creds.insert("password".into(), "secret".into());
            }
            if id == "redacted" {
                s.creds.insert("apiKey".into(), "abc".into());
            }
            c.indexers.push(s);
        }
        c.extras.insert("jellyseerr".into());
        c.extras.insert("unpackerr".into());
        c.remote_access = RemoteAccess::Cloudflare;
        c.cf_domain = "example.com".into();
        c.cf_token = "eyJhIjoiZGVtby10b2tlbi1mb3Itc2NyZWVuc2hvdHMifQ==".into();
        c.keys.sonarr = "x".repeat(32);
        st.cfg = c;
        *st.docker.lock().unwrap() = DockerCheck { done: true, version: Some("29.8.2".into()), compose: Some("2.40.1".into()), daemon_ok: true, ..Default::default() };
        st.docker_checked_for = format!("{:?}{}{}", st.cfg.target, st.cfg.remote.host, st.cfg.remote.user);
        st.ports_checked = true;

        let mut d = DeployState { steps: crate::deploy::plan(&st.cfg), running: true, started: Some(std::time::Instant::now() - std::time::Duration::from_secs(197)), ..Default::default() };
        for (i, s) in d.steps.iter_mut().enumerate() {
            s.status = if i < 6 { Status::Ok } else if i == 6 { Status::Running } else { Status::Pending };
            s.detail = match i {
                0 => "Connected · my-mac (macOS)".into(),
                1 => "Docker 29.8.2 · Compose 2.40.1".into(),
                2 => "21 files and 34 folders ready".into(),
                3 => "16 apps downloaded".into(),
                4 => "16 containers running".into(),
                5 => "Every app answers".into(),
                _ => String::new(),
            };
        }
        let _ = Step { id: "", title: String::new(), status: Status::Pending, detail: String::new() };
        *st.deploy.lock().unwrap() = d;

        let mut q = vec![Screen::Welcome];
        q.extend(flow(&st.cfg));
        q.push(Screen::Install);
        q.push(Screen::Dashboard);
        if let Ok(only) = std::env::var("STREAMNEST_ONLY") {
            q.retain(|s| format!("{s:?}").eq_ignore_ascii_case(&only));
        }
        self.queue = q;
    }

    pub fn tick(&mut self, app: &mut App, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.idx >= self.queue.len() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let want = self.queue[self.idx];
        if app.screen != want || self.entered.is_none() {
            if want == Screen::Dashboard {
                app.st.monitor = Some(crate::health::Monitor::fake(&app.st.cfg));
            }
            if app.screen != want {
                app.go(want, now);
            }
            if want == Screen::Dashboard && app.st.monitor.is_none() {
                app.st.monitor = Some(crate::health::Monitor::fake(&app.st.cfg));
            }
            self.entered = Some(now);
            self.waiting = false;
        }
        // receive screenshot
        let shot = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
        });
        if let Some(img) = shot {
            if self.waiting {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    buf.extend_from_slice(&p.to_array());
                }
                if let Some(rgba) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                    let path = self.dir.join(format!("{:02}_{:?}.png", self.idx, want));
                    let _ = rgba.save(&path);
                    eprintln!("saved {}", path.display());
                }
                self.idx += 1;
                self.entered = None;
                self.waiting = false;
                ctx.request_repaint();
                return;
            }
        }
        let wait = if want == Screen::Welcome { 2.8 } else { 1.0 };
        if !self.waiting && now - self.entered.unwrap_or(now) > wait {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            self.waiting = true;
        }
        ctx.request_repaint();
    }
}

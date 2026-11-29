//! Live status of the installed stack, polled in the background for the dashboard.

use crate::api::{Api, Endpoints};
use crate::catalog::service;
use crate::model::Config;
use crate::target::Target;
use crate::util::{shared, Shared};
use eframe::egui;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct SvcState {
    pub state: String,
    pub health: String,
    #[allow(dead_code)]
    pub status: String,
    pub web: Option<bool>,
}

impl SvcState {
    pub fn running(&self) -> bool {
        self.state == "running"
    }
}

#[derive(Default)]
pub struct Health {
    pub services: BTreeMap<String, SvcState>,
    pub links: BTreeMap<String, String>,
    pub vpn_ip: Option<String>,
    pub error: Option<String>,
    pub last: Option<Instant>,
    pub tunnel: bool,
}

pub struct Monitor {
    pub data: Shared<Health>,
    stop: Arc<AtomicBool>,
    pub kick: Arc<AtomicBool>,
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn parse_ps(text: &str) -> BTreeMap<String, SvcState> {
    let mut m = BTreeMap::new();
    let mut push = |v: &Value| {
        let name = v["Service"].as_str().unwrap_or_default().to_string();
        if name.is_empty() {
            return;
        }
        m.insert(
            name,
            SvcState {
                state: v["State"].as_str().unwrap_or_default().to_ascii_lowercase(),
                health: v["Health"].as_str().unwrap_or_default().to_string(),
                status: v["Status"].as_str().unwrap_or_default().to_string(),
                web: None,
            },
        );
    };
    let t = text.trim();
    if t.starts_with('[') {
        if let Ok(Value::Array(a)) = serde_json::from_str::<Value>(t) {
            a.iter().for_each(&mut push);
        }
    } else {
        for line in t.lines() {
            if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                push(&v);
            }
        }
    }
    m
}

impl Monitor {
    /// Static demo data (screenshots).
    pub fn fake(cfg: &Config) -> Monitor {
        let mut h = Health::default();
        for (i, id) in cfg.services().iter().enumerate() {
            let st = if i == 4 { "starting" } else { "" };
            h.services.insert(id.to_string(), SvcState { state: "running".into(), health: st.into(), status: "Up 3 minutes".into(), web: Some(true) });
        }
        h.vpn_ip = Some("185.159.157.21  ·  Amsterdam, Netherlands".into());
        h.last = Some(Instant::now());
        Monitor { data: shared(h), stop: Arc::new(AtomicBool::new(true)), kick: Arc::new(AtomicBool::new(false)) }
    }

    pub fn start(cfg: Config, ctx: egui::Context) -> Monitor {
        let data = shared(Health::default());
        let stop = Arc::new(AtomicBool::new(false));
        let kick = Arc::new(AtomicBool::new(true));
        let (d, s, k) = (data.clone(), stop.clone(), kick.clone());
        std::thread::spawn(move || {
            let target = Target::from_config(&cfg);
            let mut ep: Option<Endpoints> = None;
            let mut last_vpn = Instant::now() - Duration::from_secs(120);
            let mut last_poll = Instant::now() - Duration::from_secs(120);
            while !s.load(Ordering::Relaxed) {
                if !(k.swap(false, Ordering::Relaxed) || last_poll.elapsed() > Duration::from_secs(8)) {
                    std::thread::sleep(Duration::from_millis(250));
                    continue;
                }
                last_poll = Instant::now();
                if ep.as_mut().map(|e| !e.tunnel_alive()).unwrap_or(true) {
                    ep = Endpoints::new(&cfg).ok();
                }
                let ps = target.docker(&["compose", "ps", "--all", "--format", "json"]);
                let (mut services, error) = match ps {
                    Ok(o) if o.ok() => (parse_ps(&o.stdout), None),
                    Ok(o) => (BTreeMap::new(), Some(crate::util::truncate(&o.text(), 200))),
                    Err(e) => (BTreeMap::new(), Some(e)),
                };
                let mut links = BTreeMap::new();
                if let Some(e) = &ep {
                    for id in cfg.services() {
                        if service(id).port.is_none() {
                            continue;
                        }
                        if let Some(b) = e.base(&cfg, id) {
                            let up = Api::new(&b).alive("/");
                            services.entry(id.to_string()).or_default().web = Some(up);
                            if (e.is_tunnel() && cfg.bind_localhost_only()) || !e.is_tunnel() {
                                links.insert(id.to_string(), format!("{}{}", b.replace("127.0.0.1", "localhost"), service(id).path));
                            }
                        }
                    }
                }
                let mut vpn_ip = None;
                if cfg.has_vpn() && last_vpn.elapsed() > Duration::from_secs(30) {
                    last_vpn = Instant::now();
                    if let Ok(o) = target.docker(&["exec", "gluetun", "wget", "-qO-", "--header", &format!("X-API-Key: {}", cfg.keys.gluetun), "http://127.0.0.1:8000/v1/publicip/ip"]) {
                        if let Ok(v) = serde_json::from_str::<Value>(o.stdout.trim()) {
                            let ip = v["public_ip"].as_str().unwrap_or("").to_string();
                            let place = [v["city"].as_str(), v["country"].as_str()].iter().flatten().cloned().collect::<Vec<_>>().join(", ");
                            if !ip.is_empty() {
                                vpn_ip = Some(format!("{ip}  ·  {place}"));
                            }
                        }
                    }
                }
                {
                    let mut h = d.lock().unwrap();
                    h.services = services;
                    h.links = links;
                    h.error = error;
                    h.tunnel = ep.as_ref().map(|e| e.is_tunnel()).unwrap_or(false);
                    if vpn_ip.is_some() {
                        h.vpn_ip = vpn_ip;
                    }
                    h.last = Some(Instant::now());
                }
                ctx.request_repaint();
            }
        });
        Monitor { data, stop, kick }
    }
}

use crate::app::{Job, State};
use crate::catalog::{self, service};
use crate::compose;
use crate::icons::{self, Icon};
use crate::logos;
use crate::model::{RemoteAccess, Streaming, TargetKind};
use crate::target::Target;
use crate::theme::*;
use crate::util::shared;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Vec2};
use std::sync::atomic::Ordering;

pub enum Action {
    Modify,
    Home,
}

fn run_action(st: &State, args: Vec<String>, label: String) {
    let job = st.action.clone();
    let t = Target::from_config(&st.cfg);
    let ctx = st.ctx.clone();
    let kick = st.monitor.as_ref().map(|m| m.kick.clone());
    *job.lock().unwrap() = Job::Running(label.clone());
    std::thread::spawn(move || {
        let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let r = t.docker(&a);
        *job.lock().unwrap() = match r {
            Ok(o) if o.ok() => Job::Ok(format!("{label}: done")),
            Ok(o) => Job::Err(crate::util::truncate(&o.text(), 240)),
            Err(e) => Job::Err(e),
        };
        if let Some(k) = kick {
            k.store(true, Ordering::Relaxed);
        }
        ctx.request_repaint();
    });
}

fn open_logs(st: &mut State, id: &str) {
    let job = shared(Job::Running("Loading logs…".into()));
    let t = Target::from_config(&st.cfg);
    let ctx = st.ctx.clone();
    let j = job.clone();
    let id2 = id.to_string();
    std::thread::spawn(move || {
        let r = t.docker(&["compose", "logs", "--no-color", "--tail", "300", &id2]);
        *j.lock().unwrap() = match r {
            Ok(o) => Job::Ok(if o.stdout.trim().is_empty() { o.stderr } else { o.stdout }),
            Err(e) => Job::Err(e),
        };
        ctx.request_repaint();
    });
    st.logs_view = Some((id.to_string(), job));
}

pub fn logs_window(ctx: &egui::Context, st: &mut State) {
    let mut close = false;
    if let Some((id, job)) = &st.logs_view {
        let mut open = true;
        let s = service(id);
        egui::Window::new(egui::RichText::new(format!("{} logs", s.name)).font(bold(15.0)))
            .open(&mut open)
            .default_size([760.0, 460.0])
            .collapsible(false)
            .show(ctx, |ui| match job.lock().unwrap().clone() {
                Job::Running(m) => {
                    ui.label(m);
                }
                Job::Ok(t) | Job::Err(t) => {
                    ui.horizontal(|ui| widgets::copy_button(ui, "Copy", &t));
                    egui::ScrollArea::both().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
                        ui.add(egui::Label::new(egui::RichText::new(t).font(mono(11.5)).color(TEXT_DIM)).extend());
                    });
                }
                Job::Idle => {}
            });
        if !open {
            close = true;
        }
    }
    if close {
        st.logs_view = None;
    }
}

fn next_steps(st: &State) -> Vec<(&'static str, String, Option<String>)> {
    let c = &st.cfg;
    let mut v: Vec<(&'static str, String, Option<String>)> = vec![];
    match c.streaming {
        Streaming::Plex if c.keys.plex_token.is_empty() => v.push(("plex", "Sign in to claim your Plex server".into(), Some(compose::public_url(c, "plex")))),
        Streaming::Plex => v.push(("plex", "Get the Plex app on your TV and phone".into(), None)),
        Streaming::Jellyfin => v.push(("jellyfin", format!("Get the Jellyfin app, sign in as {}", c.admin_user.trim()), Some(compose::public_url(c, "jellyfin")))),
        Streaming::Emby => v.push(("emby", format!("Get the Emby app, sign in as {}", c.admin_user.trim()), Some(compose::public_url(c, "emby")))),
        Streaming::None => {}
    }
    if c.use_radarr() {
        v.push(("radarr", "Add a movie (StreamNest profile)".into(), Some(compose::public_url(c, "radarr"))));
    }
    if c.use_sonarr() {
        v.push(("sonarr", "Add a show (StreamNest profile)".into(), Some(compose::public_url(c, "sonarr"))));
    }
    if c.use_lidarr() {
        v.push(("lidarr", "Add your favourite artists".into(), Some(compose::public_url(c, "lidarr"))));
    }
    if c.use_maintainerr() {
        v.push(("maintainerr", "Add your cleanup rules".into(), None));
    }
    for id in ["jellyseerr", "overseerr", "ombi"] {
        if c.extra(id) {
            v.push((id, format!("Finish {} setup", service(id).name), Some(compose::public_url(c, id))));
        }
    }
    if c.remote_access == RemoteAccess::Cloudflare {
        v.push(("cloudflared", "Add your hostnames in Cloudflare".into(), None));
    }
    v
}

fn keys_text(st: &State) -> String {
    let c = &st.cfg;
    let mut s = format!("Admin user       {}\nAdmin password   {}\n", c.admin_user.trim(), c.admin_pass);
    for (n, k) in [("Sonarr", &c.keys.sonarr), ("Radarr", &c.keys.radarr), ("Lidarr", &c.keys.lidarr), ("Prowlarr", &c.keys.prowlarr), ("Bazarr", &c.bazarr_key), ("Jellyfin", &c.keys.jellyfin), ("Emby", &c.keys.emby), ("Plex token", &c.keys.plex_token)] {
        if !k.is_empty() {
            s.push_str(&format!("{n:<16} {k}\n"));
        }
    }
    s
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) -> Option<Action> {
    let mut action = None;
    let health = st.monitor.as_ref().map(|m| m.data.clone());
    let (services, links, vpn_ip, error) = match &health {
        Some(h) => {
            let h = h.lock().unwrap();
            (h.services.clone(), h.links.clone(), h.vpn_ip.clone(), h.error.clone())
        }
        None => Default::default(),
    };
    let ids = st.cfg.services();
    let running = ids.iter().filter(|id| services.get(**id).map(|s| s.running()).unwrap_or(false)).count();

    egui::ScrollArea::vertical().id_salt("dash").auto_shrink([false, false]).show(ui, |ui| {
        let max_w = 980.0f32.min(ui.available_width() - 40.0);
        let pad = ((ui.available_width() - max_w) / 2.0).max(20.0);
        ui.horizontal(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| {
                ui.set_width(max_w);
                ui.add_space(if cfg!(target_os = "macos") { 42.0 } else { 22.0 });
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    crate::splash::paint_logo(ui.painter(), r, 1.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Mission control").font(bold(24.0)).color(TEXT));
                        ui.horizontal(|ui| {
                            let all = !services.is_empty() && running == ids.len();
                            widgets::status_dot(ui, if services.is_empty() { GREY } else if all { GREEN } else { ORANGE }, all);
                            let txt = if services.is_empty() { "Checking your apps…".to_string() } else if all { "Everything is running".to_string() } else { format!("{running} of {} apps running", ids.len()) };
                            ui.label(egui::RichText::new(txt).font(regular(13.5)).color(TEXT_DIM));
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if widgets::secondary(ui, "Change setup").clicked() {
                            action = Some(Action::Modify);
                        }
                        if widgets::icon_button(ui, Icon::Key, "Logins & API keys").clicked() {
                            widgets::open_sheet(ui.ctx(), Sheet::new("Logins & API keys", Icon::Key, VIOLET).text("Every app uses the same admin account.").code(&keys_text(st)));
                        }
                        if widgets::icon_button(ui, Icon::Refresh, "Update all apps").clicked() {
                            let t = Target::from_config(&st.cfg);
                            let job = st.action.clone();
                            let ctx = st.ctx.clone();
                            *job.lock().unwrap() = Job::Running("Updating apps…".into());
                            std::thread::spawn(move || {
                                let a = t.docker(&["compose", "pull"]);
                                let b = t.docker(&["compose", "up", "-d"]);
                                *job.lock().unwrap() = match (a, b) {
                                    (Ok(x), Ok(y)) if x.ok() && y.ok() => Job::Ok("Everything is up to date".into()),
                                    (Ok(x), _) if !x.ok() => Job::Err(crate::util::truncate(&x.text(), 240)),
                                    (_, Ok(y)) => Job::Err(crate::util::truncate(&y.text(), 240)),
                                    (Err(e), _) | (_, Err(e)) => Job::Err(e),
                                };
                                ctx.request_repaint();
                            });
                        }
                        if widgets::icon_button(ui, Icon::Stop, "Stop all").clicked() {
                            run_action(st, vec!["compose".into(), "stop".into()], "Stopping every app".into());
                        }
                        if widgets::icon_button(ui, Icon::Play, "Start all").clicked() {
                            run_action(st, vec!["compose".into(), "up".into(), "-d".into()], "Starting every app".into());
                        }
                        if st.cfg.target == TargetKind::Local && widgets::icon_button(ui, Icon::Folder, "Open folder").clicked() {
                            let dir = crate::target::expand_local(&st.cfg.stack_dir);
                            ui.ctx().open_url(egui::OpenUrl::new_tab(format!("file://{}", dir.to_string_lossy())));
                        }
                        if widgets::icon_button(ui, Icon::Home, "Welcome").clicked() {
                            action = Some(Action::Home);
                        }
                    });
                });
                ui.add_space(10.0);
                match st.action.lock().unwrap().clone() {
                    Job::Running(m) => {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            widgets::spinner(ui, r.center(), 6.0, PINK);
                            ui.label(egui::RichText::new(m).color(TEXT_DIM));
                        });
                    }
                    Job::Ok(m) => widgets::hint(ui, Icon::Check, GREEN, &m),
                    Job::Err(m) => widgets::hint(ui, Icon::Warning, ORANGE, &m),
                    Job::Idle => {}
                }
                if let Some(e) = &error {
                    widgets::hint(ui, Icon::Warning, ORANGE, &format!("Couldn't read container status: {e}"));
                }

                if st.cfg.has_vpn() {
                    let pv = catalog::vpn(&st.cfg.vpn.provider);
                    widgets::group(ui, |g| {
                        let up = vpn_ip.is_some();
                        let lead = pv.map(|p| Lead::Logo(p.id, Icon::Shield, p.color)).unwrap_or(Lead::Icon(Icon::Shield, TEAL));
                        let sub = format!("{} · {}", pv.map(|p| p.name).unwrap_or("VPN"), vpn_ip.clone().unwrap_or_else(|| "checking".into()));
                        g.row(Some(lead), if up { "Downloads are private" } else { "Waiting for the VPN" }, &sub, |ui| {
                            widgets::status_dot(ui, if up { GREEN } else { ORANGE }, true);
                        });
                    });
                    ui.add_space(6.0);
                }

                let mut logs_for: Option<String> = None;
                let mut restart: Option<String> = None;
                widgets::grid(ui, ids.len(), 210.0, 70.0, |ui, i, size| {
                    let id = ids[i];
                    let s = service(id);
                    let state = services.get(id).cloned().unwrap_or_default();
                    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
                    let p = ui.painter().clone();
                    surface(&p, rect, 12.0, None, hover);
                    let lr = Rect::from_min_size(Pos2::new(rect.min.x + 14.0, rect.center().y - 18.0), Vec2::splat(36.0));
                    if !logos::paint(&p, id, lr) {
                        widgets::badge(&p, lr, icons::for_service(id), s.color);
                    }
                    p.text(Pos2::new(lr.max.x + 12.0, rect.center().y - 9.0), Align2::LEFT_CENTER, s.name, medium(14.0), TEXT);
                    let (dot, txt) = if state.state.is_empty() {
                        (GREY, "…")
                    } else if state.running() && state.web != Some(false) && state.health != "unhealthy" {
                        (GREEN, if state.health == "starting" { "Starting" } else { "Running" })
                    } else if state.running() {
                        (YELLOW, "Waking up")
                    } else {
                        (RED, "Stopped")
                    };
                    let dp = Pos2::new(lr.max.x + 16.0, rect.center().y + 11.0);
                    p.circle_filled(dp, 3.5, dot);
                    p.text(dp + Vec2::new(8.0, 0.0), Align2::LEFT_CENTER, txt, regular(12.0), TEXT_DIM);
                    let url = links.get(id).cloned().unwrap_or_else(|| compose::public_url(&st.cfg, id));
                    if ui.rect_contains_pointer(rect) {
                        let fr = Rect::from_min_max(Pos2::new(rect.center().x, rect.min.y), Pos2::new(rect.max.x - 10.0, rect.max.y));
                        let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(fr).layout(egui::Layout::right_to_left(egui::Align::Center)));
                        bui.spacing_mut().item_spacing.x = 4.0;
                        if widgets::icon_button(&mut bui, Icon::Refresh, "Restart").clicked() {
                            restart = Some(id.to_string());
                        }
                        if widgets::icon_button(&mut bui, Icon::List, "Logs").clicked() {
                            logs_for = Some(id.to_string());
                        }
                    }
                    if s.port.is_some() && resp.clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(&url));
                    }
                    if s.port.is_some() {
                        resp.on_hover_text(format!("Open {url}")).on_hover_cursor(egui::CursorIcon::PointingHand);
                    }
                });
                if let Some(id) = restart {
                    run_action(st, vec!["compose".into(), "restart".into(), id.clone()], format!("Restarting {}", service(&id).name));
                }
                if let Some(id) = logs_for {
                    open_logs(st, &id);
                }

                let steps = next_steps(st);
                if !steps.is_empty() {
                    widgets::section(ui, "Next steps");
                    widgets::group(ui, |g| {
                        for (id, text, url) in &steps {
                            let s = service(id);
                            if g.link(Lead::Logo(s.id, icons::for_service(id), s.color), text, "").clicked() {
                                match (id, url) {
                                    (&"maintainerr", _) => {
                                        let mut items = vec!["Open Maintainerr › Settings and connect your media server, Radarr and Sonarr (hosts 'radarr', 'sonarr'; keys under the key button).".to_string()];
                                        for p in catalog::CLEANUP_PRESETS {
                                            if let Some(r) = st.cfg.cleanup_rule(p.id) {
                                                if r.enabled {
                                                    items.push(format!("{}: {}", p.title, p.rule.replace("{d}", &r.days.to_string())));
                                                }
                                            }
                                        }
                                        let refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();
                                        let url = links.get("maintainerr").cloned().unwrap_or_else(|| compose::public_url(&st.cfg, "maintainerr"));
                                        widgets::open_sheet(g.ui.ctx(), Sheet::new("Your cleanup rules", Icon::Trash, s.color).logo("maintainerr").steps(&refs).link("Open Maintainerr", &url));
                                    }
                                    (&"cloudflared", _) => {
                                        let text = compose::cf_routes(&st.cfg).iter().map(|(h, s, _)| format!("{h:<30} › {s}")).collect::<Vec<_>>().join("\n");
                                        widgets::open_sheet(g.ui.ctx(), Sheet::new("Public hostnames", Icon::Cloud, s.color).logo("cloudflare").text("In your tunnel › Public Hostname, add each line (hostname › service). Then protect them with an Access policy for your email.").code(&text).link("Open Cloudflare", "https://one.dash.cloudflare.com/"));
                                    }
                                    (_, Some(u)) => g.ui.ctx().open_url(egui::OpenUrl::new_tab(links.get(*id).cloned().unwrap_or(u.clone()))),
                                    _ => {}
                                }
                            }
                        }
                    });
                }
                ui.add_space(30.0);
            });
        });
    });
    action
}

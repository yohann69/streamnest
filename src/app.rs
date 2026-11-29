//! App shell: state, navigation, sidebar, header, footer, background and transitions.

use crate::catalog::{self, service};
use crate::deploy::DeployState;
use crate::health::Monitor;
use crate::icons::{self, Icon};
use crate::model::{Config, RemoteAccess, Streaming, TargetKind};
use crate::screens;
use crate::splash::{Splash, SplashAction};
use crate::theme::*;
use crate::util::{shared, Shared};
use crate::widgets::{self, Lead};
use eframe::egui::{self, Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, Sense, UiBuilder, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    Welcome,
    Destination,
    Docker,
    Library,
    Account,
    Downloader,
    Vpn,
    Indexers,
    Automation,
    Languages,
    Quality,
    Music,
    Streaming,
    Cleanup,
    Extras,
    Remote,
    Review,
    Install,
    Dashboard,
}

pub const ALL_WIZARD: &[Screen] = &[
    Screen::Destination,
    Screen::Docker,
    Screen::Library,
    Screen::Account,
    Screen::Downloader,
    Screen::Vpn,
    Screen::Indexers,
    Screen::Automation,
    Screen::Languages,
    Screen::Quality,
    Screen::Music,
    Screen::Streaming,
    Screen::Cleanup,
    Screen::Extras,
    Screen::Remote,
    Screen::Review,
];

pub struct Meta {
    pub title: &'static str,
    pub nav: &'static str,
    pub subtitle: &'static str,
    pub icon: Icon,
    pub color: Color32,
    /// Brand logo shown as the screen illustration, when the screen is about one service.
    pub logo: Option<&'static str>,
}

pub fn meta(s: Screen, c: &Config) -> Meta {
    let m = |title, nav, subtitle, icon, color, logo| Meta { title, nav, subtitle, icon, color, logo };
    match s {
        Screen::Welcome => m("Welcome", "Welcome", "", Icon::Play, PINK, None),
        Screen::Destination => m("Where should it run?", "Location", "Pick the computer that will host your media.", Icon::Monitor, INDIGO, None),
        Screen::Docker => m("Docker", "Docker", "Each app runs in its own container.", Icon::Cube, BLUE, Some("docker")),
        Screen::Library => m("What do you want to enjoy?", "Library", "Choose one or more.", Icon::Sparkles, VIOLET, None),
        Screen::Account => m("Your account", "Account", "One login for every app.", Icon::Person, PURPLE, None),
        Screen::Downloader => m("Download client", "Downloads", "The app that fetches your files.", Icon::Download, service(c.torrent.id()).color, Some(c.torrent.id())),
        Screen::Vpn => {
            let p = catalog::vpn(&c.vpn.provider);
            m("Stay private", "VPN", "Downloads go through your VPN.", Icon::Shield, p.map(|p| p.color).unwrap_or(TEAL), p.map(|p| p.id).or(Some("gluetun")))
        }
        Screen::Indexers => m("Sources", "Sources", "Where your apps look for new releases.", Icon::Search, ORANGE, Some("prowlarr")),
        Screen::Automation => m("Movies & TV", "Movies & TV", "Add a title once, it arrives on its own.", Icon::Film, rgb(0x22B8F0), None),
        Screen::Languages => m("Languages", "Languages", "Audio and subtitles, the way you like them.", Icon::Language, rgb(0x4F7CFF), None),
        Screen::Quality => m("Video quality", "Quality", "Picture quality versus disk space.", Icon::Sliders, rgb(0xF59E0B), None),
        Screen::Music => m("Music", "Music", "New albums from the artists you follow.", Icon::Music, GREEN, Some("lidarr")),
        Screen::Streaming => m("Watch anywhere", "Streaming", "Your own streaming app, on every screen.", Icon::Play, c.streaming.id().map(|i| service(i).color).unwrap_or(PINK), c.streaming.id()),
        Screen::Cleanup => m("Keep space free", "Cleanup", "Remove what's been watched.", Icon::Trash, rgb(0xEC4899), Some("maintainerr")),
        Screen::Extras => m("Extras", "Extras", "Optional companions.", Icon::Sparkles, YELLOW, None),
        Screen::Remote => match c.remote_access {
            RemoteAccess::Cloudflare => m("Remote access", "Remote access", "Check on things while you're away.", Icon::Globe, service("cloudflared").color, Some("cloudflare")),
            RemoteAccess::Tailscale => m("Remote access", "Remote access", "Check on things while you're away.", Icon::Globe, service("tailscale").color, Some("tailscale")),
            RemoteAccess::None => m("Remote access", "Remote access", "Check on things while you're away.", Icon::Globe, CYAN, None),
        },
        Screen::Review => m("Ready to install", "Review", "Nothing changes until you press Install.", Icon::Check, PINK, None),
        Screen::Install => m("Installing", "Install", "", Icon::Download, PINK, None),
        Screen::Dashboard => m("Mission control", "Dashboard", "", Icon::Grid, PINK, None),
    }
}

impl Meta {
    pub fn lead(&self) -> Lead {
        match self.logo {
            Some(id) => Lead::Logo(id, self.icon, self.color),
            None => Lead::Icon(self.icon, self.color),
        }
    }
}

pub fn flow(c: &Config) -> Vec<Screen> {
    ALL_WIZARD
        .iter()
        .copied()
        .filter(|s| match s {
            Screen::Automation | Screen::Languages => c.movies || c.tv,
            Screen::Quality => c.use_sonarr() || c.use_radarr(),
            Screen::Music => c.music,
            Screen::Cleanup => c.maintainerr_possible(),
            _ => true,
        })
        .collect()
}

#[derive(Clone, Default)]
pub enum Job {
    #[default]
    Idle,
    Running(String),
    Ok(String),
    Err(String),
}

impl Job {
    pub fn running(&self) -> bool {
        matches!(self, Job::Running(_))
    }
}

#[derive(Clone, Default)]
pub struct DockerCheck {
    pub running: bool,
    pub done: bool,
    pub version: Option<String>,
    pub compose: Option<String>,
    pub daemon_ok: bool,
    pub error: String,
    pub orbstack: bool,
    pub docker_desktop: bool,
    pub brew: bool,
    pub winget: bool,
}

impl DockerCheck {
    pub fn ok(&self) -> bool {
        self.done && self.version.is_some() && self.compose.is_some() && self.daemon_ok
    }
}

pub struct State {
    pub cfg: Config,
    pub ctx: egui::Context,
    pub ssh_test: Shared<Job>,
    pub docker: Shared<DockerCheck>,
    pub docker_install: Shared<Job>,
    pub docker_checked_for: String,
    pub docker_skip: bool,
    pub deploy: Shared<DeployState>,
    pub monitor: Option<Monitor>,
    pub action: Shared<Job>,
    pub logs_view: Option<(String, Shared<Job>)>,
    pub vpn_paste: String,
    pub vpn_changing: bool,
    pub idx_filter: usize,
    pub idx_search: String,
    pub show_logs: bool,
    pub port_conflicts: Vec<(String, u16, u16)>,
    pub ports_checked: bool,
    pub demo: bool,
    pub jump: Option<Screen>,
}

impl State {
    pub fn save(&self) {
        if self.demo {
            return;
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.cfg) {
            let _ = std::fs::write(crate::util::config_file(), s);
        }
    }
}

pub struct App {
    pub st: State,
    splash: Splash,
    pub screen: Screen,
    visited: Vec<Screen>,
    changed_at: f64,
    accent: [f32; 3],
    shots: Option<crate::shots::Shots>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        let loaded: Option<Config> = std::fs::read_to_string(crate::util::config_file()).ok().and_then(|s| serde_json::from_str(&s).ok());
        let st = State {
            cfg: loaded.unwrap_or_default(),
            ctx: cc.egui_ctx.clone(),
            ssh_test: shared(Job::Idle),
            docker: shared(DockerCheck::default()),
            docker_install: shared(Job::Idle),
            docker_checked_for: String::new(),
            docker_skip: false,
            deploy: shared(DeployState::default()),
            monitor: None,
            action: shared(Job::Idle),
            logs_view: None,
            vpn_paste: String::new(),
            vpn_changing: false,
            idx_filter: 0,
            idx_search: String::new(),
            show_logs: false,
            port_conflicts: vec![],
            ports_checked: false,
            demo: false,
            jump: None,
        };
        let mut app = App { st, splash: Splash::default(), screen: Screen::Welcome, visited: vec![], changed_at: 0.0, accent: [236.0, 72.0, 153.0], shots: crate::shots::Shots::from_env() };
        if let Some(s) = app.shots.as_mut() {
            s.prepare(&mut app.st);
        }
        app
    }

    pub fn go(&mut self, s: Screen, now: f64) {
        if s == self.screen {
            return;
        }
        self.st.save();
        if !self.visited.contains(&s) {
            self.visited.push(s);
        }
        if s == Screen::Dashboard && self.st.monitor.is_none() && !self.st.demo {
            self.st.monitor = Some(Monitor::start(self.st.cfg.clone(), self.st.ctx.clone()));
        }
        if s != Screen::Dashboard && !self.st.demo {
            self.st.monitor = None;
        }
        if s == Screen::Review {
            self.st.ports_checked = false;
        }
        self.screen = s;
        self.changed_at = now;
    }

    fn next(&mut self, now: f64) {
        if self.screen == Screen::Review {
            crate::deploy::start(self.st.cfg.clone(), self.st.deploy.clone(), self.st.ctx.clone());
            self.go(Screen::Install, now);
            return;
        }
        let f = flow(&self.st.cfg);
        if let Some(i) = f.iter().position(|s| *s == self.screen) {
            if i + 1 < f.len() {
                self.go(f[i + 1], now);
            }
        }
    }

    fn back(&mut self, now: f64) {
        let f = flow(&self.st.cfg);
        match f.iter().position(|s| *s == self.screen) {
            Some(i) if i > 0 => self.go(f[i - 1], now),
            _ => self.go(Screen::Welcome, now),
        }
    }

    /// Calm background: neutral base with one soft wash of the screen's color.
    fn paint_background(&mut self, ui: &egui::Ui, rect: Rect, target: Color32, dt: f32, now: f64) -> bool {
        let tgt = [target.r() as f32, target.g() as f32, target.b() as f32];
        let mut moving = false;
        for i in 0..3 {
            let d = tgt[i] - self.accent[i];
            if d.abs() > 0.5 {
                moving = true;
            }
            self.accent[i] += d * (dt * 4.0).min(1.0);
        }
        let acc = Color32::from_rgb(self.accent[0] as u8, self.accent[1] as u8, self.accent[2] as u8);
        let p = ui.painter();
        p.rect_filled(rect, 0.0, BG);
        // Slowly drifting colour shapes (each completes its path in ~1–2 minutes).
        let t = now as f32;
        let (w, h) = (rect.width(), rect.height());
        let r = w.max(h);
        let blobs = [
            (0.62f32, -0.05f32, 0.70f32, acc, 0.24f32, 0.050f32, 0.0f32),
            (0.18, 0.95, 0.55, partner(acc), 0.15, 0.037, 1.7),
            (0.95, 0.70, 0.45, mix(acc, CYAN, 0.45), 0.12, 0.043, 3.1),
            (0.30, 0.25, 0.40, mix(acc, PINK, 0.5), 0.09, 0.031, 4.6),
        ];
        for (bx, by, size, col, a, speed, phase) in blobs {
            let ang = t * speed + phase;
            let c = Pos2::new(rect.min.x + w * (bx + 0.16 * ang.sin()), rect.min.y + h * (by + 0.12 * (ang * 0.8).cos()));
            let breathe = 1.0 + 0.08 * (ang * 1.3).sin();
            glow(p, c, r * size * breathe, alpha(col, a));
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        moving
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, rect: Rect, now: f64) {
        let p = ui.painter().clone();
        p.rect_filled(rect, 0.0, alpha(SIDEBAR, 0.82));
        p.line_segment([rect.right_top(), rect.right_bottom()], egui::Stroke::new(1.0_f32, white(10)));
        let top = if cfg!(target_os = "macos") { 52.0 } else { 24.0 };
        let logo = Rect::from_min_size(Pos2::new(rect.min.x + 20.0, rect.min.y + top), Vec2::splat(28.0));
        crate::splash::paint_logo(&p, logo, 1.0);
        p.text(Pos2::new(logo.max.x + 10.0, logo.center().y), Align2::LEFT_CENTER, "StreamNest", bold(15.5), TEXT);

        let f = flow(&self.st.cfg);
        let cur = f.iter().position(|s| *s == self.screen);
        let mut y = logo.max.y + 22.0;
        let row_h = ((rect.max.y - y - 56.0) / f.len() as f32).clamp(28.0, 34.0);
        for (i, s) in f.iter().enumerate() {
            let m = meta(*s, &self.st.cfg);
            let r = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, y), Vec2::new(rect.width() - 20.0, row_h - 2.0));
            let reachable = self.visited.contains(s) || cur.map(|c| i <= c).unwrap_or(false);
            let resp = ui.interact(r, ui.id().with(("nav", i)), if reachable { Sense::click() } else { Sense::hover() });
            let active = *s == self.screen;
            if active {
                p.rect_filled(r, CornerRadius::same(8), white(18));
            } else if resp.hovered() && reachable {
                p.rect_filled(r, CornerRadius::same(8), white(8));
            }
            let ir = Rect::from_center_size(Pos2::new(r.min.x + 18.0, r.center().y), Vec2::splat(15.0));
            let ic = if reachable { m.color } else { alpha(m.color, 0.45) };
            icons::paint(&p, m.icon, ir, ic);
            let tc = if active { TEXT } else if reachable { TEXT_DIM } else { TEXT_FAINT };
            p.text(Pos2::new(r.min.x + 36.0, r.center().y), Align2::LEFT_CENTER, m.nav, if active { medium(13.5) } else { regular(13.5) }, tc);
            if cur.map(|c| i < c).unwrap_or(false) && !active {
                icons::paint(&p, Icon::Check, Rect::from_center_size(Pos2::new(r.max.x - 14.0, r.center().y), Vec2::splat(10.0)), alpha(TEXT_FAINT, 0.9));
            }
            if resp.clicked() && reachable && !active {
                self.go(*s, now);
            }
            if reachable {
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            y += row_h;
        }
        let (icon, line) = match self.st.cfg.target {
            TargetKind::Local => (Icon::Monitor, "This computer".to_string()),
            TargetKind::Remote => (Icon::Server, if self.st.cfg.remote.host.is_empty() { "Remote computer".into() } else { self.st.cfg.remote.host.clone() }),
        };
        let fy = rect.max.y - 26.0;
        icons::paint(&p, icon, Rect::from_center_size(Pos2::new(rect.min.x + 28.0, fy), Vec2::splat(13.0)), TEXT_FAINT);
        p.text(Pos2::new(rect.min.x + 44.0, fy), Align2::LEFT_CENTER, crate::util::truncate(&line, 22), regular(12.0), TEXT_FAINT);
    }

    fn header(ui: &mut egui::Ui, m: &Meta) {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 84.0), Sense::hover());
        widgets::hero(ui.painter(), r.center(), 76.0, m.lead());
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(m.title).font(bold(26.0)).color(TEXT));
            ui.add_space(-4.0);
            ui.label(egui::RichText::new(m.subtitle).font(regular(14.5)).color(TEXT_DIM));
        });
        ui.add_space(22.0);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        if let Some(mut shots) = self.shots.take() {
            shots.tick(self, ctx);
            self.shots = Some(shots);
        }
        {
            let mut d = self.st.deploy.lock().unwrap();
            if let Some(c) = d.final_config.take() {
                drop(d);
                self.st.cfg = c;
                self.st.save();
            }
        }
        if let Some(j) = self.st.jump.take() {
            self.go(j, now);
        }

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)).show(ctx, |ui| {
            let full = ui.max_rect();
            let m = meta(self.screen, &self.st.cfg);
            if self.paint_background(ui, full, m.color, dt, now) {
                ctx.request_repaint();
            }
            #[cfg(target_os = "macos")]
            {
                let drag = Rect::from_min_size(full.min, Vec2::new(full.width(), 30.0));
                let r = ui.interact(drag, ui.id().with("drag"), Sense::click_and_drag());
                if r.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if r.double_clicked() {
                    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                }
            }
            match self.screen {
                Screen::Welcome => {
                    let installed = self.st.cfg.installed;
                    match self.splash.ui(ui, full, now, installed) {
                        SplashAction::Start => {
                            let first = flow(&self.st.cfg)[0];
                            self.go(first, now);
                        }
                        SplashAction::Dashboard => self.go(Screen::Dashboard, now),
                        SplashAction::None => {}
                    }
                }
                Screen::Install => {
                    let mut ui2 = ui.new_child(UiBuilder::new().max_rect(full.shrink2(Vec2::new(40.0, 30.0))));
                    if let Some(a) = screens::install::ui(&mut ui2, &mut self.st) {
                        match a {
                            screens::install::Action::Dashboard => self.go(Screen::Dashboard, now),
                            screens::install::Action::Back => self.go(Screen::Review, now),
                            screens::install::Action::Retry => crate::deploy::start(self.st.cfg.clone(), self.st.deploy.clone(), ctx.clone()),
                        }
                    }
                }
                Screen::Dashboard => {
                    let mut ui2 = ui.new_child(UiBuilder::new().max_rect(full.shrink2(Vec2::new(36.0, 0.0))));
                    if let Some(a) = screens::dashboard::ui(&mut ui2, &mut self.st) {
                        match a {
                            screens::dashboard::Action::Modify => {
                                self.visited = ALL_WIZARD.to_vec();
                                self.go(Screen::Destination, now);
                            }
                            screens::dashboard::Action::Home => self.go(Screen::Welcome, now),
                        }
                    }
                }
                _ => self.wizard(ui, ctx, full, now),
            }
        });
        screens::dashboard::logs_window(ctx, &mut self.st);
        widgets::sheet_overlay(ctx);
        let _ = Streaming::None;
    }
}

impl App {
    fn wizard(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, full: Rect, now: f64) {
        let side = Rect::from_min_size(full.min, Vec2::new(214.0, full.height()));
        self.sidebar(ui, side, now);

        let content = Rect::from_min_max(Pos2::new(side.max.x, full.min.y), full.max);
        let footer_h = 84.0;
        let body = Rect::from_min_max(content.min + Vec2::new(0.0, if cfg!(target_os = "macos") { 28.0 } else { 12.0 }), Pos2::new(content.max.x, content.max.y - footer_h));

        let t = ((now - self.changed_at) as f32 / 0.3).clamp(0.0, 1.0);
        let e = ease_out_cubic(t);
        if t < 1.0 {
            ctx.request_repaint();
        }
        let m = meta(self.screen, &self.st.cfg);

        let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        body_ui.set_clip_rect(body);
        body_ui.multiply_opacity(e);
        egui::ScrollArea::vertical().id_salt(("body", self.screen as u8)).auto_shrink([false, false]).show(&mut body_ui, |ui| {
            let max_w = 640.0f32.min(ui.available_width() - 80.0);
            let pad = ((ui.available_width() - max_w) / 2.0).max(40.0);
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(max_w);
                    ui.add_space(26.0 + (1.0 - e) * 10.0);
                    Self::header(ui, &m);
                    let st = &mut self.st;
                    match self.screen {
                        Screen::Destination => screens::destination::ui(ui, st),
                        Screen::Docker => screens::docker::ui(ui, st),
                        Screen::Library => screens::library::ui(ui, st),
                        Screen::Account => screens::account::ui(ui, st),
                        Screen::Downloader => screens::downloader::ui(ui, st),
                        Screen::Vpn => screens::vpn::ui(ui, st),
                        Screen::Indexers => screens::indexers::ui(ui, st),
                        Screen::Automation => screens::automation::ui(ui, st),
                        Screen::Languages => screens::languages::ui(ui, st),
                        Screen::Quality => screens::quality::ui(ui, st),
                        Screen::Music => screens::music::ui(ui, st),
                        Screen::Streaming => screens::streaming::ui(ui, st),
                        Screen::Cleanup => screens::cleanup::ui(ui, st),
                        Screen::Extras => screens::extras::ui(ui, st),
                        Screen::Remote => screens::remote::ui(ui, st),
                        Screen::Review => screens::review::ui(ui, st),
                        _ => {}
                    }
                    ui.add_space(16.0);
                });
            });
        });

        // footer: back on the left, one main action in the middle, progress on the right
        let validity = screens::validate(self.screen, &self.st);
        let f = flow(&self.st.cfg);
        let idx = f.iter().position(|s| *s == self.screen).unwrap_or(0);
        let bar = Rect::from_min_max(Pos2::new(content.min.x + 32.0, content.max.y - footer_h), Pos2::new(content.max.x - 32.0, content.max.y - 12.0));
        let mut left = ui.new_child(UiBuilder::new().max_rect(bar).layout(Layout::left_to_right(Align::Center)));
        if widgets::text_button(&mut left, "‹  Back", TEXT_DIM).clicked() {
            self.back(now);
        }
        let mut right = ui.new_child(UiBuilder::new().max_rect(bar).layout(Layout::right_to_left(Align::Center)));
        match &validity {
            Err(msg) => {
                right.label(egui::RichText::new(msg).font(regular(13.0)).color(TEXT_DIM));
            }
            Ok(()) => {
                right.label(egui::RichText::new(format!("{} of {}", idx + 1, f.len())).font(regular(13.0)).color(TEXT_FAINT));
            }
        }
        let label = if self.screen == Screen::Review { "Install" } else { "Continue" };
        let bw = 200.0;
        let center = Rect::from_center_size(Pos2::new(content.center().x, bar.center().y), Vec2::new(bw, 46.0));
        let mut mid = ui.new_child(UiBuilder::new().max_rect(center).layout(Layout::left_to_right(Align::Center)));
        mid.spacing_mut().item_spacing.x = 0.0;
        let enabled = validity.is_ok();
        let r = big_button(&mut mid, label, m.color, enabled, bw);
        if r.clicked() || (enabled && ctx.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command)) {
            self.next(now);
        }
    }
}

/// The single, wide main action at the bottom of each screen.
fn big_button(ui: &mut egui::Ui, text: &str, color: Color32, enabled: bool, w: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 46.0), if enabled { Sense::click() } else { Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.12);
    let p = ui.painter();
    if enabled {
        p.rect_filled(rect.expand(3.0 * hover), CornerRadius::same(26), alpha(color, 0.18 * hover));
        gradient_rounded(p, rect, 23.0, lighten(color, 0.08 + 0.06 * hover), darken(color, 0.06), Vec2::new(0.0, 1.0));
    } else {
        p.rect_filled(rect, CornerRadius::same(23), white(14));
    }
    p.text(rect.center(), Align2::CENTER_CENTER, text, bold(15.0), if enabled { Color32::WHITE } else { TEXT_FAINT });
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

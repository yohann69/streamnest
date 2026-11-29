use crate::app::{DockerCheck, Job, State};
use crate::icons::{self, Icon};
use crate::model::TargetKind;
use crate::target::Target;
use crate::theme::*;
use crate::util::{command, find_program};
use crate::widgets::{self, Lead, Sheet};
use eframe::egui::{self, Pos2, Rect, Sense, Vec2};

const LINUX_CMD: &str = "curl -fsSL https://get.docker.com | sudo sh && sudo usermod -aG docker $USER";

fn target_key(st: &State) -> String {
    format!("{:?}{}{}", st.cfg.target, st.cfg.remote.host, st.cfg.remote.user)
}

pub fn start_check(st: &mut State) {
    st.docker_checked_for = target_key(st);
    let t = Target::from_config(&st.cfg);
    let sh = st.docker.clone();
    let ctx = st.ctx.clone();
    let local = st.cfg.target == TargetKind::Local;
    *sh.lock().unwrap() = DockerCheck { running: true, ..Default::default() };
    std::thread::spawn(move || {
        let mut d = DockerCheck::default();
        match t.docker(&["--version"]) {
            Ok(o) if o.ok() => {
                d.version = Some(o.stdout.trim().trim_start_matches("Docker version ").split(',').next().unwrap_or("").to_string());
                if let Ok(c) = t.docker(&["compose", "version", "--short"]) {
                    if c.ok() {
                        d.compose = Some(c.stdout.trim().to_string());
                    }
                }
                match t.docker(&["info", "--format", "{{.ServerVersion}}"]) {
                    Ok(i) if i.ok() => d.daemon_ok = true,
                    Ok(i) => d.error = i.text(),
                    Err(e) => d.error = e,
                }
            }
            Ok(o) => d.error = o.text(),
            Err(e) => d.error = e,
        }
        if local {
            d.orbstack = std::path::Path::new("/Applications/OrbStack.app").exists();
            d.docker_desktop = std::path::Path::new("/Applications/Docker.app").exists() || std::path::Path::new("C:\\Program Files\\Docker\\Docker\\Docker Desktop.exe").exists();
            d.brew = find_program("brew").is_some();
            d.winget = find_program("winget").is_some();
        }
        d.done = true;
        *sh.lock().unwrap() = d;
        ctx.request_repaint();
    });
}

fn run_install(st: &State, program: &str, args: &[&str], label: &str) {
    let job = st.docker_install.clone();
    let ctx = st.ctx.clone();
    let prog = find_program(program).map(|p| p.to_string_lossy().to_string()).unwrap_or(program.to_string());
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    *job.lock().unwrap() = Job::Running(label.to_string());
    std::thread::spawn(move || {
        let r = command(&prog).args(&args).output();
        *job.lock().unwrap() = match r {
            Ok(o) if o.status.success() => Job::Ok("Installed. Open it once, then check again.".into()),
            Ok(o) => Job::Err(crate::util::truncate(String::from_utf8_lossy(&o.stderr).trim(), 200)),
            Err(e) => Job::Err(e.to_string()),
        };
        ctx.request_repaint();
    });
}

fn open_app(name: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = command("open").args(["-a", name]).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = name;
        let _ = command("cmd").args(["/C", "start", "", "C:\\Program Files\\Docker\\Docker\\Docker Desktop.exe"]).spawn();
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = name;
    }
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    if st.docker_checked_for != target_key(st) && !st.demo {
        start_check(st);
    }
    let d = st.docker.lock().unwrap().clone();
    let remote = st.cfg.target == TargetKind::Remote;
    let checking = d.running || !d.done;
    let perm = d.error.to_ascii_lowercase().contains("permission denied");
    let (col, icon, title, sub) = if checking {
        (BLUE, Icon::Search, "Looking for Docker…".to_string(), "One moment.".to_string())
    } else if d.ok() {
        (GREEN, Icon::Check, "Docker is ready".to_string(), format!("Version {}", d.version.clone().unwrap_or_default()))
    } else if d.version.is_some() && perm {
        (ORANGE, Icon::Lock, "Docker needs permission".to_string(), "Your user can't use Docker yet.".to_string())
    } else if d.version.is_some() && !d.daemon_ok {
        (ORANGE, Icon::Power, "Docker isn't running".to_string(), "Start it, then check again.".to_string())
    } else {
        (RED, Icon::Download, "Docker isn't installed".to_string(), "It's free and takes a couple of minutes.".to_string())
    };

    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 72.0), Sense::hover());
    surface(ui.painter(), rect, 12.0, None, 0.0);
    let c = Pos2::new(rect.min.x + 36.0, rect.center().y);
    if checking {
        widgets::spinner(ui, c, 14.0, col);
    } else {
        ui.painter().circle_filled(c, 16.0, col);
        icons::paint(ui.painter(), icon, Rect::from_center_size(c, Vec2::splat(15.0)), egui::Color32::WHITE);
    }
    ui.painter().text(Pos2::new(rect.min.x + 64.0, rect.center().y - 9.0), egui::Align2::LEFT_CENTER, &title, bold(15.0), TEXT);
    ui.painter().text(Pos2::new(rect.min.x + 64.0, rect.center().y + 11.0), egui::Align2::LEFT_CENTER, &sub, regular(13.0), TEXT_DIM);
    let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(16.0, 0.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
    if !checking && widgets::icon_button(&mut bui, Icon::Refresh, "Check again").clicked() {
        start_check(st);
    }
    ui.add_space(8.0);
    if checking || d.ok() {
        return;
    }

    if d.version.is_some() && perm {
        widgets::hint(ui, Icon::Info, TEXT_DIM, "Run this once on the machine, then sign out and back in:");
        widgets::code_block(ui, "perm", "sudo usermod -aG docker $USER", 40.0);
    } else if d.version.is_some() && !d.daemon_ok {
        ui.horizontal(|ui| {
            if remote {
                widgets::hint(ui, Icon::Info, TEXT_DIM, "On the server: sudo systemctl enable --now docker");
            } else {
                if d.orbstack && widgets::secondary_icon(ui, "Open OrbStack", Icon::Power).clicked() {
                    open_app("OrbStack");
                }
                if (d.docker_desktop || cfg!(windows)) && widgets::secondary_icon(ui, "Open Docker Desktop", Icon::Power).clicked() {
                    open_app("Docker");
                }
            }
        });
    } else if remote || cfg!(target_os = "linux") {
        widgets::code_block(ui, "linuxcmd", LINUX_CMD, 44.0);
        ui.horizontal(|ui| {
            widgets::copy_button(ui, "Copy command", LINUX_CMD);
            widgets::info(ui, || {
                Sheet::new("Installing Docker on Linux", Icon::Server, BLUE)
                    .logo("docker")
                    .text("Paste this in a terminal on the machine. It works on Ubuntu, Debian, Raspberry Pi OS and Fedora.")
                    .text("On a Synology or QNAP NAS, install 'Container Manager' or 'Container Station' from its app center instead.")
            });
        });
    } else {
        let job = st.docker_install.lock().unwrap().clone();
        let mac = cfg!(target_os = "macos");
        let mut act: Option<usize> = None;
        let n = if mac { 2 } else { 1 };
        widgets::grid(ui, n, 220.0, 150.0, |ui, i, size| {
            let r = if mac && i == 0 {
                widgets::tile(ui, false, Lead::Logo("orbstack", Icon::Cube, rgb(0x6E56CF)), "OrbStack", "Fast and light. Free for personal use.", Some("Recommended"), size)
            } else {
                widgets::tile(ui, false, Lead::Logo("docker", Icon::Cube, BLUE), "Docker Desktop", "The official app.", if mac { None } else { Some("Recommended") }, size)
            };
            if r.clicked() {
                act = Some(i);
            }
        });
        if let Some(i) = act {
            if job.running() {
            } else if mac && d.brew {
                if i == 0 {
                    run_install(st, "brew", &["install", "--cask", "orbstack"], "Installing OrbStack…");
                } else {
                    run_install(st, "brew", &["install", "--cask", "docker"], "Installing Docker Desktop…");
                }
            } else if !mac && d.winget {
                run_install(st, "winget", &["install", "-e", "--id", "Docker.DockerDesktop"], "Installing Docker Desktop…");
            } else {
                ui.ctx().open_url(egui::OpenUrl::new_tab(if mac && i == 0 { "https://orbstack.dev/download" } else { "https://www.docker.com/products/docker-desktop/" }));
            }
        }
        match job {
            Job::Running(m) => {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    widgets::spinner(ui, r.center(), 6.0, BLUE);
                    ui.label(egui::RichText::new(m).color(TEXT_DIM));
                });
            }
            Job::Ok(m) => widgets::hint(ui, Icon::Check, GREEN, &m),
            Job::Err(m) => widgets::hint(ui, Icon::Warning, ORANGE, &m),
            Job::Idle => widgets::hint(ui, Icon::Info, TEXT_FAINT, "Click one to install it."),
        }
    }
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        if widgets::text_button(ui, "I'll install it later", TEXT_FAINT).clicked() {
            st.docker_skip = true;
        }
    });
}

use crate::app::{Job, State};
use crate::icons::Icon;
use crate::model::{default_stack_dir, RemoteKind, TargetKind};
use crate::target::Target;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui::{self, Vec2};

fn ssh_sheet(user: &str, host: &str, port: u16) -> Sheet {
    let u = if user.is_empty() { "user" } else { user };
    let h = if host.is_empty() { "address" } else { host };
    Sheet::new("Connect with an SSH key", Icon::Key, CYAN)
        .text("StreamNest signs in to the other computer with an SSH key, so you never type a password here. You do this once.")
        .steps(&[
            "Open Terminal on this computer (PowerShell on Windows).",
            "Create a key if you don't have one: ssh-keygen -t ed25519, then press Enter three times.",
            "Send it to the other computer with the command below and type its password one last time.",
            "Come back and press Test.",
        ])
        .code(&format!("ssh-copy-id -p {port} {u}@{h}"))
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let mut pick: Option<TargetKind> = None;
    let c = &st.cfg;
    widgets::grid(ui, 2, 240.0, 150.0, |ui, i, size| {
        let r = if i == 0 {
            widgets::tile(ui, c.target == TargetKind::Local, Lead::Icon(Icon::Monitor, INDIGO), "This computer", "Simplest, if it stays on.", Some("Recommended"), size)
        } else {
            widgets::tile(ui, c.target == TargetKind::Remote, Lead::Icon(Icon::Server, CYAN), "Another computer", "A NAS or a server, over SSH.", None, size)
        };
        if r.clicked() {
            pick = Some(if i == 0 { TargetKind::Local } else { TargetKind::Remote });
        }
    });
    if let Some(k) = pick {
        if k != st.cfg.target {
            st.cfg.target = k;
            st.cfg.stack_dir = default_stack_dir(k);
            *st.ssh_test.lock().unwrap() = Job::Idle;
            st.docker_checked_for.clear();
        }
    }
    if st.cfg.target != TargetKind::Remote {
        return;
    }

    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        let mut k = if st.cfg.remote.kind == RemoteKind::Lan { 0 } else { 1 };
        if widgets::segmented(ui, &["Home network", "Online server"], &mut k) {
            st.cfg.remote.kind = if k == 0 { RemoteKind::Lan } else { RemoteKind::Online };
        }
    });
    ui.add_space(4.0);
    let c = &mut st.cfg;
    widgets::group(ui, |g| {
        g.input("Address", &mut c.remote.host, if c.remote.kind == RemoteKind::Lan { "192.168.1.50" } else { "my-server.com" }, false);
        g.input("User", &mut c.remote.user, "e.g. ubuntu", false);
    });

    let job = st.ssh_test.lock().unwrap().clone();
    ui.horizontal(|ui| {
        if widgets::secondary_icon(ui, "Test", Icon::Bolt).clicked() && !job.running() {
            let t = Target::from_config(&st.cfg);
            let sh = st.ssh_test.clone();
            let ctx = ui.ctx().clone();
            *sh.lock().unwrap() = Job::Running("Connecting…".into());
            std::thread::spawn(move || {
                let r = t.test();
                *sh.lock().unwrap() = match r {
                    Ok(s) => Job::Ok(s),
                    Err(e) => Job::Err(e),
                };
                ctx.request_repaint();
            });
        }
        match &job {
            Job::Running(m) => {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                widgets::spinner(ui, r.center(), 6.0, CYAN);
                ui.label(egui::RichText::new(m).color(TEXT_DIM));
            }
            Job::Ok(m) => widgets::hint(ui, Icon::Check, GREEN, &format!("Connected · {m}")),
            Job::Err(m) => widgets::hint(ui, Icon::Warning, ORANGE, m),
            Job::Idle => {}
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (u, h, p) = (st.cfg.remote.user.clone(), st.cfg.remote.host.clone(), st.cfg.remote.port);
            if widgets::text_button(ui, "How do I connect?", lighten(CYAN, 0.25)).clicked() {
                widgets::open_sheet(ui.ctx(), ssh_sheet(&u, &h, p));
            }
        });
    });
    if widgets::disclosure(ui, "Advanced") {
        let c = &mut st.cfg;
        widgets::group(ui, |g| {
            let mut port = c.remote.port.to_string();
            g.input("SSH port", &mut port, "22", false);
            c.remote.port = port.trim().parse().unwrap_or(22);
            g.input("SSH key", &mut c.remote.key_path, "Default key", false);
            g.input("Install folder", &mut c.stack_dir, "~/streamnest", false);
        });
    }
}

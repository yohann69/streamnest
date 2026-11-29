use crate::app::State;
use crate::icons::Icon;
use crate::model::TargetKind;
use crate::theme::*;
use crate::widgets::{self, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    widgets::group(ui, |g| {
        g.input("Username", &mut c.admin_user, "admin", false);
        g.input("Password", &mut c.admin_pass, "8+ characters", true);
    });
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        if widgets::text_button(ui, "Suggest a password", lighten(PURPLE, 0.35)).clicked() {
            c.admin_pass = crate::util::friendly_password();
        }
        ui.add_space(6.0);
        if widgets::text_button(ui, "Copy", TEXT_DIM).clicked() {
            ui.ctx().copy_text(c.admin_pass.clone());
        }
    });
    ui.add_space(10.0);
    widgets::group(ui, |g| {
        g.input("Media folder", &mut c.data_dir, "./data", false);
    });
    ui.horizontal(|ui| {
        widgets::hint(ui, Icon::Folder, TEXT_FAINT, "Use your biggest disk. Downloads and library share it.");
        widgets::info(ui, || {
            Sheet::new("How your files are organized", Icon::Folder, PURPLE)
                .text("Downloads land in torrents/ and are filed into media/. Because both live in the same folder, files are linked instead of copied: instant, and no extra space.")
                .text("Examples: /Volumes/Media on a Mac, D:\\Media on Windows, /mnt/storage on Linux.")
                .code("data/\n├─ torrents/   downloads\n└─ media/      your library\n   ├─ movies\n   ├─ tv\n   └─ music")
        });
    });
    ui.add_space(6.0);
    if widgets::disclosure(ui, "Advanced") {
        widgets::group(ui, |g| {
            g.input("Settings folder", &mut c.stack_dir, if c.target == TargetKind::Local { "~/StreamNest" } else { "~/streamnest" }, false);
            g.input("Time zone", &mut c.tz, "Europe/Paris", false);
            let mut u = c.puid.to_string();
            let mut gid = c.pgid.to_string();
            g.input("User ID", &mut u, "1000", false);
            g.input("Group ID", &mut gid, "1000", false);
            c.puid = u.trim().parse().unwrap_or(c.puid);
            c.pgid = gid.trim().parse().unwrap_or(c.pgid);
        });
    }
}

#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod api;
mod app;
mod catalog;
mod compose;
mod deploy;
mod health;
mod icons;
mod logos;
mod model;
mod screens;
mod shots;
mod splash;
mod target;
mod theme;
mod util;
mod widgets;

use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    if let Some(i) = std::env::args().position(|a| a == "--print-compose") {
        // Print what would be generated from the saved choices (or from a given config file).
        let path = std::env::args().nth(i + 1).map(std::path::PathBuf::from).unwrap_or_else(util::config_file);
        let cfg: model::Config = std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        println!("{}", compose::generate(&cfg).compose);
        return Ok(());
    }

    // Build helper: streamnest --export-icon <out.png> <size>
    if let Some(i) = std::env::args().position(|a| a == "--export-icon") {
        let out = std::env::args().nth(i + 1).expect("path");
        let size: u32 = std::env::args().nth(i + 2).and_then(|s| s.parse().ok()).unwrap_or(1024);
        let ic = theme::app_icon_sized(size);
        image::RgbaImage::from_raw(ic.width, ic.height, ic.rgba).expect("icon").save(out).expect("save");
        return Ok(());
    }

    // Headless install from a config file (scripting / CI): streamnest --install config.json
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--install") {
        let path = args.get(i + 1).expect("usage: streamnest --install <config.json>");
        let cfg: model::Config = serde_json::from_str(&std::fs::read_to_string(path).expect("cannot read config")).expect("invalid config");
        let st = util::shared(deploy::DeployState::default());
        deploy::start(cfg, st.clone(), egui::Context::default());
        let mut printed = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(400));
            let s = st.lock().unwrap();
            for l in &s.logs[printed..] {
                println!("{l}");
            }
            printed = s.logs.len();
            if s.finished {
                if let Some(c) = &s.final_config {
                    let _ = std::fs::write(path, serde_json::to_string_pretty(c).unwrap_or_default());
                }
                std::process::exit(if s.failed { 1 } else { 0 });
            }
        }
    }

    #[allow(unused_mut)]
    let mut vp = egui::ViewportBuilder::default()
        .with_title("StreamNest")
        .with_inner_size([1240.0, 800.0])
        .with_min_inner_size([1000.0, 660.0])
        .with_icon(Arc::new(theme::app_icon()));
    #[cfg(target_os = "macos")]
    {
        vp = vp.with_fullsize_content_view(true).with_titlebar_shown(false).with_title_shown(false);
    }
    let options = eframe::NativeOptions { viewport: vp, centered: true, ..Default::default() };
    eframe::run_native("StreamNest", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}

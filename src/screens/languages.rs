use crate::app::State;
use crate::catalog::LANGS;
use crate::icons::Icon;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

const ACCENT: egui::Color32 = rgb(0x4F7CFF);

fn chips(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::new(6.0, 6.0);
        f(ui);
    });
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let p = &mut st.cfg.prefs;
    let shown = 7;

    ui.horizontal(|ui| {
        widgets::section(ui, "Audio");
        widgets::info(ui, || {
            Sheet::new("Audio", Icon::Language, ACCENT)
                .text("Original keeps the language the film was made in. A language makes your apps prefer releases dubbed in it; 'only' skips everything else.")
                .text("This also sets the language of titles and summaries in your streaming app.")
        });
    });
    widgets::group(ui, |g| {
        g.custom(|ui| {
            chips(ui, |ui| {
                for opt in ["Original", "Any"].iter().copied().chain(LANGS.iter().take(shown).map(|l| l.name)) {
                    if widgets::chip(ui, opt, p.audio == opt, ACCENT).clicked() {
                        p.audio = opt.to_string();
                    }
                }
            });
        });
        if p.audio != "Original" && p.audio != "Any" {
            g.toggle(Lead::Icon(Icon::Check, ACCENT), &format!("Only {}", p.audio), "", &mut p.audio_strict, None);
        }
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        widgets::section(ui, "Subtitles");
        widgets::info(ui, || {
            Sheet::new("Subtitles", Icon::Subtitles, ACCENT)
                .logo("bazarr")
                .text("Bazarr downloads subtitles in these languages for every movie and episode, from free sources. 'Only when needed' skips them when the audio is already in one of your languages.")
        });
    });
    let mut changed = false;
    widgets::group(ui, |g| {
        g.custom(|ui| {
            chips(ui, |ui| {
                if widgets::chip(ui, "None", p.subs.is_empty(), ACCENT).clicked() {
                    p.subs.clear();
                    changed = true;
                }
                for l in LANGS.iter().take(shown) {
                    let on = p.subs.iter().any(|s| s == l.name);
                    if widgets::chip(ui, l.name, on, ACCENT).clicked() {
                        if on {
                            p.subs.retain(|s| s != l.name);
                        } else {
                            p.subs.push(l.name.to_string());
                        }
                        changed = true;
                    }
                }
            });
        });
        if !p.subs.is_empty() {
            g.toggle(Lead::Icon(Icon::Subtitles, ACCENT), "Only when needed", "", &mut p.subs_only_foreign, None);
        }
    });
    if changed && !st.cfg.prefs.subs.is_empty() {
        st.cfg.extras.insert("bazarr".into());
    }
}

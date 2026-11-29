use crate::app::State;
use crate::catalog::{extra_available, service, EXTRAS};
use crate::icons::{self, Icon};
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

const SHORT: &[(&str, &str)] = &[
    ("homepage", "Status page"),
    ("bazarr", "Subtitles"),
    ("jellyseerr", "Family requests"),
    ("overseerr", "Friends' requests"),
    ("ombi", "Requests"),
    ("tautulli", "Plex statistics"),
    ("unpackerr", "Unzips downloads"),
    ("jackett", "Extra sources"),
    ("portainer", "Manage containers"),
    ("dozzle", "Live logs"),
];

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let list: Vec<_> = EXTRAS.iter().filter(|e| e.id != "recyclarr" && extra_available(&st.cfg, e.id)).collect();
    let mut toggled: Option<&str> = None;
    widgets::grid(ui, list.len(), 200.0, 56.0, |ui, i, size| {
        let e = list[i];
        let s = service(e.id);
        let on = st.cfg.extras.contains(e.id);
        let sub = SHORT.iter().find(|x| x.0 == e.id).map(|x| x.1).unwrap_or("");
        let r = widgets::mini_tile(ui, on, Lead::Logo(s.id, icons::for_service(e.id), s.color), s.name, sub, size);
        if r.clicked() {
            toggled = Some(e.id);
        }
        r.on_hover_text(e.why);
    });
    if let Some(id) = toggled {
        if st.cfg.extras.contains(id) {
            st.cfg.extras.remove(id);
        } else {
            st.cfg.extras.insert(id.into());
            if ["jellyseerr", "overseerr", "ombi"].contains(&id) {
                for other in ["jellyseerr", "overseerr", "ombi"] {
                    if other != id {
                        st.cfg.extras.remove(other);
                    }
                }
            }
        }
    }
    ui.horizontal(|ui| {
        widgets::hint(ui, Icon::Info, TEXT_FAINT, "Hover a tile to learn what it does. You can change this later.");
        let all = EXTRAS.iter().filter(|e| e.id != "recyclarr").map(|e| format!("{} — {}", service(e.id).name, e.why)).collect::<Vec<_>>();
        widgets::info(ui, move || {
            let mut s = Sheet::new("Extras", Icon::Sparkles, YELLOW);
            for line in &all {
                s = s.text(line);
            }
            s
        });
    });
}

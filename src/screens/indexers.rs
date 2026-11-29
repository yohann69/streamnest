use crate::app::State;
use crate::catalog::{self, Cat, IndexerInfo};
use crate::icons::{self, Icon};
use crate::model::{Config, SelectedIndexer};
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui::{self, Align2, Pos2, Rect, Sense, Stroke, Vec2};

fn relevant(c: &Config, i: &IndexerInfo) -> bool {
    i.cats.iter().any(|cat| match cat {
        Cat::Movies => c.movies,
        Cat::Tv | Cat::Anime => c.tv,
        Cat::Music => c.music,
    })
}

fn caption(c: &Config, i: &IndexerInfo) -> String {
    let kind = if i.private { "Private" } else if i.semi { "Free account" } else { "Public" };
    let cats: Vec<&str> = i
        .cats
        .iter()
        .filter(|cat| match cat {
            Cat::Movies => c.movies,
            Cat::Tv | Cat::Anime => c.tv,
            Cat::Music => c.music,
        })
        .map(|c| c.label())
        .collect();
    let lang = i.lang.split('-').next().unwrap_or("").to_uppercase();
    format!("{kind} · {} · {lang}", cats.join(", "))
}

fn sheet_for(i: &IndexerInfo) -> Sheet {
    let mut s = Sheet::new(&i.name, if i.private { Icon::Lock } else { Icon::Globe }, ORANGE);
    if !i.desc.is_empty() {
        s = s.text(&i.desc);
    }
    if i.private {
        s = s.text("A private tracker: you need an account (usually by invitation). Enter your login details after switching it on.");
    } else if i.semi {
        s = s.text("Needs a free account on the site. Enter your login details after switching it on.");
    }
    s = s.text("Cloudflare checks are handled automatically by FlareSolverr.");
    if !i.url.is_empty() {
        s = s.link("Visit site", &i.url);
    }
    s
}

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    ui.horizontal(|ui| {
        widgets::segmented(ui, &["Popular", "Public", "Free account", "Private"], &mut st.idx_filter);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            widgets::text_input(ui, &mut st.idx_search, "Search 560+ sources", false, 190.0);
        });
    });
    ui.add_space(4.0);

    let q = st.idx_search.to_ascii_lowercase();
    let list: Vec<&IndexerInfo> = catalog::indexers()
        .iter()
        .filter(|i| relevant(&st.cfg, i))
        .filter(|i| {
            if !q.is_empty() {
                return i.name.to_ascii_lowercase().contains(&q) || i.desc.to_ascii_lowercase().contains(&q);
            }
            match st.idx_filter {
                0 => i.popular,
                1 => !i.private && !i.semi,
                2 => i.semi,
                _ => i.private,
            }
        })
        .collect();

    // Virtualized list inside a fixed frame: the page itself never scrolls.
    let row_h = 52.0;
    let frame_h = 290.0;
    let w = ui.available_width();
    let (frame, _) = ui.allocate_exact_size(Vec2::new(w, frame_h), Sense::hover());
    surface(ui.painter(), frame, 12.0, None, 0.0);
    let mut toggled: Option<String> = None;
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(frame.shrink(2.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    inner.set_clip_rect(frame.shrink(2.0));
    if list.is_empty() {
        inner.add_space(110.0);
        inner.vertical_centered(|ui| ui.label(egui::RichText::new("No source matches.").color(TEXT_DIM)));
    }
    egui::ScrollArea::vertical().id_salt(("sources", st.idx_filter, q.clone())).auto_shrink([false, false]).show_rows(&mut inner, row_h, list.len(), |ui, range| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for idx in range {
            let info = list[idx];
            let on = st.cfg.indexers.iter().any(|s| s.id.eq_ignore_ascii_case(&info.id));
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(r.shrink2(Vec2::new(4.0, 2.0)), 8.0, white(8));
            }
            if idx > 0 {
                p.line_segment([Pos2::new(r.min.x + 14.0, r.min.y), Pos2::new(r.max.x - 14.0, r.min.y)], Stroke::new(1.0_f32, white(12)));
            }
            let lr = Rect::from_min_size(Pos2::new(r.min.x + 14.0, r.center().y - 13.0), Vec2::splat(26.0));
            widgets::badge(p, lr, if info.private { Icon::Lock } else { Icon::Globe }, if info.private { VIOLET } else if info.semi { BLUE } else { ORANGE });
            p.text(Pos2::new(lr.max.x + 12.0, r.center().y - 9.0), Align2::LEFT_CENTER, &info.name, medium(14.0), TEXT);
            p.text(Pos2::new(lr.max.x + 12.0, r.center().y + 10.0), Align2::LEFT_CENTER, caption(&st.cfg, info), regular(12.0), TEXT_DIM);
            // switch
            let sw = Rect::from_center_size(Pos2::new(r.max.x - 34.0, r.center().y), Vec2::new(40.0, 24.0));
            let t = ui.ctx().animate_bool_with_time(resp.id.with("sw"), on, 0.15);
            p.rect_filled(sw, 12.0, mix(white(34), ORANGE, t));
            p.circle_filled(Pos2::new(egui::lerp(sw.min.x + 12.0..=sw.max.x - 12.0, t), sw.center().y), 9.5, egui::Color32::WHITE);
            // info
            let ir = Rect::from_center_size(Pos2::new(sw.min.x - 22.0, r.center().y), Vec2::splat(18.0));
            let iresp = ui.interact(ir, resp.id.with("i"), Sense::click());
            icons::paint(p, Icon::Info, ir.shrink(1.0), if iresp.hovered() { TEXT } else { TEXT_FAINT });
            if iresp.clicked() {
                widgets::open_sheet(ui.ctx(), sheet_for(info));
            } else if resp.clicked() {
                toggled = Some(info.id.clone());
            }
            resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
    });
    if let Some(id) = toggled {
        if let Some(pos) = st.cfg.indexers.iter().position(|s| s.id.eq_ignore_ascii_case(&id)) {
            st.cfg.indexers.remove(pos);
        } else {
            st.cfg.indexers.push(SelectedIndexer { id, ..Default::default() });
        }
    }

    // summary
    let c = &st.cfg;
    let covers = |cat: Cat| c.indexers.iter().filter_map(|s| catalog::indexer(&s.id)).any(|i| i.cats.contains(&cat));
    let missing: Vec<&str> = [(c.movies, Cat::Movies), (c.tv, Cat::Tv), (c.music, Cat::Music)].into_iter().filter(|(on, cat)| *on && !covers(*cat)).map(|(_, cat)| cat.label()).collect();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if missing.is_empty() {
            widgets::hint(ui, Icon::Check, GREEN, &format!("{} selected · everything you watch is covered", c.indexers.len()));
        } else {
            widgets::hint(ui, Icon::Warning, ORANGE, &format!("{} selected · nothing yet for {}", c.indexers.len(), missing.join(", ")));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let names = c.indexers.iter().filter_map(|s| catalog::indexer(&s.id)).enumerate().map(|(i, x)| format!("{}. {}", i + 1, x.name)).collect::<Vec<_>>().join("\n");
            widgets::info(ui, move || {
                Sheet::new("Your sources", Icon::List, ORANGE)
                    .text("When the same release is found in several places, the first source wins. The order follows the order you switched them on.")
                    .text("FlareSolverr is set up for every source, so Cloudflare checks are passed automatically.")
                    .code(if names.is_empty() { "None yet" } else { &names })
            });
        });
    });

    // login details for the sources that need them
    let needing: Vec<(usize, &IndexerInfo)> = st.cfg.indexers.iter().enumerate().filter_map(|(k, s)| catalog::indexer(&s.id).filter(|i| !i.creds.is_empty()).map(|i| (k, i))).collect();
    if !needing.is_empty() {
        widgets::section(ui, "Sign-in details");
        widgets::group(ui, |g| {
            for (k, info) in needing {
                for cf in &info.creds {
                    let v = st.cfg.indexers[k].creds.entry(cf.key.clone()).or_default();
                    g.input(&format!("{} · {}", info.name, cf.label), v, "", cf.secret);
                }
            }
        });
    }
    let _ = Lead::Icon(Icon::Info, GREY);
}

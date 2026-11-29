use crate::app::State;
use crate::catalog::{self, VPN_PROVIDERS};
use crate::icons::Icon;
use crate::model::Torrent;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let chosen = !st.cfg.vpn.provider.is_empty() && !st.vpn_changing;
    if !chosen {
        let n = VPN_PROVIDERS.len() + 1;
        let mut pick: Option<String> = None;
        let cur = st.cfg.vpn.provider.clone();
        widgets::grid(ui, n, 190.0, 52.0, |ui, i, size| {
            if i < VPN_PROVIDERS.len() {
                let p = &VPN_PROVIDERS[i];
                if widgets::mini_tile(ui, cur == p.id, Lead::Logo(p.id, Icon::Shield, p.color), p.name, "", size).clicked() {
                    pick = Some(p.id.into());
                }
            } else if widgets::mini_tile(ui, cur == "none", Lead::Icon(Icon::Xmark, GREY), "No VPN", "", size).clicked() {
                pick = Some("none".into());
            }
        });
        if let Some(p) = pick {
            if p != st.cfg.vpn.provider {
                st.cfg.vpn.values.clear();
                st.vpn_paste.clear();
            }
            st.cfg.vpn.provider = p;
            st.vpn_changing = false;
        }
        return;
    }

    let c = &mut st.cfg;
    let p = catalog::vpn(&c.vpn.provider);
    let mut change = false;
    widgets::group(ui, |g| {
        let lead = match p {
            Some(p) => Lead::Logo(p.id, Icon::Shield, p.color),
            None => Lead::Icon(Icon::Xmark, GREY),
        };
        g.row(Some(lead), p.map(|p| p.name).unwrap_or("No VPN"), if p.is_some() { "Your VPN" } else { "Downloads use your normal connection" }, |ui| {
            if widgets::secondary(ui, "Change").clicked() {
                change = true;
            }
        });
    });
    if change {
        st.vpn_changing = true;
        return;
    }
    let Some(p) = p else {
        widgets::hint(ui, Icon::Warning, ORANGE, "Your internet provider and other peers can see what you download.");
        return;
    };

    ui.add_space(8.0);
    let steps: Vec<&str> = p.steps.to_vec();
    widgets::group(ui, |g| {
        g.row(Some(Lead::Icon(Icon::Key, p.color)), "Your VPN details", "Takes about two minutes", |ui| {
            let s = Sheet::new(&format!("Connect {}", p.name), Icon::Shield, p.color).logo(p.id).steps(&steps).link(&format!("Open {}", p.name), p.url);
            if widgets::secondary(ui, "Show me how").clicked() {
                widgets::open_sheet(ui.ctx(), s);
            }
        });
        if p.wg_paste {
            g.custom(|ui| {
                let r = ui.add(
                    egui::TextEdit::multiline(&mut st.vpn_paste)
                        .hint_text(egui::RichText::new("Paste your WireGuard file here").color(TEXT_FAINT))
                        .desired_rows(2)
                        .desired_width(ui.available_width())
                        .font(mono(12.0))
                        .margin(egui::Margin::symmetric(10, 8)),
                );
                if r.changed() {
                    let parsed = crate::util::parse_wireguard(&st.vpn_paste);
                    for f in p.fields {
                        if let Some(v) = parsed.get(f.env) {
                            c.vpn.values.insert(f.env.into(), v.clone());
                        }
                    }
                }
            });
        } else {
            for f in p.fields {
                let v = c.vpn.values.entry(f.env.to_string()).or_default();
                g.input(f.label, v, f.hint, f.secret);
            }
        }
    });
    if p.wg_paste {
        let missing = p.fields.iter().any(|f| !f.optional && c.vpn.values.get(f.env).map(|v| v.trim().is_empty()).unwrap_or(true));
        if !missing {
            widgets::hint(ui, Icon::Check, GREEN, "Details found.");
        }
        if widgets::disclosure(ui, "Enter manually") {
            widgets::group(ui, |g| {
                for f in p.fields {
                    let v = c.vpn.values.entry(f.env.to_string()).or_default();
                    g.input(f.label, v, f.hint, f.secret);
                }
            });
        }
    }

    ui.add_space(6.0);
    widgets::group(ui, |g| {
        if p.port_forwarding {
            let sub = if c.torrent == Torrent::Qbittorrent { "Faster downloads, automatic" } else { "Faster downloads" };
            g.toggle((Icon::Arrows, p.color), "Port forwarding", sub, &mut c.vpn.port_forwarding, Some(Sheet::new("Port forwarding", Icon::Arrows, p.color).text("Lets other peers connect to you, so downloads and seeding are much faster. With qBittorrent the port is updated automatically.")));
        }
        g.toggle(Lead::Logo("prowlarr", Icon::Search, ORANGE), "Search through the VPN", "If your provider blocks some sites", &mut c.vpn.route_prowlarr, Some(Sheet::new("Search through the VPN", Icon::Search, ORANGE).logo("prowlarr").text("Prowlarr also goes through the VPN. Useful if your internet provider blocks some sites; leave it off if a private tracker forbids VPN logins.")));
    });
}

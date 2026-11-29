use crate::app::State;
use crate::catalog::service;
use crate::compose;
use crate::icons::Icon;
use crate::model::RemoteAccess;
use crate::theme::*;
use crate::widgets::{self, Lead, Sheet};
use eframe::egui;

pub fn ui(ui: &mut egui::Ui, st: &mut State) {
    let c = &mut st.cfg;
    let opts = [
        (RemoteAccess::Cloudflare, "Cloudflare", Lead::Logo("cloudflare", Icon::Cloud, service("cloudflared").color), "From any browser. Needs a domain.", None),
        (RemoteAccess::Tailscale, "Tailscale", Lead::Logo("tailscale", Icon::Network, service("tailscale").color), "Private network of your devices.", Some("Most private")),
        (RemoteAccess::None, "Only at home", Lead::Icon(Icon::Home, GREY), "You can add it later.", None),
    ];
    let mut pick = None;
    widgets::grid(ui, 3, 180.0, 150.0, |ui, i, size| {
        let (k, name, lead, desc, tag) = opts[i];
        if widgets::tile(ui, c.remote_access == k, lead, name, desc, tag, size).clicked() {
            pick = Some(k);
        }
    });
    if let Some(k) = pick {
        c.remote_access = k;
    }

    match c.remote_access {
        RemoteAccess::Cloudflare => {
            let col = service("cloudflared").color;
            widgets::group(ui, |g| {
                g.row(Some(Lead::Logo("cloudflare", Icon::Cloud, col)), "Create a free tunnel", "About five minutes", |ui| {
                    if widgets::secondary(ui, "Show me how").clicked() {
                        widgets::open_sheet(
                            ui.ctx(),
                            Sheet::new("Create a Cloudflare tunnel", Icon::Cloud, col)
                                .logo("cloudflare")
                                .steps(&[
                                    "Create a free Cloudflare account and add your domain.",
                                    "Zero Trust › Networks › Tunnels › Create a tunnel › Cloudflared.",
                                    "Name it 'streamnest', choose Docker, copy the token after --token.",
                                    "Paste the token and your domain here.",
                                    "After installing, Mission control shows the hostnames to add.",
                                ])
                                .link("Open Cloudflare", "https://one.dash.cloudflare.com/"),
                        );
                    }
                });
                g.input("Tunnel token", &mut c.cf_token, "eyJhIjoi…", true);
                g.input("Domain", &mut c.cf_domain, "example.com", false);
            });
            let cands = compose::cf_candidates(c);
            let mut toggled: Option<(String, bool)> = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::new(6.0, 6.0);
                ui.label(egui::RichText::new("Publish").font(medium(13.0)).color(TEXT_FAINT));
                for id in &cands {
                    let on = c.cf_expose.contains(*id);
                    if widgets::chip(ui, service(id).name, on, col).clicked() {
                        toggled = Some((id.to_string(), !on));
                    }
                }
            });
            if let Some((id, on)) = toggled {
                if on {
                    c.cf_expose.insert(id);
                } else {
                    c.cf_expose.remove(&id);
                }
            }
        }
        RemoteAccess::Tailscale => {
            let col = service("tailscale").color;
            widgets::group(ui, |g| {
                if c.tailscale_container() {
                    g.row(Some(Lead::Logo("tailscale", Icon::Network, col)), "Get an auth key", "Settings › Keys in Tailscale", |ui| {
                        if widgets::secondary(ui, "Show me how").clicked() {
                            widgets::open_sheet(
                                ui.ctx(),
                                Sheet::new("Tailscale auth key", Icon::Network, col)
                                    .logo("tailscale")
                                    .steps(&["Create a free account and install Tailscale on your phone and laptop.", "Admin console › Settings › Keys › Generate auth key.", "Paste it here. The server appears as 'streamnest'."])
                                    .link("Generate a key", "https://login.tailscale.com/admin/settings/keys"),
                            );
                        }
                    });
                    g.input("Auth key", &mut c.ts_authkey, "tskey-auth-…", true);
                } else {
                    g.row(Some(Lead::Logo("tailscale", Icon::Network, col)), "Install the Tailscale app", "On this computer and on your phone", |ui| {
                        if widgets::secondary(ui, "Download").clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab("https://tailscale.com/download"));
                        }
                    });
                }
            });
        }
        RemoteAccess::None => {
            widgets::hint(ui, Icon::Lock, TEXT_FAINT, "Only management pages are ever published, never your media.");
        }
    }
}

pub mod account;
pub mod automation;
pub mod cleanup;
pub mod dashboard;
pub mod destination;
pub mod docker;
pub mod downloader;
pub mod extras;
pub mod indexers;
pub mod install;
pub mod languages;
pub mod library;
pub mod music;
pub mod quality;
pub mod remote;
pub mod review;
pub mod streaming;
pub mod vpn;

use crate::app::{Screen, State};
use crate::catalog;
use crate::model::{RemoteAccess, TargetKind};

/// Can the user move past this screen? Err carries a short, friendly reason.
pub fn validate(s: Screen, st: &State) -> Result<(), String> {
    let c = &st.cfg;
    match s {
        Screen::Destination => {
            if c.target == TargetKind::Remote && (c.remote.host.trim().is_empty() || c.remote.user.trim().is_empty()) {
                return Err("Enter the address and user".into());
            }
            Ok(())
        }
        Screen::Docker => {
            let d = st.docker.lock().unwrap();
            if d.ok() || st.docker_skip || st.demo {
                Ok(())
            } else if d.running {
                Err("Checking…".into())
            } else {
                Err("Docker is needed".into())
            }
        }
        Screen::Library => {
            if !(c.movies || c.tv || c.music) {
                return Err("Pick at least one".into());
            }
            Ok(())
        }
        Screen::Account => {
            if c.admin_user.trim().is_empty() {
                return Err("Choose a username".into());
            }
            if c.admin_pass.chars().count() < 8 {
                return Err("Password needs 8+ characters".into());
            }
            if c.data_dir.trim().is_empty() || c.stack_dir.trim().is_empty() {
                return Err("Choose your folders".into());
            }
            Ok(())
        }
        Screen::Vpn => {
            if c.vpn.provider.is_empty() {
                return Err("Pick your VPN".into());
            }
            if let Some(p) = catalog::vpn(&c.vpn.provider) {
                for f in p.fields {
                    if !f.optional && c.vpn.values.get(f.env).map(|v| v.trim().is_empty()).unwrap_or(true) {
                        return Err(format!("Add your {}", f.label.to_lowercase()));
                    }
                }
            }
            Ok(())
        }
        Screen::Indexers => {
            for sel in &c.indexers {
                if let Some(i) = catalog::indexer(&sel.id) {
                    for cf in &i.creds {
                        if sel.creds.get(cf.key.as_str()).map(|v| v.trim().is_empty()).unwrap_or(true) {
                            return Err(format!("{} needs your {}", i.name, cf.label.to_lowercase()));
                        }
                    }
                }
            }
            Ok(())
        }
        Screen::Remote => match c.remote_access {
            RemoteAccess::Cloudflare if c.cf_token.trim().len() < 20 => Err("Paste your tunnel token".into()),
            RemoteAccess::Cloudflare if !c.cf_domain.contains('.') => Err("Enter your domain".into()),
            RemoteAccess::Tailscale if c.tailscale_container() && !c.ts_authkey.trim().starts_with("tskey-") => Err("Paste your auth key".into()),
            _ => Ok(()),
        },
        _ => Ok(()),
    }
}

//! Tiny JSON HTTP client + endpoint resolution (direct or through an SSH tunnel).

use crate::catalog::service;
use crate::model::Config;
use crate::target::Tunnel;
use serde_json::Value;
use std::time::Duration;

pub struct Api {
    pub base: String,
    headers: Vec<(String, String)>,
    agent: ureq::Agent,
}

pub fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(timeout_s)).redirects(0).build()
}

impl Api {
    pub fn new(base: &str) -> Api {
        Api { base: base.trim_end_matches('/').to_string(), headers: vec![], agent: agent(90) }
    }
    pub fn header(mut self, k: &str, v: &str) -> Api {
        self.headers.push((k.into(), v.into()));
        self
    }
    fn req(&self, method: &str, path: &str) -> ureq::Request {
        let mut r = self.agent.request(method, &format!("{}{}", self.base, path));
        for (k, v) in &self.headers {
            r = r.set(k, v);
        }
        r
    }
    fn handle(res: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
        match res {
            Ok(r) => {
                let t = r.into_string().unwrap_or_default();
                if t.trim().is_empty() {
                    Ok(Value::Null)
                } else {
                    Ok(serde_json::from_str(&t).unwrap_or(Value::String(t)))
                }
            }
            Err(ureq::Error::Status(code, r)) => {
                let t = r.into_string().unwrap_or_default();
                Err(format!("HTTP {code}: {}", summarize_error(&t)))
            }
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn get(&self, path: &str) -> Result<Value, String> {
        Self::handle(self.req("GET", path).call())
    }
    pub fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        Self::handle(self.req("POST", path).send_json(body.clone()))
    }
    pub fn put(&self, path: &str, body: &Value) -> Result<Value, String> {
        Self::handle(self.req("PUT", path).send_json(body.clone()))
    }
    pub fn post_form(&self, path: &str, form: &[(&str, &str)]) -> Result<(String, Option<String>), String> {
        match self.req("POST", path).send_form(form) {
            Ok(r) => {
                let cookie = r.header("set-cookie").map(|s| s.split(';').next().unwrap_or("").to_string());
                Ok((r.into_string().unwrap_or_default(), cookie))
            }
            Err(ureq::Error::Status(code, r)) => Err(format!("HTTP {code}: {}", r.into_string().unwrap_or_default())),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn post_empty(&self, path: &str) -> Result<Value, String> {
        Self::handle(self.req("POST", path).send_string(""))
    }
    /// Any HTTP answer (even 401/404) means the web server is up.
    pub fn alive(&self, path: &str) -> bool {
        match self.agent.get(&format!("{}{}", self.base, path)).timeout(Duration::from_secs(4)).call() {
            Ok(_) => true,
            Err(ureq::Error::Status(_, _)) => true,
            Err(_) => false,
        }
    }
}

fn summarize_error(t: &str) -> String {
    if let Ok(v) = serde_json::from_str::<Value>(t) {
        if let Some(arr) = v.as_array() {
            let msgs: Vec<String> = arr.iter().filter_map(|e| e.get("errorMessage").and_then(|m| m.as_str()).map(String::from)).collect();
            if !msgs.is_empty() {
                return msgs.join("; ");
            }
        }
        if let Some(m) = v.get("message").and_then(|m| m.as_str()) {
            return m.to_string();
        }
    }
    crate::util::truncate(t.trim(), 200)
}

/// Resolves where this app can reach each service's API.
pub struct Endpoints {
    tunnel: Option<Tunnel>,
}

impl Endpoints {
    pub fn new(c: &Config) -> Result<Endpoints, String> {
        if c.target == crate::model::TargetKind::Remote {
            let mut ports: Vec<u16> = c.services().iter().filter_map(|id| c.host_port(id)).collect();
            ports.sort_unstable();
            ports.dedup();
            let t = Tunnel::open(&c.remote, &ports)?;
            Ok(Endpoints { tunnel: Some(t) })
        } else {
            Ok(Endpoints { tunnel: None })
        }
    }
    pub fn base(&self, c: &Config, id: &str) -> Option<String> {
        let hp = c.host_port(id)?;
        let s = service(id);
        let scheme = if s.https { "https" } else { "http" };
        match &self.tunnel {
            Some(t) => t.local(hp).map(|lp| format!("{scheme}://127.0.0.1:{lp}")),
            None => Some(format!("{scheme}://127.0.0.1:{hp}")),
        }
    }
    pub fn tunnel_alive(&mut self) -> bool {
        match self.tunnel.as_mut() {
            Some(t) => t.alive(),
            None => true,
        }
    }
    pub fn is_tunnel(&self) -> bool {
        self.tunnel.is_some()
    }
}

// ---------------------------------------------------------------------------------------------
// JSON helpers for *arr "fields" arrays
// ---------------------------------------------------------------------------------------------

pub fn set_field(obj: &mut Value, name: &str, value: Value) -> bool {
    if let Some(fields) = obj.get_mut("fields").and_then(|f| f.as_array_mut()) {
        for f in fields.iter_mut() {
            if f.get("name").and_then(|n| n.as_str()).map(|n| n.eq_ignore_ascii_case(name)).unwrap_or(false) {
                f["value"] = value;
                return true;
            }
        }
    }
    false
}


pub fn find_impl<'a>(list: &'a Value, implementation: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find(|v| v.get("implementation").and_then(|i| i.as_str()).map(|i| i.eq_ignore_ascii_case(implementation)).unwrap_or(false))
}

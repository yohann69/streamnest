//! Small helpers: secrets, paths, process spawning, parsing.

use rand::Rng;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

pub type Shared<T> = Arc<Mutex<T>>;

pub fn shared<T>(v: T) -> Shared<T> {
    Arc::new(Mutex::new(v))
}

pub fn home_dir() -> PathBuf {
    directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_file() -> PathBuf {
    let dir = directories::ProjectDirs::from("app", "StreamNest", "StreamNest")
        .map(|p| p.config_dir().to_path_buf())
        .unwrap_or_else(|| home_dir().join(".streamnest"));
    let _ = std::fs::create_dir_all(&dir);
    dir.join("config.json")
}

pub fn local_uid() -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(m) = std::fs::metadata(home_dir()) {
            return m.uid();
        }
    }
    1000
}
pub fn local_gid() -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let Ok(m) = std::fs::metadata(home_dir()) {
            return m.gid();
        }
    }
    1000
}

pub fn gen_key() -> String {
    let mut rng = rand::thread_rng();
    (0..32).map(|_| format!("{:x}", rng.gen_range(0..16))).collect()
}

/// Easy-to-type but strong password, e.g. "Coral-Falcon-Nine-4821".
pub fn friendly_password() -> String {
    const WORDS: &[&str] = &[
        "Coral", "Falcon", "Nebula", "Maple", "Comet", "Lagoon", "Velvet", "Orbit", "Pixel", "Tundra", "Saffron", "Harbor",
        "Ember", "Cobalt", "Willow", "Aurora", "Breeze", "Canyon", "Jasper", "Lotus", "Meteor", "Quartz", "Summit", "Zephyr",
    ];
    let mut rng = rand::thread_rng();
    let a = WORDS[rng.gen_range(0..WORDS.len())];
    let mut b = WORDS[rng.gen_range(0..WORDS.len())];
    while b == a {
        b = WORDS[rng.gen_range(0..WORDS.len())];
    }
    format!("{}-{}-{}", a, b, rng.gen_range(1000..9999))
}

/// qBittorrent WebUI\Password_PBKDF2 value.
pub fn qbit_password_hash(password: &str) -> String {
    use base64::Engine;
    let mut salt = [0u8; 16];
    rand::thread_rng().fill(&mut salt);
    let mut out = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<sha2::Sha512>(password.as_bytes(), &salt, 100_000, &mut out);
    let e = base64::engine::general_purpose::STANDARD;
    format!("@ByteArray({}:{})", e.encode(salt), e.encode(out))
}

pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{:02X}", b)),
        }
    }
    o
}

/// POSIX single-quote, with `~/` expanded to "$HOME/...".
pub fn sh_quote(s: &str) -> String {
    if let Some(rest) = s.strip_prefix("~/") {
        return format!("\"$HOME\"/{}", sh_quote_plain(rest));
    }
    if s == "~" {
        return "\"$HOME\"".into();
    }
    sh_quote_plain(s)
}
fn sh_quote_plain(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./=:@%+,".contains(c)) {
        return s.to_string();
    }
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Parse a WireGuard .conf into gluetun env values.
pub fn parse_wireguard(conf: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in conf.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim().to_string();
        match k.as_str() {
            "privatekey" => {
                m.insert("WIREGUARD_PRIVATE_KEY".into(), v);
            }
            "address" => {
                // gluetun wants IPv4 only unless IPv6 is enabled
                let v4: Vec<&str> = v.split(',').map(|s| s.trim()).filter(|s| !s.contains(':')).collect();
                let val = if v4.is_empty() { v.clone() } else { v4.join(",") };
                m.insert("WIREGUARD_ADDRESSES".into(), val);
            }
            "presharedkey" => {
                m.insert("WIREGUARD_PRESHARED_KEY".into(), v);
            }
            "publickey" => {
                m.insert("WIREGUARD_PUBLIC_KEY".into(), v);
            }
            "endpoint" => {
                if let Some((ip, port)) = v.rsplit_once(':') {
                    m.insert("WIREGUARD_ENDPOINT_IP".into(), ip.trim_matches(|c| c == '[' || c == ']').to_string());
                    m.insert("WIREGUARD_ENDPOINT_PORT".into(), port.to_string());
                }
            }
            _ => {}
        }
    }
    m
}

/// The LAN address of this machine (no packets are sent). Prefers a home-network
/// address over a VPN interface, since the dashboard links are meant for other devices at home.
pub fn local_ip() -> String {
    let probe = |dest: &str| -> Option<std::net::IpAddr> {
        let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        s.connect(dest).ok()?;
        s.local_addr().ok().map(|a| a.ip())
    };
    for dest in ["192.168.1.1:9", "192.168.0.1:9", "192.168.178.1:9", "10.0.0.1:9"] {
        if let Some(std::net::IpAddr::V4(ip)) = probe(dest) {
            let o = ip.octets();
            if o[0] == 192 && o[1] == 168 {
                return ip.to_string();
            }
        }
    }
    probe("1.1.1.1:80").map(|ip| ip.to_string()).unwrap_or_else(|| "localhost".into())
}

pub fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            Command::new("hostname").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        })
        .unwrap_or_else(|| "this computer".into())
}

pub fn os_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else {
        "Linux"
    }
}

/// Extra directories GUI apps often miss from PATH (Homebrew, Docker Desktop, OrbStack).
fn extra_paths() -> Vec<PathBuf> {
    let h = home_dir();
    let mut v = vec![
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/opt/homebrew/bin"),
        h.join(".orbstack/bin"),
        PathBuf::from("/Applications/Docker.app/Contents/Resources/bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
        PathBuf::from("/snap/bin"),
    ];
    if cfg!(windows) {
        v.push(PathBuf::from("C:\\Program Files\\Docker\\Docker\\resources\\bin"));
    }
    v
}

pub fn augmented_path() -> std::ffi::OsString {
    let cur = std::env::var_os("PATH").unwrap_or_default();
    let mut parts: Vec<PathBuf> = std::env::split_paths(&cur).collect();
    for p in extra_paths() {
        if !parts.contains(&p) {
            parts.push(p);
        }
    }
    std::env::join_paths(parts).unwrap_or(cur)
}

/// Locate an executable on the augmented PATH.
pub fn find_program(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    for dir in std::env::split_paths(&augmented_path()) {
        let p = dir.join(&exe);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// A Command with augmented PATH and (on Windows) no console window flashing.
pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.env("PATH", augmented_path());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

pub fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(n).collect::<String>())
    }
}


//! Where commands run: this computer, or a remote machine over the system `ssh` client.

use crate::model::{Config, RemoteCfg, TargetKind};
use crate::util::{command, find_program, sh_quote};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Stdio};

#[derive(Clone)]
pub enum Target {
    Local { dir: PathBuf },
    Remote { cfg: RemoteCfg, dir: String },
}

pub struct Out {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Out {
    pub fn ok(&self) -> bool {
        self.code == 0
    }
    pub fn text(&self) -> String {
        let s = format!("{}\n{}", self.stdout.trim(), self.stderr.trim());
        s.trim().to_string()
    }
}

const REMOTE_PATH: &str = "export PATH=\"$PATH:/usr/local/bin:/opt/homebrew/bin:/snap/bin:$HOME/.orbstack/bin\";";

pub fn ssh_base_args(r: &RemoteCfg) -> Vec<String> {
    let mut a = vec![
        "-o".into(),
        "BatchMode=yes".into(),
        "-o".into(),
        "ConnectTimeout=10".into(),
        "-o".into(),
        "StrictHostKeyChecking=accept-new".into(),
        "-o".into(),
        "ServerAliveInterval=15".into(),
        "-p".into(),
        r.port.to_string(),
    ];
    if !r.key_path.trim().is_empty() {
        let kp = if let Some(rest) = r.key_path.trim().strip_prefix("~/") {
            crate::util::home_dir().join(rest).to_string_lossy().to_string()
        } else {
            r.key_path.trim().to_string()
        };
        a.push("-i".into());
        a.push(kp);
    }
    a.push(format!("{}@{}", r.user.trim(), r.host.trim()));
    a
}

fn ssh_program() -> PathBuf {
    find_program("ssh").unwrap_or_else(|| PathBuf::from("ssh"))
}

pub fn expand_local(p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("~/") {
        crate::util::home_dir().join(rest)
    } else if p == "~" {
        crate::util::home_dir()
    } else {
        PathBuf::from(p)
    }
}

impl Target {
    pub fn from_config(c: &Config) -> Target {
        match c.target {
            TargetKind::Local => Target::Local { dir: expand_local(c.stack_dir.trim()) },
            TargetKind::Remote => Target::Remote { cfg: c.remote.clone(), dir: c.stack_dir.trim().to_string() },
        }
    }

    /// Run a raw shell script (remote: POSIX sh; local: sh on unix, PowerShell on Windows).
    pub fn shell(&self, script: &str, in_dir: bool) -> Result<Out, String> {
        match self {
            Target::Remote { cfg, dir } => {
                let full = if in_dir { format!("{REMOTE_PATH} cd {} && {script}", sh_quote(dir)) } else { format!("{REMOTE_PATH} {script}") };
                let mut c = command(ssh_program());
                c.args(ssh_base_args(cfg)).arg(full);
                run(c)
            }
            Target::Local { dir } => {
                #[cfg(windows)]
                let mut c = {
                    let mut c = command("powershell");
                    c.args(["-NoProfile", "-NonInteractive", "-Command", script]);
                    c
                };
                #[cfg(not(windows))]
                let mut c = {
                    let mut c = command("/bin/sh");
                    c.args(["-c", script]);
                    c
                };
                if in_dir && dir.is_dir() {
                    c.current_dir(dir);
                }
                run(c)
            }
        }
    }

    /// Run docker with arguments, inside the stack directory.
    pub fn docker(&self, args: &[&str]) -> Result<Out, String> {
        match self {
            Target::Remote { .. } => {
                let script = format!("docker {}", args.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" "));
                self.shell(&script, true)
            }
            Target::Local { dir } => {
                let bin = find_program("docker").ok_or_else(|| "Docker was not found on this computer.".to_string())?;
                let mut c = command(bin);
                c.args(args);
                if dir.is_dir() {
                    c.current_dir(dir);
                }
                run(c)
            }
        }
    }

    /// Run docker and stream each output line to `on_line`. Returns the exit code.
    pub fn docker_stream(&self, args: &[&str], mut on_line: impl FnMut(&str)) -> Result<i32, String> {
        let mut c = match self {
            Target::Remote { cfg, dir } => {
                let script = format!(
                    "{REMOTE_PATH} cd {} && docker {} 2>&1",
                    sh_quote(dir),
                    args.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" ")
                );
                let mut c = command(ssh_program());
                c.args(ssh_base_args(cfg)).arg(script);
                c
            }
            Target::Local { dir } => {
                let bin = find_program("docker").ok_or_else(|| "Docker was not found on this computer.".to_string())?;
                let mut c = command(bin);
                c.args(args);
                c.current_dir(dir);
                c
            }
        };
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = c.spawn().map_err(|e| format!("Could not start command: {e}"))?;
        let stderr = child.stderr.take();
        let err_thread = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut e) = stderr {
                let _ = e.read_to_string(&mut s);
            }
            s
        });
        if let Some(out) = child.stdout.take() {
            let reader = BufReader::new(out);
            for line in reader.split(b'\n').map_while(Result::ok) {
                let l = String::from_utf8_lossy(&line);
                for part in l.split('\r') {
                    let p = part.trim();
                    if !p.is_empty() {
                        on_line(p);
                    }
                }
            }
        }
        let err = err_thread.join().unwrap_or_default();
        for l in err.lines().filter(|l| !l.trim().is_empty()) {
            on_line(l.trim());
        }
        let st = child.wait().map_err(|e| e.to_string())?;
        Ok(st.code().unwrap_or(-1))
    }

    /// Create directories (relative paths are inside the stack dir).
    pub fn mkdirs(&self, rels: &[String]) -> Result<(), String> {
        match self {
            Target::Local { dir } => {
                std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
                for r in rels {
                    let p = self.local_path(r);
                    std::fs::create_dir_all(&p).map_err(|e| format!("Cannot create {}: {e}", p.display()))?;
                }
                Ok(())
            }
            Target::Remote { dir, .. } => {
                let mut script = format!("mkdir -p {}", sh_quote(dir));
                script.push_str(&format!(" && cd {}", sh_quote(dir)));
                for chunk in rels.chunks(40) {
                    script.push_str(" && mkdir -p");
                    for r in chunk {
                        script.push(' ');
                        script.push_str(&sh_quote(r));
                    }
                }
                let o = self.shell(&script, false)?;
                if o.ok() {
                    Ok(())
                } else {
                    Err(o.text())
                }
            }
        }
    }

    fn local_path(&self, rel: &str) -> PathBuf {
        match self {
            Target::Local { dir } => {
                let p = expand_local(rel);
                if p.is_absolute() {
                    p
                } else {
                    dir.join(rel.trim_start_matches("./"))
                }
            }
            _ => PathBuf::from(rel),
        }
    }

    pub fn write_file(&self, rel: &str, content: &[u8]) -> Result<(), String> {
        match self {
            Target::Local { .. } => {
                let p = self.local_path(rel);
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(&p, content).map_err(|e| format!("Cannot write {}: {e}", p.display()))
            }
            Target::Remote { cfg, dir } => {
                let parent = std::path::Path::new(rel).parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
                let mk = if parent.is_empty() { String::new() } else { format!("mkdir -p {} && ", sh_quote(&parent)) };
                let script = format!("{REMOTE_PATH} mkdir -p {d} && cd {d} && {mk}cat > {f}", d = sh_quote(dir), f = sh_quote(rel));
                let mut c = command(ssh_program());
                c.args(ssh_base_args(cfg)).arg(script);
                c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
                let mut child = c.spawn().map_err(|e| format!("ssh failed: {e}"))?;
                if let Some(mut si) = child.stdin.take() {
                    si.write_all(content).map_err(|e| e.to_string())?;
                }
                let o = child.wait_with_output().map_err(|e| e.to_string())?;
                if o.status.success() {
                    Ok(())
                } else {
                    Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
                }
            }
        }
    }

    pub fn read_file(&self, rel: &str) -> Option<String> {
        match self {
            Target::Local { .. } => std::fs::read_to_string(self.local_path(rel)).ok(),
            Target::Remote { .. } => {
                let o = self.shell(&format!("cat {}", sh_quote(rel)), true).ok()?;
                if o.ok() {
                    Some(o.stdout)
                } else {
                    None
                }
            }
        }
    }

    pub fn exists(&self, rel: &str) -> bool {
        match self {
            Target::Local { .. } => self.local_path(rel).exists(),
            Target::Remote { .. } => self.shell(&format!("test -e {}", sh_quote(rel)), true).map(|o| o.ok()).unwrap_or(false),
        }
    }

    /// Quick connectivity test; returns a human summary.
    pub fn test(&self) -> Result<String, String> {
        match self {
            Target::Local { .. } => Ok(format!("{} ({})", crate::util::hostname(), crate::util::os_name())),
            Target::Remote { cfg, .. } => {
                if cfg.host.trim().is_empty() || cfg.user.trim().is_empty() {
                    return Err("Enter the address and the user name first.".into());
                }
                let o = self.shell("echo \"$(uname -s) $(uname -m) · $(hostname)\"", false)?;
                if o.ok() {
                    Ok(o.stdout.trim().to_string())
                } else {
                    let t = o.text();
                    if t.contains("Permission denied") {
                        Err("The server refused the login. Set up key-based login (see the guide below) and try again.".into())
                    } else if t.contains("Could not resolve") || t.contains("timed out") || t.contains("No route") || t.contains("refused") {
                        Err(format!("Can't reach {}: {}", cfg.host, crate::util::truncate(&t, 160)))
                    } else {
                        Err(crate::util::truncate(&t, 220))
                    }
                }
            }
        }
    }
}

fn run(mut c: std::process::Command) -> Result<Out, String> {
    c.stdin(Stdio::null());
    let o = c.output().map_err(|e| format!("Could not run command: {e}"))?;
    Ok(Out {
        code: o.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&o.stdout).to_string(),
        stderr: String::from_utf8_lossy(&o.stderr).to_string(),
    })
}

// ---------------------------------------------------------------------------------------------
// SSH tunnel, so API calls work even when the remote only listens on localhost.
// ---------------------------------------------------------------------------------------------

pub struct Tunnel {
    child: Option<Child>,
    /// remote port -> local port
    pub map: Vec<(u16, u16)>,
}

impl Tunnel {
    pub fn open(r: &RemoteCfg, remote_ports: &[u16]) -> Result<Tunnel, String> {
        let mut map = vec![];
        let mut args: Vec<String> = vec!["-N".into(), "-o".into(), "ExitOnForwardFailure=yes".into()];
        for &rp in remote_ports {
            let lp = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map(|a| a.port()).map_err(|e| e.to_string())?;
            args.push("-L".into());
            args.push(format!("127.0.0.1:{lp}:127.0.0.1:{rp}"));
            map.push((rp, lp));
        }
        let mut c = command(ssh_program());
        c.args(&args).args(ssh_base_args(r));
        c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let child = c.spawn().map_err(|e| format!("Could not open SSH tunnel: {e}"))?;
        // give it a moment to bind
        std::thread::sleep(std::time::Duration::from_millis(1500));
        Ok(Tunnel { child: Some(child), map })
    }

    pub fn local(&self, remote: u16) -> Option<u16> {
        self.map.iter().find(|(r, _)| *r == remote).map(|(_, l)| *l)
    }

    pub fn alive(&mut self) -> bool {
        match self.child.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(None)),
            None => false,
        }
    }
}

impl Drop for Tunnel {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

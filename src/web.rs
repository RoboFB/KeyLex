//! `keylex web`: a local page to view, edit and apply the config, like
//! fish's `fish_config`.
//!
//! A tiny HTTP server on 127.0.0.1 (std only, one thread per request). Every
//! URL carries a random token and the Host header must be the server's own
//! address, so other web pages can neither read nor write the config.

use std::collections::hash_map::RandomState;
use std::collections::BTreeMap;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

use crate::compile::compile;
use crate::config::Config;
use crate::install;
use crate::keys::KEYS;
use crate::targets::{self, Scope};

const PAGE: &str = include_str!("web.html");
const MAX_BODY: usize = 1 << 20;

/// Serves the page for the config at `path` until the process is stopped.
pub fn serve(path: &Path, open: bool) -> Result<(), String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let token = random_token();
    let url = format!("http://127.0.0.1:{port}/{token}/");
    println!("keylex web: {url}\nediting {}", path.display());
    if !path.exists() {
        println!("(doesn't exist yet: Save creates it; `keylex init` writes a starter config)");
    }
    println!("stop with Ctrl+C");
    if open {
        open_browser(&url);
    }
    let server = Arc::new(Server {
        path: path.to_path_buf(),
        prefix: format!("/{token}/"),
        host: format!("127.0.0.1:{port}"),
        lock: Mutex::new(()),
    });
    for stream in listener.incoming().flatten() {
        let server = Arc::clone(&server);
        std::thread::spawn(move || {
            // A broken connection only affects that one request.
            let _ = server.handle(stream);
        });
    }
    Ok(())
}

struct Server {
    path: PathBuf,
    prefix: String,
    host: String,
    /// Serializes saving and applying.
    lock: Mutex<()>,
}

struct Request {
    method: String,
    path: String,
    host: String,
    body: String,
}

impl Server {
    fn handle(&self, mut stream: TcpStream) -> std::io::Result<()> {
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        let (status, kind, body) = match read_request(&stream) {
            Ok(req) if req.host != self.host => (403, "text/plain", "wrong host".to_string()),
            Ok(req) => match req.path.strip_prefix(&self.prefix) {
                Some(route) => self.route(&req.method, route, &req.body),
                None => (404, "text/plain", "not found".to_string()),
            },
            Err(e) => (400, "text/plain", e),
        };
        let head = format!(
            "HTTP/1.1 {status} {}\r\nContent-Type: {kind}; charset=utf-8\r\n\
             Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            if status == 200 { "OK" } else { "Error" },
            body.len()
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(body.as_bytes())
    }

    fn route(&self, method: &str, route: &str, body: &str) -> (u16, &'static str, String) {
        let json_ok = |v: Value| (200, "application/json", v.to_string());
        match (method, route) {
            ("GET", "") => (200, "text/html", PAGE.to_string()),
            ("GET", "api/state") => json_ok(state(&self.path, &Edits::new())),
            ("POST", "api/check") => match serde_json::from_str::<Edits>(body) {
                Ok(edits) => json_ok(state(&self.path, &edits)),
                Err(e) => (400, "text/plain", e.to_string()),
            },
            ("POST", "api/save") => {
                let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
                let edits: Edits = match serde_json::from_str(body) {
                    Ok(edits) => edits,
                    Err(e) => return (400, "text/plain", e.to_string()),
                };
                // Only files that belong to the config, so the page can't write anywhere else.
                let allowed = files(&self.path, &edits);
                for (path, text) in &edits {
                    let path = PathBuf::from(path);
                    if !allowed.contains(&path) {
                        return (
                            403,
                            "text/plain",
                            format!("{} is not part of the config", path.display()),
                        );
                    }
                    let saved = path
                        .parent()
                        .map_or(Ok(()), fs::create_dir_all)
                        .and_then(|()| fs::write(&path, text));
                    if let Err(e) = saved {
                        return (500, "text/plain", format!("{}: {e}", path.display()));
                    }
                }
                json_ok(state(&self.path, &Edits::new()))
            }
            ("POST", "api/apply") => {
                let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
                let dry_run = body == "dry-run";
                let result = Config::load(&self.path).and_then(|config| {
                    let out = compile(&config);
                    match out.errors.first() {
                        Some(e) => Err(format!("fix the config first: {e}")),
                        None => install::apply(&out, dry_run, &[]),
                    }
                });
                match result {
                    // Diffs end in newlines already; status lines don't.
                    Ok(log) if dry_run => json_ok(json!({ "ok": true, "log": log.concat() })),
                    Ok(log) => json_ok(json!({ "ok": true, "log": log.join("\n") })),
                    Err(e) => json_ok(json!({ "ok": false, "log": e })),
                }
            }
            _ => (404, "text/plain", "not found".to_string()),
        }
    }
}

/// Unsaved edits from the page: file path -> text.
type Edits = BTreeMap<String, String>;

/// Loads the config at `path`, with `edits` in place of those files on disk.
/// A file that doesn't exist yet reads as empty, so a new include can be
/// written in the page and created by saving it.
fn load(path: &Path, edits: &Edits) -> Result<Config, String> {
    Config::load_with(
        path,
        &|p: &Path| match edits.get(&p.display().to_string()) {
            Some(text) => Ok(text.clone()),
            None => match fs::read_to_string(p) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                read => read,
            },
        },
    )
}

/// The config's files: with the edits, else as on disk, else just the main one.
fn files(path: &Path, edits: &Edits) -> Vec<PathBuf> {
    load(path, edits)
        .or_else(|_| load(path, &Edits::new()))
        .map_or_else(|_| vec![path.to_path_buf()], |c| c.files)
}

/// Everything the page shows for one version of the config's files.
fn state(path: &Path, edits: &Edits) -> Value {
    let main_dir = path.parent().unwrap_or(Path::new(""));
    let sources: Vec<Value> = files(path, edits)
        .iter()
        .map(|p| {
            let key = p.display().to_string();
            json!({
                "path": key,
                "name": p.strip_prefix(main_dir).unwrap_or(p).display().to_string(),
                "text": edits.get(&key).cloned().unwrap_or_else(|| fs::read_to_string(p).unwrap_or_default()),
                "exists": p.exists(),
            })
        })
        .collect();
    let base = json!({
        "actions": actions(),
        "keys": keys(),
        "targets": targets::all().iter().map(|t| json!({
            "name": t.name(),
            "desktop": t.scope() == Scope::Global,
            "run": t.run_command("x").is_some(),
        })).collect::<Vec<_>>(),
    });
    let config = match load(path, edits) {
        Ok(config) => config,
        Err(e) => {
            let mut v = base;
            v["sources"] = json!(sources);
            v["errors"] = json!([e]);
            v["warnings"] = json!([]);
            v["binds"] = json!([]);
            v["files"] = json!([]);
            return v;
        }
    };
    let out = compile(&config);
    let os = std::env::consts::OS;

    let binds: Vec<Value> = config
        .binds
        .iter()
        .enumerate()
        .map(|(index, bind)| {
            let landed: Vec<&str> = out
                .targets
                .iter()
                .filter(|(_, b)| b.iter().any(|b| b.index == index))
                .map(|(t, _)| t.name())
                .collect();
            let what = match (&bind.action, &bind.run) {
                (Some(action), _) => json!({ "action": action }),
                (_, Some(program)) => json!({ "run": program }),
                _ => json!({ "native": bind.native }),
            };
            let chord = crate::keys::Chord::parse(&bind.keys).ok();
            json!({
                "index": index,
                "file": config.files[bind.file].display().to_string(),
                "pos": bind.pos,
                "loc": bind.loc,
                "keys": bind.keys,
                "chord": chord.map(|c| c.to_string()),
                "what": what,
                "native": bind.native,
                "only": bind.only,
                "targets": landed,
            })
        })
        .collect();

    let files: Vec<Value> = out
        .targets
        .iter()
        .map(|(target, bindings)| {
            let content = target.render(bindings, out.layout, os);
            let (here, path, diff) = match install::destination(*target) {
                Ok(path) => {
                    let diff = install::diff(&path, &content);
                    (true, path.display().to_string(), diff)
                }
                Err(why) => (false, why.to_string(), String::new()),
            };
            json!({
                "name": target.name(),
                "here": here,
                "path": path,
                "count": bindings.len(),
                "content": content,
                "diff": diff,
                "hint": target.setup_hint(),
            })
        })
        .collect();

    let mut v = base;
    v["sources"] = json!(sources);
    v["layout"] = json!(match out.layout {
        crate::keys::Layout::Us => "us",
        crate::keys::Layout::De => "de",
    });
    v["errors"] = json!(out.errors);
    v["warnings"] = json!(out.warnings);
    v["binds"] = json!(binds);
    v["files"] = json!(files);
    v
}

fn actions() -> Value {
    let mut table: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for target in targets::all() {
        for (action, _) in target.actions() {
            table.entry(action).or_default().push(target.name());
        }
    }
    json!(table)
}

fn keys() -> Value {
    KEYS.iter()
        .map(|k| {
            json!({
                "name": k.name,
                "us": k.us.map(String::from),
                "de": k.de.map(String::from),
            })
        })
        .collect()
}

fn read_request(stream: &TcpStream) -> Result<Request, String> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let (mut host, mut length) = (String::new(), 0);
    loop {
        line.clear();
        reader.read_line(&mut line).map_err(|e| e.to_string())?;
        let header = line.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            match name.trim().to_ascii_lowercase().as_str() {
                "host" => host = value.trim().to_string(),
                "content-length" => length = value.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    if length > MAX_BODY {
        return Err("request too large".into());
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    let body = String::from_utf8(body).map_err(|_| "body is not UTF-8".to_string())?;
    Ok(Request {
        method,
        path,
        host,
        body,
    })
}

/// 128 random bits from the OS-seeded hasher keys std already uses.
fn random_token() -> String {
    let part = || {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        h.finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

fn open_browser(url: &str) {
    let mut command = if cfg!(windows) {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else {
        std::process::Command::new("xdg-open")
    };
    // Browsers log to the terminal they were started from; keep ours clean.
    let quiet = command
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    if quiet.spawn().is_err() {
        eprintln!("could not open a browser; open the address above yourself");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edits(text: &str) -> (PathBuf, Edits) {
        let path = PathBuf::from("/nonexistent/keylex/keylex.toml");
        (
            path.clone(),
            Edits::from([(path.display().to_string(), text.to_string())]),
        )
    }

    #[test]
    fn state_maps_binds_to_targets() {
        let (path, edits) = edits("[[bind]]\nkeys = \"ctrl+w\"\naction = \"tab.close\"");
        let v = state(&path, &edits);
        assert_eq!(v["errors"], json!([]));
        assert_eq!(v["binds"][0]["targets"], json!(["vscode"]));
        assert_eq!(v["binds"][0]["what"]["action"], "tab.close");
        let vscode = &v["files"][0];
        assert_eq!(vscode["name"], "vscode");
        assert!(vscode["content"]
            .as_str()
            .unwrap()
            .contains("closeActiveEditor"));
    }

    #[test]
    fn bad_toml_is_an_error_not_a_crash() {
        let (path, edits) = edits("[[bind]\nkeys =");
        let v = state(&path, &edits);
        assert!(v["errors"][0]
            .as_str()
            .unwrap()
            .starts_with("/nonexistent/keylex/keylex.toml"));
        assert_eq!(v["sources"][0]["text"], "[[bind]\nkeys =");
    }

    #[test]
    fn new_include_reads_as_empty_and_is_listed() {
        let (path, edits) = edits("include = [\"apps/vscode.toml\"]");
        let v = state(&path, &edits);
        assert_eq!(v["errors"], json!([]));
        assert_eq!(v["sources"][1]["name"], "apps/vscode.toml");
        assert_eq!(v["sources"][1]["exists"], false);
    }

    #[test]
    fn tokens_differ() {
        assert_ne!(random_token(), random_token());
        assert_eq!(random_token().len(), 32);
    }
}

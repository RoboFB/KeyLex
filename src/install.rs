//! Writing generated files: diff first, back up anything Keylex didn't write.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use similar::TextDiff;

use crate::compile::Output;
use crate::targets::{self, Target, MARKER};

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    Unchanged,
    Created,
    Updated,
    /// Replaced a file Keylex didn't write; the original was saved here.
    Replaced {
        backup: PathBuf,
    },
}

/// Unified diff from the current file (or nothing) to `new`.
pub fn diff(path: &Path, new: &str) -> String {
    let old = fs::read_to_string(path).unwrap_or_default();
    TextDiff::from_lines(old.as_str(), new)
        .unified_diff()
        .header(&path.display().to_string(), "keylex")
        .to_string()
}

/// Writes `content` to `path`. A file Keylex didn't generate is first copied
/// to `<path>.keylex-backup`, and an existing backup is never overwritten, so
/// the user's original survives any number of applies.
pub fn write(path: &Path, content: &str) -> io::Result<Change> {
    let old = match fs::read_to_string(path) {
        Ok(old) => Some(old),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if old.as_deref() == Some(content) {
        return Ok(Change::Unchanged);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let change = match old {
        None => Change::Created,
        Some(old) if old.lines().next().is_some_and(|l| l.contains(MARKER)) => Change::Updated,
        Some(_) => {
            let mut backup = path.as_os_str().to_owned();
            backup.push(".keylex-backup");
            let backup = PathBuf::from(backup);
            if !backup.exists() {
                fs::copy(path, &backup)?;
            }
            Change::Replaced { backup }
        }
    };
    fs::write(path, content)?;
    Ok(change)
}

/// Where `target`'s file goes on this machine, or why it is left out.
pub fn destination(target: &dyn Target) -> Result<PathBuf, &'static str> {
    if target.os().is_some_and(|os| os != std::env::consts::OS) {
        return Err("other OS");
    }
    if !target.present() {
        return Err("not in use on this machine");
    }
    target.install_path().ok_or("no install path (HOME unset?)")
}

/// `keylex apply`: writes (or with `dry_run`, diffs) every target in use on
/// this machine, limited to `only` if it isn't empty. Returns what happened,
/// one line per message. The config must already be free of errors.
pub fn apply(out: &Output, dry_run: bool, only: &[String]) -> Result<Vec<String>, String> {
    if let Some(bad) = only.iter().find(|n| targets::find(n).is_none()) {
        return Err(format!("unknown target `{bad}`"));
    }
    let mut log = Vec::new();
    for (target, binds) in &out.targets {
        let name = target.name();
        if !only.is_empty() && !only.iter().any(|o| o == name) {
            continue;
        }
        let path = match destination(*target) {
            Ok(path) => path,
            Err("other OS") => continue,
            Err(why) => {
                log.push(format!("{name:<9} skipped ({why})"));
                continue;
            }
        };
        let content = target.render(binds, out.layout, std::env::consts::OS);
        if dry_run {
            log.push(diff(&path, &content));
            continue;
        }
        let change = write(&path, &content).map_err(|e| format!("{}: {e}", path.display()))?;
        let shown = path.display();
        match &change {
            Change::Unchanged => {
                log.push(format!("{name:<9} unchanged {shown}"));
                continue;
            }
            Change::Created => log.push(format!("{name:<9} created {shown}")),
            Change::Updated => log.push(format!("{name:<9} updated {shown}")),
            Change::Replaced { backup } => log.push(format!(
                "{name:<9} replaced {shown} (original kept as {})",
                backup.display()
            )),
        }
        if matches!(change, Change::Created | Change::Replaced { .. }) {
            if let Some(hint) = target.setup_hint() {
                log.push(format!("{:<9} setup: {hint}", ""));
            }
        }
        log.extend(activate(*target, &path));
    }
    Ok(log)
}

/// Runs the target's load command. A failure is reported, not fatal: the
/// file is written either way and will be picked up on the next start.
fn activate(target: &dyn Target, path: &Path) -> Option<String> {
    let mut command = target.activate(path)?;
    let name = target.name();
    Some(match command.status() {
        Ok(status) if status.success() => format!("{name:<9} loaded"),
        Ok(status) => format!("warning: {name}: loading failed ({status})"),
        Err(e) => format!(
            "warning: {name}: could not run {:?}: {e}",
            command.get_program()
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_up_foreign_files_once() {
        let dir = std::env::temp_dir().join(format!("keylex-test-{}", std::process::id()));
        let path = dir.join("sub/keybindings.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "user stuff").unwrap();

        let generated = format!("// {MARKER}\n[]\n");
        assert!(matches!(
            write(&path, &generated).unwrap(),
            Change::Replaced { .. }
        ));
        assert_eq!(write(&path, &generated).unwrap(), Change::Unchanged);
        assert_eq!(
            write(&path, &format!("// {MARKER}\n[ ]\n")).unwrap(),
            Change::Updated
        );
        assert_eq!(
            fs::read_to_string(dir.join("sub/keybindings.json.keylex-backup")).unwrap(),
            "user stuff"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

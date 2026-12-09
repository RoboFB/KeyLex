//! Writing generated files: diff first, back up anything Keylex didn't write.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use similar::TextDiff;

use crate::targets::MARKER;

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

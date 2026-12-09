use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use keylex::compile::{compile, Output};
use keylex::config::Config;
use keylex::install::{self, Change};
use keylex::keys::KEYS;
use keylex::targets::{self, Target};

const EXAMPLE: &str = include_str!("../examples/keylex.toml");

/// One keybinding config, compiled into every app's own format.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Config file [default: ~/.config/keylex/keylex.toml, %APPDATA%\keylex\keylex.toml on Windows]
    #[arg(short, long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Write a commented starter config
    Init,
    /// Report errors, conflicts and skipped bindings
    Check,
    /// Write every target's file into a directory (e.g. for chezmoi)
    Build {
        #[arg(short, long, default_value = "keylex-out")]
        out: PathBuf,
        /// OS the files are for
        #[arg(long, default_value = std::env::consts::OS)]
        os: String,
    },
    /// Install the files for this machine, backing up anything Keylex didn't write
    Apply {
        /// Show the diff, write nothing
        #[arg(long)]
        dry_run: bool,
        /// Only these targets (repeatable)
        #[arg(long)]
        only: Vec<String>,
    },
    /// List the shared actions and which targets understand them
    Actions,
    /// List the key names usable in `keys = "..."`
    Keys,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let config_path = cli.config.clone().or_else(default_config_path);
    let result = match cli.command {
        Command::Init => init(config_path),
        Command::Actions => {
            print_actions();
            Ok(())
        }
        Command::Keys => {
            print_keys();
            Ok(())
        }
        Command::Check => load(config_path).and_then(|out| report(&out)),
        Command::Build { out, os } => load(config_path).and_then(|c| build(&c, &out, &os)),
        Command::Apply { dry_run, only } => {
            load(config_path).and_then(|c| apply(&c, dry_run, &only))
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn default_config_path() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    Some(base?.join("keylex").join("keylex.toml"))
}

fn init(path: Option<PathBuf>) -> Result<(), String> {
    let path = path.ok_or("no home directory; pass --config")?;
    if path.exists() {
        return Err(format!(
            "{} already exists, not overwriting it",
            path.display()
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, EXAMPLE).map_err(|e| e.to_string())?;
    println!(
        "wrote {}\nnext: edit it, then `keylex check` and `keylex apply --dry-run`",
        path.display()
    );
    Ok(())
}

fn load(path: Option<PathBuf>) -> Result<Output, String> {
    let path = path.ok_or("no home directory; pass --config")?;
    if !path.exists() {
        return Err(format!(
            "{} not found; create it with `keylex init`",
            path.display()
        ));
    }
    Ok(compile(&Config::load(&path)?))
}

/// Prints diagnostics; fails if there are errors.
fn report(out: &Output) -> Result<(), String> {
    for w in &out.warnings {
        eprintln!("warning: {w}");
    }
    for e in &out.errors {
        eprintln!("error: {e}");
    }
    if !out.errors.is_empty() {
        return Err(format!(
            "{} problem(s) in the config, nothing written",
            out.errors.len()
        ));
    }
    let counts: Vec<String> = out
        .targets
        .iter()
        .map(|(t, b)| format!("{} {}", t.name(), b.len()))
        .collect();
    eprintln!("ok: {}", counts.join(", "));
    Ok(())
}

fn build(out: &Output, dir: &Path, os: &str) -> Result<(), String> {
    report(out)?;
    for (target, binds) in &out.targets {
        let path = dir.join(target.file_name());
        let content = target.render(binds, out.layout, os);
        install::write(&path, &content).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }
    Ok(())
}

fn apply(out: &Output, dry_run: bool, only: &[String]) -> Result<(), String> {
    report(out)?;
    if let Some(bad) = only.iter().find(|n| targets::find(n).is_none()) {
        return Err(format!("unknown target `{bad}`"));
    }
    let os = std::env::consts::OS;
    for (target, binds) in &out.targets {
        let skip = target.os().is_some_and(|t| t != os)
            || (!only.is_empty() && !only.iter().any(|o| o == target.name()));
        if skip {
            continue;
        }
        if !target.present() {
            println!("{:<9} skipped (not in use on this machine)", target.name());
            continue;
        }
        let Some(path) = target.install_path() else {
            continue;
        };
        let content = target.render(binds, out.layout, os);
        if dry_run {
            print!("{}", install::diff(&path, &content));
            continue;
        }
        let change =
            install::write(&path, &content).map_err(|e| format!("{}: {e}", path.display()))?;
        report_change(*target, &path, &change);
        if change != Change::Unchanged {
            activate(*target, &path);
        }
    }
    Ok(())
}

/// Runs the target's load command. A failure is reported, not fatal: the
/// file is written either way and will be picked up on the next start.
fn activate(target: &dyn Target, path: &Path) {
    let Some(mut command) = target.activate(path) else {
        return;
    };
    match command.status() {
        Ok(status) if status.success() => println!("{:<9} loaded", target.name()),
        Ok(status) => eprintln!("warning: {}: loading failed ({status})", target.name()),
        Err(e) => eprintln!(
            "warning: {}: could not run {:?}: {e}",
            target.name(),
            command.get_program()
        ),
    }
}

fn report_change(target: &dyn Target, path: &Path, change: &Change) {
    let what = match change {
        Change::Unchanged => return println!("{:<9} unchanged {}", target.name(), path.display()),
        Change::Created => "created",
        Change::Updated => "updated",
        Change::Replaced { backup } => {
            println!(
                "{:<9} replaced {} (original kept as {})",
                target.name(),
                path.display(),
                backup.display()
            );
            ""
        }
    };
    if !what.is_empty() {
        println!("{:<9} {what} {}", target.name(), path.display());
    }
    if matches!(change, Change::Created | Change::Replaced { .. }) {
        if let Some(hint) = target.setup_hint() {
            println!("{:<9} setup: {hint}", "");
        }
    }
}

fn print_actions() {
    let mut table: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for target in targets::all() {
        for (action, _) in target.actions() {
            table.entry(action).or_default().push(target.name());
        }
    }
    for (action, names) in table {
        println!("{action:<22} {}", names.join(", "));
    }
    println!("\n`run = \"program\"` launches a program on: hyprland, windows");
}

fn print_keys() {
    let names: Vec<&str> = KEYS.iter().map(|k| k.name).collect();
    println!("keys:      {}", names.join(" "));
    println!("modifiers: ctrl alt shift super (also: win, meta, cmd)");
    println!("\nKeys name the *position* as printed on a US keyboard: on a German");
    println!("keyboard `z` is the key labeled Y. `iso` is the extra key left of Z/Y.");
}

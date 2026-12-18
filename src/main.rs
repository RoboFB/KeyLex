use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use keylex::compile::{compile, Output};
use keylex::config::Config;
use keylex::install;
use keylex::keys::KEYS;
use keylex::targets;

/// The starter config `init` writes: the main file and what it includes.
const EXAMPLE: [(&str, &str); 3] = [
    ("keylex.toml", include_str!("../examples/keylex.toml")),
    ("desktop.toml", include_str!("../examples/desktop.toml")),
    ("apps.toml", include_str!("../examples/apps.toml")),
];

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
    /// Open a local web page to view, edit and apply the config
    Web {
        /// Print the address instead of opening a browser
        #[arg(long)]
        no_open: bool,
    },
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
        Command::Web { no_open } => config_path
            .ok_or_else(|| "no home directory; pass --config".to_string())
            .and_then(|path| keylex::web::serve(&path, !no_open)),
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
    let dir = path.parent().unwrap_or(Path::new(""));
    // The main file goes where asked, the included ones next to it.
    let files: Vec<(PathBuf, &str)> = EXAMPLE
        .iter()
        .enumerate()
        .map(|(i, (name, text))| (if i == 0 { path.clone() } else { dir.join(name) }, *text))
        .collect();
    if let Some((taken, _)) = files.iter().find(|(p, _)| p.exists()) {
        return Err(format!(
            "{} already exists, not overwriting it",
            taken.display()
        ));
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for (file, text) in &files {
        fs::write(file, text).map_err(|e| format!("{}: {e}", file.display()))?;
        println!("wrote {}", file.display());
    }
    println!("next: edit them, then `keylex check` and `keylex apply --dry-run`");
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
    for line in install::apply(out, dry_run, only)? {
        if dry_run {
            print!("{line}");
        } else {
            println!("{line}");
        }
    }
    Ok(())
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
    let run: Vec<&str> = targets::all()
        .iter()
        .filter(|t| t.run_command("x").is_some())
        .map(|t| t.name())
        .collect();
    println!(
        "\n`run = \"program\"` launches a program on: {}",
        run.join(", ")
    );
}

fn print_keys() {
    let names: Vec<&str> = KEYS.iter().map(|k| k.name).collect();
    println!("keys:      {}", names.join(" "));
    println!("modifiers: ctrl alt shift super (also: win, meta, cmd)");
    println!("\nKeys name the *position* as printed on a US keyboard: on a German");
    println!("keyboard `z` is the key labeled Y. `iso` is the extra key left of Z/Y.");
}

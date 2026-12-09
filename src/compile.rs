//! Turns a [`Config`] into per-target binding lists, and reports everything
//! that's wrong or suspicious about it along the way.

use std::collections::HashMap;

use crate::config::Config;
use crate::keys::{Chord, Layout};
use crate::targets::{self, Scope, Target};

/// One resolved binding for one target.
#[derive(Debug, Clone)]
pub struct Binding {
    pub chord: Chord,
    /// The target's own command for it (already translated).
    pub command: String,
    /// What it does, for comments and messages: an action id, `run kitty`, ...
    pub label: String,
    /// Position of its `[[bind]]` in the config, counting from 0.
    pub index: usize,
}

/// The compile result: bindings grouped by target, plus diagnostics.
#[derive(Default)]
pub struct Output {
    pub targets: Vec<(&'static dyn Target, Vec<Binding>)>,
    /// Copied from the config; renderers need it.
    pub layout: Layout,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Output {
    pub fn bindings_for(&self, name: &str) -> &[Binding] {
        self.targets
            .iter()
            .find(|(t, _)| t.name() == name)
            .map_or(&[], |(_, b)| b.as_slice())
    }
}

pub fn compile(config: &Config) -> Output {
    let mut out = Output {
        targets: targets::all().iter().map(|t| (*t, Vec::new())).collect(),
        layout: config.layout,
        ..Output::default()
    };
    // Per target: chord -> label of the bind that claimed it first.
    let mut taken: HashMap<(&str, Chord), String> = HashMap::new();

    for (index, bind) in config.binds.iter().enumerate() {
        let here = format!("bind #{} (`{}`)", index + 1, bind.keys);
        let chord = match Chord::parse(&bind.keys) {
            Ok(chord) => chord,
            Err(e) => {
                out.errors.push(format!("{here}: {e}"));
                continue;
            }
        };
        let here = format!("bind #{} (`{chord}`)", index + 1);

        if bind.action.is_some() && bind.run.is_some() {
            out.errors
                .push(format!("{here}: use either `action` or `run`, not both"));
            continue;
        }
        if bind.action.is_none() && bind.run.is_none() && bind.native.is_empty() {
            out.errors.push(format!(
                "{here}: nothing to do; add `action`, `run` or `native`"
            ));
            continue;
        }
        let unknown: Vec<&str> = bind
            .only
            .iter()
            .flatten()
            .chain(bind.native.keys())
            .map(String::as_str)
            .filter(|name| targets::find(name).is_none())
            .collect();
        if !unknown.is_empty() {
            let known: Vec<_> = targets::all().iter().map(|t| t.name()).collect();
            out.errors.push(format!(
                "{here}: unknown target `{}` (known: {})",
                unknown.join("`, `"),
                known.join(", ")
            ));
            continue;
        }

        let label = match (&bind.action, &bind.run) {
            (Some(action), _) => action.clone(),
            (_, Some(program)) => format!("run {program}"),
            _ => "native".to_string(),
        };

        let mut applied = 0;
        for (target, bindings) in &mut out.targets {
            let name = target.name();
            if bind
                .only
                .as_ref()
                .is_some_and(|only| !only.iter().any(|o| o == name))
            {
                continue;
            }
            let command =
                bind.native
                    .get(name)
                    .cloned()
                    .or_else(|| match (&bind.action, &bind.run) {
                        (Some(action), _) => target.action_command(action).map(str::to_string),
                        (_, Some(program)) => target.run_command(program),
                        _ => None,
                    });
            let Some(command) = command else {
                // Only worth saying when the user asked for this target by name.
                if bind.only.is_some() {
                    out.warnings.push(format!(
                        "{here}: `{name}` has no translation for `{label}`, skipped there"
                    ));
                }
                continue;
            };
            if let Err(why) = target.check_chord(&chord, config.layout) {
                out.warnings
                    .push(format!("{here}: skipped for {name}: {why}"));
                continue;
            }
            if let Some(first) = taken.get(&(name, chord)) {
                out.errors.push(format!(
                    "{here}: `{chord}` is already bound to `{first}` in {name}"
                ));
                continue;
            }
            taken.insert((name, chord), label.clone());
            bindings.push(Binding {
                chord,
                command,
                label: label.clone(),
                index,
            });
            applied += 1;
        }

        if applied == 0 && !out.errors.last().is_some_and(|e| e.starts_with(&here)) {
            match &bind.action {
                Some(action) if !targets::all().iter().any(|t| t.action_command(action).is_some()) => out
                    .errors
                    .push(format!("{here}: unknown action `{action}`{} (see `keylex actions`, or use `native`)", suggest(action))),
                _ => out.warnings.push(format!("{here}: no target ended up using this binding")),
            }
        }
    }

    out.warnings.extend(shadowed(&out));
    out
}

/// `", did you mean `tab.close`?"` for a near-miss action id, else "".
fn suggest(action: &str) -> String {
    let best = targets::all()
        .iter()
        .flat_map(|t| t.actions())
        .map(|(id, _)| (edit_distance(action, id), *id))
        .min();
    match best {
        Some((d, id)) if d <= 3 => format!(", did you mean `{id}`?"),
        _ => String::new(),
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diag = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (diag + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            diag = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// Some targets see a key before others and keep it: a desktop-wide chord
/// fires before any app on the same OS, and tmux sits between the terminal
/// and the shell. The same chord bound in the inner target never fires.
fn shadowed(out: &Output) -> Vec<String> {
    let grabs_first = |outer: &dyn Target, inner: &dyn Target| {
        let desktop = outer.scope() == Scope::Global
            && inner.scope() == Scope::App
            && inner.os().is_none_or(|os| Some(os) == outer.os());
        desktop || outer.wraps().contains(&inner.name())
    };
    let mut warnings = Vec::new();
    for (outer, outer_binds) in &out.targets {
        for (inner, inner_binds) in &out.targets {
            if !grabs_first(*outer, *inner) {
                continue;
            }
            for a in inner_binds {
                if let Some(o) = outer_binds.iter().find(|o| o.chord == a.chord) {
                    warnings.push(format!(
                        "`{}`: {} binding `{}` is unreachable, {} grabs it for `{}` first",
                        a.chord,
                        inner.name(),
                        a.label,
                        outer.name(),
                        o.label
                    ));
                }
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(toml: &str) -> Output {
        compile(&Config::parse(toml).unwrap())
    }

    #[test]
    fn shared_action_reaches_every_target_that_knows_it() {
        let out = run("[[bind]]\nkeys = \"ctrl+z\"\naction = \"edit.undo\"");
        assert!(out.errors.is_empty(), "{:?}", out.errors);
        assert_eq!(out.bindings_for("vscode").len(), 1);
        assert_eq!(out.bindings_for("fish").len(), 1);
        assert!(out.bindings_for("hyprland").is_empty());
    }

    #[test]
    fn duplicate_chord_in_one_target_is_an_error() {
        let out = run("[[bind]]\nkeys = \"ctrl+w\"\naction = \"tab.close\"\n[[bind]]\nkeys = \"Ctrl+W\"\naction = \"tab.new\"");
        assert_eq!(out.errors.len(), 1, "{:?}", out.errors);
        assert!(out.errors[0].contains("tab.close"));
    }

    #[test]
    fn same_chord_in_different_apps_is_fine() {
        let out = run("[[bind]]\nkeys = \"ctrl+w\"\naction = \"tab.close\"\nonly = [\"vscode\"]\n[[bind]]\nkeys = \"ctrl+w\"\naction = \"word.delete_back\"\nonly = [\"fish\"]");
        assert!(out.errors.is_empty(), "{:?}", out.errors);
    }

    #[test]
    fn unknown_action_and_target_are_errors() {
        assert_eq!(
            run("[[bind]]\nkeys = \"f1\"\naction = \"nope.nope\"")
                .errors
                .len(),
            1
        );
        assert_eq!(
            run("[[bind]]\nkeys = \"f1\"\nnative = { emacs = \"x\" }")
                .errors
                .len(),
            1
        );
        let typo = run("[[bind]]\nkeys = \"f1\"\naction = \"tab.closee\"");
        assert!(
            typo.errors[0].contains("did you mean `tab.close`"),
            "{:?}",
            typo.errors
        );
    }

    #[test]
    fn global_binding_shadows_app_binding() {
        let out = run("[[bind]]\nkeys = \"super+h\"\naction = \"window.focus_left\"\n[[bind]]\nkeys = \"super+h\"\nnative = { vscode = \"foo\" }");
        assert!(out.errors.is_empty(), "{:?}", out.errors);
        assert!(
            out.warnings.iter().any(|w| w.contains("unreachable")),
            "{:?}",
            out.warnings
        );
    }

    #[test]
    fn native_overrides_action_for_one_target() {
        let out = run("[[bind]]\nkeys = \"ctrl+w\"\naction = \"tab.close\"\nnative = { vscode = \"my.close\" }");
        assert_eq!(out.bindings_for("vscode")[0].command, "my.close");
    }
}

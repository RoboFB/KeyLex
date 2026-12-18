//! The shipped example must stay clean: `keylex init` hands it to new users.

use std::path::Path;

use keylex::compile::compile;
use keylex::config::Config;

const MAIN: &str = "examples/keylex.toml";

#[test]
fn example_config_has_no_errors_or_warnings() {
    let config = Config::load(Path::new(MAIN)).unwrap();
    assert_eq!(
        config.files.len(),
        3,
        "keylex.toml should include desktop.toml and apps.toml"
    );
    let out = compile(&config);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    for (target, binds) in &out.targets {
        assert!(!binds.is_empty(), "{} got no bindings", target.name());
    }
}

#[test]
fn example_config_also_works_with_german_layout() {
    let read = |p: &Path| {
        let text = std::fs::read_to_string(p)?;
        Ok(if p == Path::new(MAIN) {
            text.replace("layout = \"us\"", "layout = \"de\"")
        } else {
            text
        })
    };
    let config = Config::load_with(Path::new(MAIN), &read).unwrap();
    assert_eq!(config.layout, keylex::keys::Layout::De);
    let out = compile(&config);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
}

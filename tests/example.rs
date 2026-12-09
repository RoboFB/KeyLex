//! The shipped example must stay clean: `keylex init` hands it to new users.

use keylex::compile::compile;
use keylex::config::Config;

#[test]
fn example_config_has_no_errors_or_warnings() {
    let config = Config::parse(include_str!("../examples/keylex.toml")).unwrap();
    let out = compile(&config);
    assert!(out.errors.is_empty(), "{:?}", out.errors);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    for (target, binds) in &out.targets {
        assert!(!binds.is_empty(), "{} got no bindings", target.name());
    }
}

#[test]
fn example_config_also_works_with_german_layout() {
    let text =
        include_str!("../examples/keylex.toml").replace("layout = \"us\"", "layout = \"de\"");
    let out = compile(&Config::parse(&text).unwrap());
    assert!(out.errors.is_empty(), "{:?}", out.errors);
}

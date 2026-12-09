//! Keylex: one keybinding config, compiled into every app's own format.
//!
//! `keylex.toml` -> [`config::Config`] -> [`compile::compile`] -> one
//! [`targets::Target`] renders each output file -> [`install`] writes it.

pub mod compile;
pub mod config;
pub mod install;
pub mod keys;
pub mod targets;
pub mod web;

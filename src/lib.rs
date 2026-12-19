//! Finds VST3 and CLAP plugins and checks that they load.
//!
//! Loading a plugin runs code you do not control, and plugins sometimes crash or hang while
//! loading. This crate therefore never loads a plugin in the calling process. [`scan::scan`]
//! starts the `rustonic-scanner` executable again as a child process for every plugin and gives
//! it a time limit.

pub mod database;
pub mod discover;
pub mod model;
pub mod moduleinfo;
pub mod paths;
pub mod probe;
pub mod scan;

pub use model::{Format, PluginDatabase, PluginEntry, Status, SCHEMA_VERSION};

//! Checks one plugin library. This module loads plugin code, so call it only from the child
//! process (`rustonic-scanner probe`), never from the process that owns the user interface.

use crate::model::{Format, Status};
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::path::Path;

/// Printed by the child process after this prefix so that any text the plugin writes to
/// standard output cannot be mistaken for the result.
pub const RESULT_PREFIX: &str = "RUSTONIC_PROBE:";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeResult {
    pub status: Status,
    pub message: Option<String>,
}

impl ProbeResult {
    pub fn new(status: Status, message: Option<String>) -> Self {
        Self { status, message }
    }
}

/// The symbol that every library of this format must export.
pub fn entry_symbol(format: Format) -> &'static str {
    match format {
        Format::Vst3 => "GetPluginFactory",
        Format::Clap => "clap_entry",
    }
}

/// Loads `binary`, looks for the entry point, and unloads it again.
pub fn probe_binary(binary: &Path, format: Format) -> ProbeResult {
    // SAFETY: loading a library runs its initialisation code. That is the reason this function
    // runs in a throwaway child process with a time limit.
    let library = match unsafe { libloading::Library::new(binary) } {
        Ok(library) => library,
        Err(error) => return ProbeResult::new(Status::LoadFailed, Some(error.to_string())),
    };

    let symbol = entry_symbol(format);
    let mut name = symbol.as_bytes().to_vec();
    name.push(0);

    // SAFETY: we only check that the symbol exists. We never call or dereference it.
    let found = unsafe { library.get::<*const c_void>(name.as_slice()) }.is_ok();
    drop(library);

    if found {
        ProbeResult::new(Status::Ok, None)
    } else {
        ProbeResult::new(
            Status::MissingEntryPoint,
            Some(format!("the library does not export `{symbol}`")),
        )
    }
}

/// Finds the result line in the output of a probe process.
pub fn parse_output(stdout: &str) -> Option<ProbeResult> {
    stdout
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix(RESULT_PREFIX))
        .and_then(|json| serde_json::from_str(json.trim()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_result_among_plugin_noise() {
        let output = "plugin says hello\nRUSTONIC_PROBE:{\"status\":\"ok\",\"message\":null}\n";
        let result = parse_output(output).unwrap();
        assert_eq!(result.status, Status::Ok);
    }

    #[test]
    fn no_result_line_means_none() {
        assert!(parse_output("just noise\n").is_none());
    }

    #[test]
    fn missing_file_is_a_load_failure() {
        let result = probe_binary(Path::new("/definitely/not/here.vst3"), Format::Vst3);
        assert_eq!(result.status, Status::LoadFailed);
    }
}

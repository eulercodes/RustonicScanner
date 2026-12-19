use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Version of the database format. Rustonic checks this number before it reads the file.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Vst3,
    Clap,
}

impl Format {
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Vst3 => "vst3",
            Format::Clap => "clap",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "vst3" => Some(Format::Vst3),
            "clap" => Some(Format::Clap),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// The library loaded and exports the entry point for its format.
    Ok,
    /// The operating system could not load the library (missing dependency, wrong CPU, ...).
    LoadFailed,
    /// The library loaded but does not export the expected entry point.
    MissingEntryPoint,
    /// The probe process ended without reporting a result.
    Crashed,
    /// The probe process did not finish in time and was stopped.
    TimedOut,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::LoadFailed => "load failed",
            Status::MissingEntryPoint => "missing entry point",
            Status::Crashed => "crashed",
            Status::TimedOut => "timed out",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEntry {
    pub name: String,
    pub vendor: Option<String>,
    pub version: Option<String>,
    pub format: Format,
    /// The file or bundle folder as the user sees it.
    pub path: PathBuf,
    /// The shared library inside it that gets loaded.
    pub binary: PathBuf,
    pub unique_id: Option<String>,
    pub category: Option<String>,
    pub status: Status,
    pub message: Option<String>,
    /// Modification time of `binary`, in seconds since the Unix epoch. Used for caching.
    pub modified_unix: u64,
    /// Size of `binary` in bytes. Used for caching.
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDatabase {
    pub schema_version: u32,
    pub scanner_version: String,
    pub scanned_at_unix: u64,
    pub plugins: Vec<PluginEntry>,
}

impl PluginDatabase {
    pub fn new(plugins: Vec<PluginEntry>, scanned_at_unix: u64) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            scanner_version: env!("CARGO_PKG_VERSION").to_string(),
            scanned_at_unix,
            plugins,
        }
    }
}

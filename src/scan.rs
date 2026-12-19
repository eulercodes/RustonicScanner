//! Runs a scan: discover plugins, probe each one in a child process, build the database.

use crate::discover::{discover, Candidate};
use crate::model::{PluginDatabase, PluginEntry, Status};
use crate::moduleinfo::{self, ModuleInfo};
use crate::probe::{self, ProbeResult};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct ScanOptions {
    /// Folders to search.
    pub dirs: Vec<PathBuf>,
    /// How long each plugin gets before its probe process is stopped.
    pub timeout: Duration,
    /// An earlier database. Plugins that have not changed since, and loaded fine, are not probed again.
    pub previous: Option<PluginDatabase>,
    /// The `rustonic-scanner` executable that is started for each probe.
    pub scanner_exe: PathBuf,
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Modification time (seconds since the Unix epoch) and size of a file.
pub fn file_stamp(path: &Path) -> (u64, u64) {
    match std::fs::metadata(path) {
        Ok(meta) => {
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs());
            (modified, meta.len())
        }
        Err(_) => (0, 0),
    }
}

/// Probes one plugin in a child process and returns what it reported.
///
/// A crash and a timeout are reported as results, not as errors: the point of the child process
/// is that bad plugins cannot hurt the caller.
pub fn probe_in_child(exe: &Path, candidate: &Candidate, timeout: Duration) -> ProbeResult {
    let spawned = Command::new(exe)
        .arg("probe")
        .arg("--format")
        .arg(candidate.format.as_str())
        .arg("--binary")
        .arg(&candidate.binary)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();

    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => {
            return ProbeResult::new(
                Status::LoadFailed,
                Some(format!("could not start the probe process: {error}")),
            )
        }
    };

    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(exit)) => {
                let mut output = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    let _ = stdout.read_to_string(&mut output);
                }
                return probe::parse_output(&output).unwrap_or_else(|| {
                    ProbeResult::new(
                        Status::Crashed,
                        Some(format!("the probe process ended with {exit} and no result")),
                    )
                });
            }
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return ProbeResult::new(
                        Status::TimedOut,
                        Some(format!("no answer after {} seconds", timeout.as_secs())),
                    );
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(error) => {
                return ProbeResult::new(
                    Status::Crashed,
                    Some(format!("could not wait for the probe process: {error}")),
                )
            }
        }
    }
}

fn display_name(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown plugin")
        .to_string()
}

/// Scans `options.dirs` and returns the database. `on_entry` is called after each plugin, with
/// `true` when the result came from the cache.
pub fn scan(options: &ScanOptions, mut on_entry: impl FnMut(&PluginEntry, bool)) -> PluginDatabase {
    let mut plugins = Vec::new();

    for candidate in discover(&options.dirs) {
        let (modified_unix, size) = file_stamp(&candidate.binary);

        let cached = options.previous.as_ref().and_then(|db| {
            db.plugins.iter().find(|p| {
                p.path == candidate.path
                    && p.format == candidate.format
                    && p.modified_unix == modified_unix
                    && p.size == size
                    && p.status == Status::Ok
            })
        });
        if let Some(entry) = cached {
            on_entry(entry, true);
            plugins.push(entry.clone());
            continue;
        }

        let info = if candidate.path.is_dir() {
            moduleinfo::read(&candidate.path)
        } else {
            ModuleInfo::default()
        };
        let result = probe_in_child(&options.scanner_exe, &candidate, options.timeout);

        let entry = PluginEntry {
            name: info.name.unwrap_or_else(|| display_name(&candidate.path)),
            vendor: info.vendor,
            version: info.version,
            format: candidate.format,
            path: candidate.path,
            binary: candidate.binary,
            unique_id: info.unique_id,
            category: info.category,
            status: result.status,
            message: result.message,
            modified_unix,
            size,
        };
        on_entry(&entry, false);
        plugins.push(entry);
    }

    PluginDatabase::new(plugins, now_unix())
}

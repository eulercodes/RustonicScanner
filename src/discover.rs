//! Finds plugin files and bundle folders and works out which library inside each one to load.

use crate::model::Format;
use std::path::{Path, PathBuf};

/// A plugin found on disk, before it has been probed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub format: Format,
    /// The file or bundle folder as the user sees it.
    pub path: PathBuf,
    /// The library that gets loaded. Equal to `path` for single-file plugins.
    pub binary: PathBuf,
}

/// How deep to look inside vendor folders such as `VST3/Vendor/Plugin.vst3`.
const MAX_DEPTH: usize = 4;

/// Finds every VST3 and CLAP plugin under `dirs`. Missing folders are skipped.
pub fn discover(dirs: &[PathBuf]) -> Vec<Candidate> {
    let mut found = Vec::new();
    for dir in dirs {
        walk(dir, 0, &mut found);
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<Candidate>) {
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(format) = format_of(&path) {
            if let Some(binary) = resolve_binary(&path, format) {
                out.push(Candidate {
                    format,
                    path,
                    binary,
                });
            }
            // Never look inside a plugin bundle for more plugins.
            continue;
        }
        if path.is_dir() {
            walk(&path, depth + 1, out);
        }
    }
}

fn format_of(path: &Path) -> Option<Format> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "vst3" => Some(Format::Vst3),
        "clap" => Some(Format::Clap),
        _ => None,
    }
}

/// Returns the library to load for a plugin file or bundle folder.
///
/// A single file is its own library. A folder is a bundle, and the library sits at a
/// platform-specific place inside it.
pub fn resolve_binary(root: &Path, format: Format) -> Option<PathBuf> {
    if root.is_file() {
        return Some(root.to_path_buf());
    }
    if !root.is_dir() {
        return None;
    }
    let stem = root.file_stem()?.to_str()?;
    bundle_binary(root, stem, format)
}

#[cfg(target_os = "windows")]
fn bundle_binary(root: &Path, stem: &str, format: Format) -> Option<PathBuf> {
    ["x86_64-win", "arm64ec-win", "arm64-win"]
        .iter()
        .map(|arch| {
            root.join("Contents")
                .join(arch)
                .join(format!("{stem}.{}", format.as_str()))
        })
        .find(|p| p.is_file())
}

#[cfg(target_os = "macos")]
fn bundle_binary(root: &Path, _stem: &str, _format: Format) -> Option<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("Contents").join("MacOS"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    files.into_iter().next()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn bundle_binary(root: &Path, stem: &str, _format: Format) -> Option<PathBuf> {
    let candidate = root
        .join("Contents")
        .join(format!("{}-linux", std::env::consts::ARCH))
        .join(format!("{stem}.so"));
    candidate.is_file().then_some(candidate)
}

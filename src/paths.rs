//! Default plugin folders for each operating system.

use std::env;
use std::path::PathBuf;

fn env_path(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// The folders where plugins are normally installed, whether or not they exist.
pub fn default_search_paths() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Some(common) = env_path("COMMONPROGRAMFILES") {
            dirs.push(common.join("VST3"));
            dirs.push(common.join("CLAP"));
        }
        if let Some(local) = env_path("LOCALAPPDATA") {
            dirs.push(local.join("Programs").join("Common").join("VST3"));
            dirs.push(local.join("Programs").join("Common").join("CLAP"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        for kind in ["VST3", "CLAP"] {
            dirs.push(PathBuf::from("/Library/Audio/Plug-Ins").join(kind));
            if let Some(home) = env_path("HOME") {
                dirs.push(home.join("Library/Audio/Plug-Ins").join(kind));
            }
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(home) = env_path("HOME") {
            dirs.push(home.join(".vst3"));
            dirs.push(home.join(".clap"));
        }
        for base in ["/usr/lib", "/usr/local/lib"] {
            dirs.push(PathBuf::from(base).join("vst3"));
            dirs.push(PathBuf::from(base).join("clap"));
        }
    }

    dirs
}

/// Where the plugin database is stored when the user does not choose a path.
pub fn default_database_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = env_path("APPDATA");

    #[cfg(target_os = "macos")]
    let base = env_path("HOME").map(|h| h.join("Library/Application Support"));

    #[cfg(all(unix, not(target_os = "macos")))]
    let base =
        env_path("XDG_DATA_HOME").or_else(|| env_path("HOME").map(|h| h.join(".local/share")));

    let base = base.unwrap_or_else(|| PathBuf::from("."));

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let folder = "Rustonic";
    #[cfg(all(unix, not(target_os = "macos")))]
    let folder = "rustonic";

    base.join(folder).join("plugins.json")
}

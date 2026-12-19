use crate::model::PluginDatabase;
use std::io;
use std::path::Path;

pub fn load(path: &Path) -> io::Result<PluginDatabase> {
    let text = std::fs::read_to_string(path)?;
    serde_json::from_str(&text).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Writes the database as pretty JSON, creating parent folders. The file is written to a
/// temporary name first and then renamed, so a reader never sees a half-written file.
pub fn save(path: &Path, database: &PluginDatabase) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(database)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, json)?;
    std::fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("plugins.json");
        let db = PluginDatabase::new(Vec::new(), 42);
        save(&path, &db).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.scanned_at_unix, 42);
        assert_eq!(loaded.schema_version, crate::SCHEMA_VERSION);
    }
}

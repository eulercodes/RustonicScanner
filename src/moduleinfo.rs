//! Reads plugin details from the `moduleinfo.json` file that many VST3 bundles include.
//!
//! The file is optional. When it is missing or cannot be parsed, the scanner falls back to the
//! file name. Files that contain comments are not supported yet and are treated as missing.

use serde_json::Value;
use std::path::Path;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ModuleInfo {
    pub name: Option<String>,
    pub vendor: Option<String>,
    pub version: Option<String>,
    pub unique_id: Option<String>,
    pub category: Option<String>,
}

/// Looks for `moduleinfo.json` inside a bundle folder.
pub fn read(bundle: &Path) -> ModuleInfo {
    for relative in [
        "Contents/moduleinfo.json",
        "Contents/Resources/moduleinfo.json",
    ] {
        let Ok(text) = std::fs::read_to_string(bundle.join(relative)) else {
            continue;
        };
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            return parse(&value);
        }
    }
    ModuleInfo::default()
}

pub fn parse(root: &Value) -> ModuleInfo {
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(str::to_string);

    // The first class in the "Audio Module Class" category is the plugin itself.
    let class = root
        .get("Classes")
        .and_then(Value::as_array)
        .and_then(|classes| {
            classes
                .iter()
                .find(|c| c.get("Category").and_then(Value::as_str) == Some("Audio Module Class"))
        });

    let sub_categories = class
        .and_then(|c| c.get("Sub Categories"))
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("|")
        })
        .filter(|joined| !joined.is_empty());

    ModuleInfo {
        name: text(root.get("Name")).or_else(|| text(class.and_then(|c| c.get("Name")))),
        vendor: text(root.get("Factory Info").and_then(|f| f.get("Vendor")))
            .or_else(|| text(class.and_then(|c| c.get("Vendor")))),
        version: text(root.get("Version")).or_else(|| text(class.and_then(|c| c.get("Version")))),
        unique_id: text(class.and_then(|c| c.get("CID"))),
        category: sub_categories,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_typical_file() {
        let value: Value = serde_json::from_str(
            r#"{
                "Name": "Example EQ",
                "Version": "1.2.0",
                "Factory Info": { "Vendor": "Example Audio" },
                "Classes": [
                    { "CID": "ABCD", "Category": "Component Controller Class", "Name": "ctl" },
                    { "CID": "0123", "Category": "Audio Module Class", "Name": "Example EQ",
                      "Sub Categories": ["Fx", "EQ"] }
                ]
            }"#,
        )
        .unwrap();
        let info = parse(&value);
        assert_eq!(info.name.as_deref(), Some("Example EQ"));
        assert_eq!(info.vendor.as_deref(), Some("Example Audio"));
        assert_eq!(info.version.as_deref(), Some("1.2.0"));
        assert_eq!(info.unique_id.as_deref(), Some("0123"));
        assert_eq!(info.category.as_deref(), Some("Fx|EQ"));
    }

    #[test]
    fn empty_object_gives_empty_info() {
        assert_eq!(parse(&serde_json::json!({})), ModuleInfo::default());
    }
}

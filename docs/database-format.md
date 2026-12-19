# Database format

`plugins.json` is UTF-8 JSON. Hosts should check `schema_version` before reading anything else. A change that breaks readers raises the number.

## Schema 1

```json
{
  "schema_version": 1,
  "scanner_version": "0.1.0",
  "scanned_at_unix": 1766000000,
  "plugins": [
    {
      "name": "Example EQ",
      "vendor": "Example Audio",
      "version": "1.2.0",
      "format": "vst3",
      "path": "/usr/lib/vst3/Example EQ.vst3",
      "binary": "/usr/lib/vst3/Example EQ.vst3/Contents/x86_64-linux/Example EQ.so",
      "unique_id": "ABCDEF0123456789ABCDEF0123456789",
      "category": "Fx|EQ",
      "status": "ok",
      "message": null,
      "modified_unix": 1765000000,
      "size": 4821504
    }
  ]
}
```

| Field | Type | Notes |
| --- | --- | --- |
| `schema_version` | number | Currently 1. |
| `scanner_version` | string | Version of the scanner that wrote the file. |
| `scanned_at_unix` | number | Seconds since the Unix epoch. |
| `plugins[].name` | string | From `moduleinfo.json`, or the file name. |
| `plugins[].vendor`, `version`, `unique_id`, `category` | string or null | Null when unknown. `category` joins sub-categories with `\|`. |
| `plugins[].format` | `"vst3"` or `"clap"` | |
| `plugins[].path` | string | The file or bundle folder. |
| `plugins[].binary` | string | The library that gets loaded. |
| `plugins[].status` | string | `ok`, `load_failed`, `missing_entry_point`, `crashed` or `timed_out`. |
| `plugins[].message` | string or null | Detail for a failed status. |
| `plugins[].modified_unix`, `size` | number | Of `binary`. Used to skip unchanged plugins. |

The file is written to a temporary name and then renamed, so a reader never sees a half-written file.

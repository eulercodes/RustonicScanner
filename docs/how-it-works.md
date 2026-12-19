# How it works

```
scan
 ├─ discover        walk the plugin folders, find *.vst3 and *.clap
 │                  resolve each bundle folder to the library inside
 ├─ cache check     same path, size and modified time, and loaded fine last time? reuse it
 ├─ moduleinfo      read name, vendor and category from the bundle, if it has moduleinfo.json
 ├─ probe (child)   start `rustonic-scanner probe ...` and wait, with a time limit
 │                    load the library
 │                    check that the entry point exists
 │                    print one result line, then exit
 └─ database        write plugins.json (temporary file, then rename)
```

## Why a child process

Loading a library runs its start-up code, and that code is not ours. Plugins have been known to crash, hang, open a window, or print to the console. Running the load in its own process means:

- a crash ends the child, and the scan records `crashed`,
- a hang is stopped after the timeout and recorded as `timed_out`,
- text the plugin prints cannot be mixed up with the result, because the result is a line with the prefix `RUSTONIC_PROBE:`.

## Bundle layouts

| Platform | VST3 bundle | CLAP |
| --- | --- | --- |
| Windows | `Name.vst3\Contents\x86_64-win\Name.vst3` (arm64ec and arm64 are tried too) | file |
| macOS | first file in `Name.vst3/Contents/MacOS/` | bundle: first file in `Contents/MacOS/` |
| Linux | `Name.vst3/Contents/<arch>-linux/Name.so` | file |

A file with the right extension is treated as the library itself. A folder with the right extension but no library inside is skipped. The scanner does not look for plugins inside a bundle.

## What "ok" means

`ok` means the library loaded and exports `GetPluginFactory` (VST3) or `clap_entry` (CLAP). It does not mean the plugin works: the scanner never calls into the plugin. Checking the factory and instantiating plugins is the host's job, and richer metadata is on the roadmap.

## What the statuses mean

| Status | Meaning |
| --- | --- |
| `ok` | Loaded, entry point present. |
| `load_failed` | The operating system refused to load it: a missing dependency, the wrong CPU architecture, or a damaged file. The message has the system's reason. |
| `missing_entry_point` | It is a library, but not a plugin of this format. |
| `crashed` | The probe process ended without a result. |
| `timed_out` | The probe process did not finish in time and was stopped. |

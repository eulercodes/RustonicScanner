<p align="center">
  <img src="assets/branding/banner.png" alt="Rustonic Scanner: finds VST3 and CLAP plugins and checks that they load safely" width="100%">
</p>

<p align="center">
  <a href="https://github.com/eulercodes/RustonicScanner/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/eulercodes/RustonicScanner/ci.yml?branch=main&label=CI&color=CE7546&labelColor=17191C" alt="CI status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/eulercodes/RustonicScanner?color=CE7546&labelColor=17191C" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/Rust-1.80%2B-CE7546?labelColor=17191C" alt="Rust 1.80 or newer">
  <img src="https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-CE7546?labelColor=17191C" alt="Windows, Linux and macOS">
</p>

Rustonic Scanner is the plugin scanner for the [Rustonic](https://github.com/eulercodes/Rustonic) digital audio workstation. It also works on its own, as a command-line tool and a Rust library.

It does three things:

1. **Finds plugins**, including the ones that are whole folders. A `.vst3` is often a bundle with the library, resources and `moduleinfo.json` inside, and the scanner works out which file in it to load.
2. **Checks that each plugin loads**, in a separate process with a time limit. If a plugin crashes or hangs while loading, the scanner reports it and carries on with the next one.
3. **Writes a plugin database** (`plugins.json`) that a host reads instead of scanning again at every start. Unchanged plugins are not probed twice.

> **Status: early.** VST3 and CLAP are supported. Names and vendors come from `moduleinfo.json` when a bundle has one, and from the file name otherwise. Reading names from CLAP descriptors and from the VST3 factory is on the [roadmap](ROADMAP.md).

## Install

You need [Rust](https://rustup.rs) 1.80 or newer.

```sh
cargo install --git https://github.com/eulercodes/RustonicScanner
```

Or download a build for your platform from the [releases page](https://github.com/eulercodes/RustonicScanner/releases) once the first release is published.

## Use

```sh
# Scan the default plugin folders and write the database
rustonic-scanner scan

# Also scan a folder of your own (repeat --path for more)
rustonic-scanner scan --path "D:\Plugins"

# Scan only your own folders
rustonic-scanner scan --no-default-paths --path ~/my-plugins

# Show what was found
rustonic-scanner list

# Show where the scanner looks by default
rustonic-scanner paths
```

Progress goes to standard error. Add `--json` to print the database on standard output, for scripts.

A scan looks like this:

```
ok                   vst3  Example EQ (cached)
ok                   clap  Example Synth
timed out            vst3  Stuck Reverb
load failed          vst3  Needs Another Runtime

Found 4 plugins: 2 ready to use, 2 that could not be loaded.
Database written to /home/you/.local/share/rustonic/plugins.json
```

| Option | Meaning |
| --- | --- |
| `-p, --path <DIR>` | Extra folder to scan. Repeat for more than one. |
| `--no-default-paths` | Skip the standard plugin folders. |
| `-o, --out <FILE>` | Write the database here instead of the default place. |
| `--timeout <SECONDS>` | How long each plugin gets before it is stopped. Default 10. |
| `--no-cache` | Probe every plugin again. |
| `--json` | Print the database as JSON on standard output. |

### Where things are

| | Windows | macOS | Linux |
| --- | --- | --- | --- |
| VST3 | `%COMMONPROGRAMFILES%\VST3`, `%LOCALAPPDATA%\Programs\Common\VST3` | `/Library/Audio/Plug-Ins/VST3`, `~/Library/Audio/Plug-Ins/VST3` | `~/.vst3`, `/usr/lib/vst3`, `/usr/local/lib/vst3` |
| CLAP | same, under `CLAP` | same, under `CLAP` | `~/.clap`, `/usr/lib/clap`, `/usr/local/lib/clap` |
| Database | `%APPDATA%\Rustonic\plugins.json` | `~/Library/Application Support/Rustonic/plugins.json` | `$XDG_DATA_HOME/rustonic/plugins.json` |

## Use as a library

```toml
[dependencies]
rustonic-scanner = { git = "https://github.com/eulercodes/RustonicScanner" }
```

```rust
use rustonic_scanner::{database, paths};

let db = database::load(&paths::default_database_path())?;
for plugin in db.plugins.iter().filter(|p| p.status == rustonic_scanner::Status::Ok) {
    println!("{} ({})", plugin.name, plugin.format.as_str());
}
```

The database format is described in [docs/database-format.md](docs/database-format.md).

## What it does not do

- **Convert plugins.** A Windows `.dll` contains Windows machine code. It cannot be turned into a Linux or macOS plugin, so each platform scans for its own.
- **Support VST2.** The VST2 SDK is no longer licensed by Steinberg. Plain `.dll` files in your VST folder are ignored.
- **Act as a security sandbox.** The child process protects against crashes and hangs. A malicious plugin still runs with your permissions when it loads, so scan only plugins you trust.

How the scanner works is explained in [docs/how-it-works.md](docs/how-it-works.md).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md). Plugin compatibility reports are especially useful: if a plugin is scanned wrongly, open an issue with its name, vendor, format and platform.

## License

MIT. See [LICENSE](LICENSE). Copyright 2026 Ehsan Asgharzadeh.

# Contributing to Rustonic Scanner

Thanks for helping. This is a small project, so changes can move quickly.

## Set up

1. Install [Rust](https://rustup.rs) 1.80 or newer.
2. Fork and clone the repository.
3. Run `cargo test` to check that everything passes before you start.

## Before you open a pull request

CI runs these on Windows, Linux and macOS:

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

## Guidelines

- **The calling process never loads plugins.** Anything that loads a plugin library must run in the child process through `probe`. Do not add code that calls `libloading` from `scan` or the CLI.
- **Failures are results.** A crash, a hang or a broken bundle becomes a `Status` in the database. Do not abort the scan.
- **Keep the database format stable.** Changing it needs a new `SCHEMA_VERSION` and a note in `docs/database-format.md`. Rustonic reads this file.
- **Add tests.** `tests/discover.rs` shows how to build a fake bundle in a temporary folder.
- **Update `CHANGELOG.md`** under "Unreleased".

## Reporting plugin problems

Open an issue with the plugin name, vendor, version, format, your operating system and CPU, and the output of `rustonic-scanner scan --no-cache`. Do not attach commercial plugin files.

## Licensing

By contributing you agree that your work is released under the [MIT License](LICENSE).

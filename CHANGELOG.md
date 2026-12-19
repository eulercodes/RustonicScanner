# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-20

### Added

- Discovery of VST3 and CLAP plugins in the default folders of Windows, macOS and Linux, and in folders you add.
- Resolution of VST3 bundle folders to the library inside.
- Probing of each plugin in a child process with a time limit; crashes and timeouts are reported as results.
- Names, vendors, versions and categories from `moduleinfo.json`.
- Plugin database (`plugins.json`, schema 1) with caching of unchanged plugins.
- Commands `scan`, `list` and `paths`.
- Branding, documentation, issue and pull request templates, and CI on three platforms.

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Fixed

## [0.2.0] - 2025-06-02

### Added

- `-s` / `--sort` flag: sort directory contents by size (largest first), with recursive directory size computation

## [0.1.0] - 2025-05-30

### Added

- Initial release: gitignore-aware directory tree viewer
- Three output formats: tree (ASCII), json, mermaid
- File sizes shown in tree mode
- .gitignore awareness via the ignore crate
- Single binary with no runtime dependencies
- -f paths flat TSV output format for comparison with sidecomp
- Explicit _tool format marker in JSON output for automatic format detection

### Fixed

- Tree formatter no longer skips the first child of subdirectories

### Infrastructure

- MIT LICENSE
- GitHub Actions CI (cargo test on push/PR to main)

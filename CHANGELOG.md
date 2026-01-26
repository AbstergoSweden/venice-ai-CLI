# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Slash command autocomplete with tab completion in REPL
- Expanded SECURITY.md with response timeline and disclosure policy

### Fixed

- Clippy warning for unit struct default construction
- SQLite schema migration from v1 to v4

## [0.1.0] - 2026-01-25

### Added

- Initial release
- Chat completions with streaming support
- Tool calling (calc, time_now, http_get)
- Interactive REPL with slash commands
- Local SQLite caching for conversations and models
- Model and character sync with TTL-based refresh
- Configurable tool policy and allowlist

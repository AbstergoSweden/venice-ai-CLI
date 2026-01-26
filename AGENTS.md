# Repository Guidelines

## Project Structure & Module Organization

- `src/` houses the CLI: `main.rs` entrypoint, `cli.rs` argument parsing (clap), `api/` HTTP models and client, `cache/` SQLite-backed persistence (rusqlite), `tools/` built-in tool handlers, `repl.rs` interactive loop, `slash.rs` slash command routing, `history.rs` for conversation history I/O, `settings.rs` for boolean settings, and `stats.rs` for usage/latency reporting. Config loading lives in `config.rs`.
- `tests/` contains integration coverage (`smoke.rs`, `stream_tool_loop.rs`, `non_stream_tool_loop.rs`, `repl_flows.rs`, `config_flows.rs`, `history_flows.rs`); favor end-to-end CLI invocations here.
- `docs/` stores API provenance and update notes; `docs/upstream/swagger.yaml` is the upstream source of truth.
- `scripts/` hosts utilities like `update_openapi.sh` and `generate_cargo_lock.sh`; prefer these over hand-rolled commands.

## Build, Test, and Development Commands

- `cargo build --release` — produce the optimized binary at `target/release/venice`.
- `cargo run -- --help` — quick sanity check of argument parsing.
- `cargo fmt` — format with repo `rustfmt.toml`; required before PRs.
- `cargo clippy -- -D warnings` — CI parity lint gate.
- `cargo test` — run unit + integration suites; use `cargo test smoke` to iterate on the CLI happy-path test.
- `cargo build --locked` — verify lockfile and build deterministically (CI parity).
- `scripts/update_openapi.sh` — refresh Swagger + generated docs when upstream API changes.

## Coding Style & Naming Conventions

- Rust 2021 with `rustfmt` enforced; 4-space indent, stable defaults from `rustfmt.toml`.
- Use `snake_case` for modules/functions/vars, `PascalCase` for types, `SCREAMING_SNAKE_CASE` for constants and env keys.
- Prefer `anyhow::Result` at binary boundaries; introduce focused error types with `thiserror` in library-style modules.
- Keep functions small and favor explicit structs over ad-hoc maps for request/response bodies.

## Testing Guidelines

- Place new integration scenarios under `tests/`; name them after the behavior (`*_smoke`, `*_error`, etc.).
- For HTTP-facing code, mock via `wiremock`; for CLI execution, wrap with `assert_cmd` and isolate filesystem writes using `tempfile`.
- Add regression tests when fixing bugs; keep fixtures minimal and deterministic.

## Commit & Pull Request Guidelines

- Commits: present tense, <72 chars summary; body for rationale and trade-offs. Group logical changes; avoid "WIP" in main history.
- Before opening a PR: run `cargo fmt && cargo clippy -- -D warnings && cargo test`.
- PRs should include a concise description, linked issue (if any), test evidence (command output), and notes on config/env changes. Screenshots are optional for CLI UX tweaks.

## Security & Configuration Tips

- Never commit secrets. Supply `VENICE_API_KEY` via env var (preferred) or `~/.config/venice-cli/config.toml`; the SQLite cache lives in `~/.local/share/venice-cli/cache.db` and should stay local.
- External command execution is off by default; keep tool allowlists tight (including `http_get`) and document new tool capabilities in `docs/SECURITY.md`.

## Release & Distribution

- Tag releases as `vX.Y.Z` to trigger `.github/workflows/release.yml`.
- Release assets are named like `venice-v0.1.0-aarch64-apple-darwin.tar.gz` (macOS/Linux) and `venice-v0.1.0-x86_64-pc-windows-msvc.zip` (Windows), with matching `.sha256` files.
- Installer script lives at `scripts/install.sh` and expects GitHub Releases assets + checksums.
- Homebrew formula source lives at `packaging/homebrew/venice.rb`; tap instructions are in `docs/HOMEBREW_TAP.md`.

## Architecture Notes

- Async runtime: Tokio; HTTP: reqwest with rustls; persistence: rusqlite; terminal UX: crossterm + rustyline.
- The CLI caches model listings and conversations to reduce API calls; update cache logic alongside any schema or API shape changes.

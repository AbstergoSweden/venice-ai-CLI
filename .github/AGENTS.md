# AGENTS.md — Venice CLI (Rust)

This repository is designed to be **agent-friendly**: an AI agent (or human) should be able to pick it up, make changes safely, and ship releases without guesswork.

## 0) Project purpose (one paragraph)

`venice` is an interactive Rust CLI + REPL for the Venice.ai API: chat, models, characters, and OpenAI-style tool calls. It supports **model auto-sync**, **local chat caching**, and **slash commands** for fast workflows.

---

## 1) Non-negotiables

### Security & safety
- **Never commit secrets.** No API keys, tokens, session cookies, or private URLs in git history.
- Read API keys from environment variables (preferred), optionally from OS keychain (if implemented), but **not** from plaintext config by default.
- Tools must be **safe-by-default**:
  - Destructive tools (shell exec, file delete, arbitrary network) must be **opt-in** and gated by explicit user consent.
  - Any “exec” tool must be behind a config flag and require a confirmation step.
- Preserve privacy: keep chat logs local; do not upload user content anywhere except Venice.ai endpoints explicitly invoked by the user.

### Reproducibility
- Changes must be testable with:
  - `cargo fmt --all`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo test --all-features`
- CI must remain green on Linux/macOS/Windows.

### Compatibility
- Target stable Rust (MSRV pinned in `Cargo.toml` or documented in README).
- Keep OpenAI-compatible request/response structures aligned with Venice.ai OpenAPI spec where applicable.

---

## 2) Repo map (expected layout)

Typical layout is described in the repository root `AGENTS.md`. Refer there for the current source, docs, and scripting directories before adding or moving files.

---

## 3) Tool-calls: agent guidelines

### What “tool calling” means here
Venice chat completion responses may include **tool calls** (functions) in OpenAI format. The CLI may:
1. Send a request with `tools: [...]`
2. Receive a response containing tool calls
3. Execute tools locally (safe subset)
4. Send tool outputs back as `role=tool` messages

### Requirements for any new tool
- Tools must have:
  - A stable **name**
  - A clear **JSON schema** for args
  - Deterministic output format
  - Unit tests for arg parsing and output
- Tool outputs must include:
  - `ok: true|false`
  - `result` or `error` (string)
  - Optional `meta` (timing, cache hits, etc.)

### Security gates
- Network tools (HTTP GET) must:
  - Default to allowlist or require explicit URL confirmation in interactive mode
  - Enforce reasonable timeouts
  - Limit response size
- Exec tools (if present) must:
  - Be disabled by default
  - Require `--enable-exec-tools` and an interactive confirmation
  - Be clearly labeled in help output and docs

---

## 4) Models auto-sync (“official channel”)

### Goal
The CLI should keep a fresh model list by periodically calling:
- `GET /models` (and optionally `/models/traits`)

### Behavior requirements
- Cache models locally (SQLite or JSON cache).
- Respect a TTL (e.g., 6–24 hours) and provide:
  - `venice models refresh` (force refresh)
  - `venice models list` (cached if fresh; refresh if stale)
- Diff updates:
  - Show added/removed/changed models (ids + key traits)
- **Never** fail the whole app if sync fails:
  - If refresh fails, fall back to last known cache and warn.

### Testing guidance
- Use mocked HTTP responses to test:
  - TTL behavior
  - Diff output formatting
  - Graceful failure modes

---

## 5) Chat caching

### Requirements
- Store:
  - conversations
  - messages (role, content, tool calls, timestamps)
  - model + parameters (temperature, top_p, etc.)
  - character slug (if used)
- Provide:
  - `venice chat --resume <id>`
  - `venice history list`
  - `venice history show <id>`
  - `venice history export <id> --format json|md`

### Privacy defaults
- Store locally under OS-appropriate directory:
  - macOS: `~/Library/Application Support/...`
  - Linux: `$XDG_DATA_HOME/...` or `~/.local/share/...`
  - Windows: `%APPDATA%\...`
- Provide `--no-store` flag for ephemeral sessions.

---

## 6) Slash commands (REPL)

Agents adding slash commands should follow this pattern:
- Parse `/<cmd> [args...]`
- Validate arguments
- Apply config/state change or run a subcommand
- Print a single, clear result line + optional details

### Required built-ins
- `/help`
- `/settings` (print current config)
- `/system_prompt <text>` (set for current session; persist only if user requests)
- `/character <slug|none>` (loads/sets character slug; validate via API or cache)
- `/models [list|refresh]`
- `/init` (guided setup; never prints secrets)

---

## 7) API client rules

- Use `reqwest` with:
  - strict timeouts
  - user agent string including version
- Consistent error model:
  - HTTP status + body snippet (redacted) + request id (if provided)
- Streaming:
  - Keep a non-stream fallback path
  - Ensure Ctrl-C cancels cleanly
- Multipart endpoints:
  - Support audio transcription / image edit when present in API spec
  - Validate file existence and size before upload

---

## 8) Code standards

- Prefer small modules over god-files.
- Error handling:
  - Use `thiserror` for structured errors
  - Avoid `anyhow` at library boundaries; okay in binaries
- Logging:
  - Use `tracing` + `tracing-subscriber`
  - Never log request bodies by default (PII risk)
- Configuration:
  - Use `serde` + `toml` or `json`
  - Provide `venice config` commands for safe edits

---

## 9) How an agent should work on tasks

### Before changes
1. Identify the user-visible behavior to modify.
2. Locate the owning crate/module.
3. Add/adjust tests first when feasible (or in the same PR).

### After changes (must pass)
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`

### PR checklist (agent-owned)
- [ ] Docs updated (README + command help if needed)
- [ ] Tests added/updated
- [ ] CI remains green
- [ ] No secrets or PII introduced
- [ ] Release notes updated (CHANGELOG)

---

## 10) Release procedure

- Versioning: SemVer.
- Tag format: `vX.Y.Z`
- Ensure:
  - CHANGELOG updated
  - `cargo publish` only if crates are intended public
  - GitHub Release workflow generates binaries for major targets
  - Release assets are named like `venice-v0.1.0-aarch64-apple-darwin.tar.gz` (macOS/Linux) or `venice-v0.1.0-x86_64-pc-windows-msvc.zip` (Windows) with matching `.sha256`

---

## 11) Maintenance: OpenAPI/spec updates

If the upstream spec changes:
1. Update vendored spec in `docs/upstream/`
2. Regenerate types (if using codegen) OR update structs manually
3. Add regression tests for breaking changes
4. Keep backward compatibility where practical

---

## 12) Contact / ownership

Primary owner: **AbstergoSweden**

(If additional maintainers exist, list them here.)

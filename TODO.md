# TODO (Full codebase scan — 2026-01-25)

This list consolidates correctness, security, UX, docs, and maintenance gaps found across the repo. Items are grouped by severity.

## P0 — Security / correctness (must fix)

- [x] Remove the real API key from `.env`, rotate the key, and ensure the file remains untracked (gitleaks should stay green). (`.env`, `.gitignore`)
- [x] Add hard timeouts to all HTTP calls (client-wide and `http_get`) to prevent hangs. (`src/api/mod.rs`, `src/tools/builtin.rs`)
- [x] Harden `http_get` allowlist matching: parse allowlist entries as URLs/hosts, normalize case, block userinfo/prefix tricks (e.g., `https://good.com.evil`), and consider blocking IP literals/private ranges even when allowlisted. (`src/tools/builtin.rs`)
- [x] When a tool handler fails, return a tool error message (`ok:false`, error string) instead of aborting the entire chat loop. (`src/api/chat.rs`, `src/tools/mod.rs`)
- [ ] Enforce conversation integrity: enable `PRAGMA foreign_keys = ON`, and handle resume IDs that don’t exist (error or create explicitly). (`src/cache/sqlite.rs`, `src/api/chat.rs`)

## P1 — Reliability / behavior gaps

- [ ] Allow partial overrides for `VENICE_CONFIG_DIR` / `VENICE_DATA_DIR` (currently requires both). (`src/config.rs`)
- [ ] On `models_refresh` failure, fall back to cached data with a warning instead of failing the command. (`src/api/models.rs`)
- [ ] Add character cache TTL (or document why it’s always live) and add a cached fallback path. (`src/api/characters.rs`, `src/cache/sqlite.rs`)
- [ ] URL-encode character slugs in `characters_get`. (`src/api/characters.rs`)
- [ ] Handle `{data:[...]}` for `/characters` the same way as models. (`src/api/characters.rs`)
- [ ] Use build/version metadata in the User-Agent (e.g., from `env!("CARGO_PKG_VERSION")`). (`src/api/mod.rs`)
- [ ] Normalize/validate tool specs loaded from file: accept OpenAI-style `{"tools":[...]}` and dedupe duplicates within the file. (`src/tools/mod.rs`)

## P2 — UX / feature parity with AGENTS.md

- [ ] Clarify `--fresh` REPL semantics (docs + behavior) and add a regression test. (`src/repl.rs`, `README.md`, `tests/`)
- [ ] Implement `/help` and a `venice tools list` command (built-ins + loaded tools). (`src/slash.rs`, `src/repl.rs`, `src/cli.rs`)
- [ ] Add history commands: `venice history list|show|export` and a `/history` slash command. (`src/cli.rs`, `src/repl.rs`, `src/cache/sqlite.rs`)
- [ ] Add `venice chat --resume <id>` alias to `--convo` for discoverability. (`src/cli.rs`, `README.md`)
- [ ] Store model + parameters + character slug alongside cached messages (per AGENTS.md). (`src/cache/sqlite.rs`, `src/api/chat.rs`)
- [ ] Add a `venice config` command to safely edit/view config. (`src/cli.rs`, `src/config.rs`, `README.md`)
- [ ] Make `/system_prompt` session-scoped by default; require explicit save. (`src/repl.rs`, `src/slash.rs`, `README.md`)

## P3 — Quality / maintainability

- [ ] Provide structured tool errors (policy vs handler) and include optional `meta` fields in tool results. (`src/tools/mod.rs`, `src/tools/builtin.rs`)
- [ ] Support unary minus, division-by-zero handling, and clear error messages in `calc` (or document limitations). (`src/tools/builtin.rs`, `docs/SECURITY.md`)
- [ ] Add retry/backoff (or at least clear error context + request ID) for API calls. (`src/api/mod.rs`, `src/api/chat.rs`, `src/api/models.rs`, `src/api/characters.rs`)
- [ ] Add `models/traits` sync to support compatibility mapping. (`src/api/models.rs`, `src/cache/sqlite.rs`)
- [ ] Add a dedicated tool execution timeout and a max output size limit per tool call. (`src/tools/builtin.rs`, `src/api/chat.rs`)

## Docs / repo hygiene

- [ ] Update README to mention `http_get` exists but is disabled by default unless allowlisted. (`README.md`)
- [ ] Document `VENICE_CONFIG_DIR` and `VENICE_DATA_DIR` overrides. (`README.md`, `CONTRIBUTING.md`)
- [ ] Clean up `venice api source of truth.md` (dedupe links, add headings). (`venice api source of truth.md`)
- [ ] Add a short note about gitleaks usage and `.gitleaksignore` scope. (`SECURITY.md` or `docs/SECURITY.md`)

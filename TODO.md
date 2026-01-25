# TODO (Repo scan — 2026-01-25)

This list reflects a fresh scan for bugs, pitfalls, and improvements across the current codebase.

## P0 — Security / correctness

- [ ] Keep `.env` untracked and free of real secrets; ensure it only contains safe example values. (`.env`, `.gitignore`)

## P1 — Reliability / behavior

- [ ] Reuse a shared reqwest client for `http_get` so headers, proxy settings, TLS config, and timeouts are consistent with the main client. (`src/tools/builtin.rs`, `src/api/mod.rs`)
- [x] Support allowlist entries with host + port without a scheme (or clearly document that scheme is required for port/path matching). (`src/tools/builtin.rs`, `docs/SECURITY.md`)
- [ ] Make tool-loop limits configurable (timeout/loops/result cap) and expose them via config and help text. (`src/api/chat.rs`, `src/config.rs`, `src/cli.rs`, `README.md`)
- [ ] Replace schema drift fixes with explicit schema versioning and migrations. (`src/cache/sqlite.rs`)
- [x] Stabilize wiremock tests in restricted environments (skip when port binding is disallowed). (`tests/non_stream_tool_loop.rs`, `tests/stream_tool_loop.rs`)

## P2 — UX / documentation

- [ ] Document tool-loop limits once they are configurable. (`README.md`)

## P3 — Quality / maintainability

- [ ] Enrich tool error responses with structured fields (policy vs handler) and include optional metadata. (`src/tools/mod.rs`, `src/tools/builtin.rs`, `src/api/chat.rs`)
- [ ] Improve `calc` with unary minus support, divide-by-zero handling, and clearer errors. (`src/tools/builtin.rs`)
- [ ] Add retry/backoff with request ID context for API failures. (`src/api/mod.rs`, `src/api/chat.rs`, `src/api/models.rs`, `src/api/characters.rs`)
- [ ] Add tool-loop edge-case tests for max loop limit and error propagation. (`tests/non_stream_tool_loop.rs`, `tests/stream_tool_loop.rs`)

# TODO (Repo scan — 2026-01-25)

This list reflects a fresh scan for bugs, pitfalls, and improvements across the current codebase.

## P0 — Security / correctness

- [x] Keep `.env` untracked and free of real secrets; ensure it only contains safe example values. (`.env`, `.gitignore`)

## P1 — Reliability / behavior

- [x] Reuse shared reqwest client configuration for `http_get` so headers, proxy settings, TLS config, and timeouts match the main client. (`src/tools/builtin.rs`, `src/api/mod.rs`)
- [x] Support allowlist entries with host + port without a scheme (or clearly document that scheme is required for port/path matching). (`src/tools/builtin.rs`, `docs/SECURITY.md`)
- [x] Make tool-loop limits configurable (timeout/loops/result cap) and expose them via config and help text. (`src/api/chat.rs`, `src/config.rs`, `src/cli.rs`, `README.md`)
- [x] Replace schema drift fixes with explicit schema versioning and migrations. (`src/cache/sqlite.rs`)
- [x] Stabilize wiremock tests in restricted environments (skip when port binding is disallowed). (`tests/non_stream_tool_loop.rs`, `tests/stream_tool_loop.rs`)

## P2 — UX / documentation

- [x] Document tool-loop limits once they are configurable. (`README.md`)

## P3 — Quality / maintainability

- [x] Enrich tool error responses with structured fields (policy vs handler) and include optional metadata. (`src/tools/mod.rs`, `src/tools/builtin.rs`, `src/api/chat.rs`)
- [x] Improve `calc` with unary minus support, divide-by-zero handling, and clearer errors. (`src/tools/builtin.rs`)
- [x] Add retry/backoff with request ID context for API failures. (`src/api/mod.rs`, `src/api/chat.rs`, `src/api/models.rs`, `src/api/characters.rs`)
- [x] Add tool-loop edge-case tests for max loop limit and error propagation. (`tests/non_stream_tool_loop.rs`, `tests/stream_tool_loop.rs`)

## P4 — Cleanup

- [x] Replace deprecated `assert_cmd::cargo::CommandCargoExt::cargo_bin` usage in tests. (`tests/tool_loop_edge_cases.rs`)

---

## Future Improvements

- [x] Add `tracing` crate for structured logging and observability
- [x] Consider adding `--verbose` flag for debug output

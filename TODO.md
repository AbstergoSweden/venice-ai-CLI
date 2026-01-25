# TODO (Updated)

## High priority

- [x] Add tool allowlist tests for `http_get` (blocked by default, allowed when configured). (Found and fixed security bug in wildcard matching)
- [x] Add integration tests for cache + slash command flows (history reuse, `/tools on|off`, `/character use`). (Added `tests/repl_flows.rs` and env var support for config paths)
- [x] Deduplicate tool specs when merging `--tools` JSON with built-ins (`src/tools/mod.rs`). (Implemented `merge_specs` with override logic and added tests)

## Medium priority

- [x] Validate `/character use` input (empty slug) and provide friendlier errors.
- Clarify `--fresh` REPL semantics (docs + behavior) and add a regression test.
- Add cache staleness policy for characters (TTL + refresh) or document why it’s always live.

## Enhancements

- Add commands to list/resume cached conversations (discoverability + UX).
- Add `tools` command to list built-ins and configured tool registry sources.
- Add structured error types for tool execution (policy vs handler errors).

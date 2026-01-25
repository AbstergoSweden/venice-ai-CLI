# TODO (Full codebase scan — 2026-01-25)

This list consolidates bugs, pitfalls, and improvements discovered across src/, tests/, docs/, and repo root. Items are grouped by severity and scoped to concrete files.

## P0 — Security / correctness

- [x] Block DNS-rebinding SSRF in http_get by resolving hostnames and rejecting private, loopback, link-local, and unique-local IPs after resolution. (`src/tools/builtin.rs`)
- [x] Enforce allowlist checks across redirects for http_get (disable redirects or validate each hop). (`src/tools/builtin.rs`)
- [x] Add a tool execution timeout and output-size cap at the tool-loop layer, not only inside individual tools. (`src/api/chat.rs`, `src/tools/builtin.rs`)
- [ ] Keep `.env` untracked and free of real secrets; preserve only a safe example value. (`.env`, `.gitignore`)

## P1 — Reliability / behavior

- [ ] Reuse a shared reqwest client for http_get with consistent headers, proxy behavior, connect timeout, and TLS settings. (`src/tools/builtin.rs`, `src/api/mod.rs`)
- [ ] Support allowlist entries that include host plus port without a scheme, or document that a scheme is required for port and path matching. (`src/tools/builtin.rs`, `docs/SECURITY.md`)
- [ ] Make the tool loop limit configurable and visible in config and help output. (`src/api/chat.rs`, `src/config.rs`, `src/cli.rs`, `README.md`)
- [x] Extend `venice config set` and `venice config clear` to cover remaining config keys: api_key, include_venice_system_prompt, parallel_tool_calls, and tool_policy.allowed_exec list parsing. (`src/cli.rs`, `src/config.rs`, `README.md`)
- [x] Add tests for history list/show/export behavior. (`tests/`)
- [x] Add tests for config set/clear behavior. (`tests/`)
- [x] Add tests for ToolRegistry file parsing for both array and object-with-tools forms. (`src/tools/mod.rs`, `tests/`)
- [ ] Replace schema drift fixes with explicit schema versioning and migrations. (`src/cache/sqlite.rs`)

## P2 — UX / documentation

- [x] Document http_get and tool allowlist behavior, including how to enable allow_exec_tools and configure allowed_exec. (`README.md`, `docs/SECURITY.md`)
- [x] Document VENICE_CONFIG_DIR and VENICE_DATA_DIR overrides and how they interact. (`README.md`, `CONTRIBUTING.md`)
- [x] Document models_ttl_hours and characters_ttl_hours config keys. (`README.md`)
- [x] Add a config keys section listing supported keys and value types for `venice config set`. (`README.md`)
- [x] Expand history and tools docs with concrete examples that avoid placeholder tokens. (`README.md`)
- [x] Clean up `venice api source of truth.md` with headings and de-duplicated links. (`venice api source of truth.md`)
- [x] Add a short note about gitleaks and `.gitleaksignore` scope. (`SECURITY.md` or `docs/SECURITY.md`)
- [x] Align contact info across README, SECURITY, and docs to use 2-craze-headmen@icloud.com and Faye Hakansdotter. (`README.md`, `SECURITY.md`, `docs/SECURITY.md`)

## P3 — Quality / maintainability

- [ ] Enrich tool error responses with structured fields and distinguish policy errors from handler errors. (`src/tools/mod.rs`, `src/tools/builtin.rs`, `src/api/chat.rs`)
- [ ] Improve calc with unary minus support, divide-by-zero handling, and clearer error messages. (`src/tools/builtin.rs`)
- [ ] Add retry and backoff with request ID context for API failures. (`src/api/mod.rs`, `src/api/chat.rs`, `src/api/models.rs`, `src/api/characters.rs`)
- [ ] Add a consistent JSON size cap for tool outputs returned to the model. (`src/api/chat.rs`)
- [ ] Add models traits sync for compatibility mapping if required by Venice. (`src/api/models.rs`, `src/cache/sqlite.rs`)
- [ ] Add tool-loop edge-case tests for max loop limit and error propagation. (`tests/non_stream_tool_loop.rs`, `tests/stream_tool_loop.rs`)

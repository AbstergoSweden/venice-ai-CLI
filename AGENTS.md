# Venice AI CLI - Agent Guide

This document provides essential information for AI coding agents working on the Venice AI CLI project. It covers the project architecture, development workflows, and coding conventions.

## Project Overview

**Venice AI CLI** is a privacy-first, Rust-based command-line interface for [Venice.ai](https://venice.ai) — an OpenAI-compatible AI chat API with Venice-specific features. The project includes:

- **CLI Application** (`src/`): A terminal-based chat client with REPL, tool calling, and local caching
- **Desktop Application** (`src-tauri/` + `ui/`): A Tauri-based desktop wrapper around the CLI core
- **Library Crate** (`src/lib.rs`): Reusable Rust library exposing all modules

### Key Features

- **Streaming chat completions** with Venice.ai API
- **Tool/function calling** with built-in safe tools (`calc`, `time_now`, `http_get`)
- **Interactive REPL** with slash commands (`/init`, `/settings`, `/tools`, etc.)
- **Local SQLite caching** for conversations, models, and characters
- **Character support** for Venice-specific personas
- **Cross-platform** releases for macOS (arm64/x86), Linux (arm64/x86), and Windows

## Technology Stack

| Component | Technology |
|-----------|------------|
| CLI Core | Rust 2021 Edition |
| Async Runtime | Tokio |
| HTTP Client | reqwest with rustls |
| CLI Parsing | clap v4 (derive macro) |
| Database | SQLite via rusqlite |
| Terminal UX | crossterm + rustyline |
| Error Handling | anyhow + thiserror |
| Desktop Framework | Tauri v2 |
| UI Frontend | React 19 + TypeScript + Vite |
| UI Styling | Tailwind CSS |

## Project Structure

```
venice-ai-CLI/
├── Cargo.toml              # Main Rust package manifest
├── package.json            # Root npm scripts for combined operations
├── rustfmt.toml            # Rust formatter configuration
├── deny.toml               # cargo-deny license/security policy
├── src/
│   ├── bin/venice.rs       # Binary entry point
│   ├── lib.rs              # Library exports (all public modules)
│   ├── cli.rs              # CLI argument parsing and command routing
│   ├── repl.rs             # Interactive REPL implementation
│   ├── repl_helper.rs      # rustyline helper for syntax highlighting
│   ├── slash.rs            # Slash command parsing (/init, /help, etc.)
│   ├── config.rs           # Configuration file management
│   ├── settings.rs         # Boolean settings storage (JSON)
│   ├── history.rs          # Conversation history I/O
│   ├── stats.rs            # Usage and latency tracking
│   ├── api/                # Venice API client
│   │   ├── mod.rs          # VeniceClient with retry logic
│   │   ├── chat.rs         # Chat completions, streaming, tool calls
│   │   ├── models.rs       # Model listing and caching
│   │   └── characters.rs   # Character listing
│   ├── cache/              # SQLite persistence
│   │   ├── mod.rs          # Public exports
│   │   └── sqlite.rs       # Database schema and operations
│   └── tools/              # Tool calling system
│       ├── mod.rs          # ToolRegistry and execution
│       └── builtin.rs      # Built-in tool handlers
├── src-tauri/              # Tauri desktop application
│   ├── Cargo.toml          # Tauri package manifest
│   ├── tauri.conf.json     # Tauri configuration
│   └── src/
├── ui/                     # React frontend for desktop app
│   ├── package.json        # UI dependencies
│   ├── vite.config.ts      # Vite build configuration
│   ├── tailwind.config.js  # Tailwind CSS configuration
│   └── src/                # React components
├── tests/                  # Integration tests
│   ├── smoke.rs            # Basic CLI smoke tests
│   ├── repl_flows.rs       # REPL interaction tests
│   ├── config_flows.rs     # Configuration command tests
│   ├── history_flows.rs    # History command tests
│   ├── stream_tool_loop.rs # Streaming + tool loop tests
│   ├── non_stream_tool_loop.rs
│   └── tool_loop_edge_cases.rs
├── scripts/                # Build and maintenance scripts
│   ├── install.sh          # Install script for macOS/Linux
│   ├── update_openapi.sh   # Refresh API docs from upstream
│   └── generate_cargo_lock.sh
├── docs/                   # Documentation
│   ├── ARCHITECTURE.md     # High-level architecture notes
│   ├── UPSTREAM.md         # API provenance and update commands
│   ├── HOMEBREW_TAP.md     # Homebrew formula instructions
│   └── upstream/swagger.yaml
└── packaging/              # Distribution packaging
    └── homebrew/
```

## Build and Development Commands

### Rust CLI

```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Run with arguments
cargo run -- --help
cargo run -- repl

# Verify lockfile determinism
cargo build --locked
```

### Code Quality

```bash
# Format (required before PRs)
cargo fmt

# Lint (zero warnings policy)
cargo clippy --all-targets --all-features -- -D warnings

# Security and license audit
cargo deny check
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test smoke
cargo test config_flows

# Run with output visible
cargo test -- --nocapture
```

### Desktop App (Tauri)

```bash
# Install Tauri CLI
cargo install tauri-cli

# Development mode (starts Vite dev server + Tauri)
npm run dev
# or
cargo tauri dev

# Build desktop app for distribution
npm run build
# or
cargo tauri build
```

### UI (React Frontend)

```bash
cd ui/

# Install dependencies
npm ci

# Development server
npm run dev

# Build for production
npm run build

# Run linting
npm run lint

# Run tests
npm run test
```

### Combined Operations (from root)

```bash
# Run all tests (Rust + UI)
npm test

# Run all linting
npm run lint

# Full preflight check
npm run preflight  # lint + test + build
```

## Code Style Guidelines

### Rust

- **Edition**: 2021
- **Formatting**: `rustfmt` with `edition = "2021"` in `rustfmt.toml`
- **Indent**: 4 spaces
- **Naming**:
  - `snake_case` for modules, functions, variables
  - `PascalCase` for types and structs
  - `SCREAMING_SNAKE_CASE` for constants and environment variable keys
- **Error Handling**:
  - Use `anyhow::Result` at binary boundaries
  - Define focused error types with `thiserror` in library-style modules
- **Functions**: Keep small and focused; prefer explicit structs over ad-hoc maps for API bodies
- **Documentation**: Document public APIs with `///` doc comments

### TypeScript/React (UI)

- **Linting**: ESLint with TypeScript support
- **Formatting**: Follow existing patterns (no explicit formatter configured)
- **Components**: Functional components with hooks
- **Styling**: Tailwind CSS utility classes

## Testing Strategy

### Unit Tests

- Located inline in source files (e.g., `src/tools/mod.rs` has `#[cfg(test)]` module)
- Use standard Rust testing with `assert!`, `assert_eq!`

### Integration Tests

- Located in `tests/` directory
- Use `assert_cmd` for CLI execution testing
- Use `wiremock` for HTTP mocking
- Use `tempfile` for isolated filesystem operations
- Tests should be deterministic and minimal

### Test Patterns

```rust
// Example: CLI command test
use assert_cmd::Command;

#[test]
fn help_works() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.arg("--help").assert().success();
}
```

### UI Tests

- Use Vitest for unit testing React components
- Use React Testing Library for component tests

## Configuration and Environment

### API Key

Set `VENICE_API_KEY` via environment variable (recommended) or in config file.

### Config Files

- **Config**: `~/.config/venice-cli/config.toml` (or `$VENICE_CONFIG_DIR`)
- **Data/Cache**: `~/.local/share/venice-cli/cache.db` (or `$VENICE_DATA_DIR`)
- **Settings**: `settings.json` next to config file

### Key Config Options

```toml
base_url = "https://api.venice.ai/api/v1"
api_key = "your-api-key"
default_model = "venice-uncensored"
system_prompt = "..."
character_slug = "..."
include_venice_system_prompt = true
parallel_tool_calls = false
tool_loop = true
allow_exec_tools = false
allowed_exec = ["example.com", "*.trusted.com"]
max_tool_loops = 10
tool_exec_timeout_secs = 30
tool_result_max_bytes = 100000
```

## Security Considerations

### Tool Execution Policy

- **Built-in tools only** by default (`calc`, `time_now`)
- **External commands disabled** by default
- **`http_get` gated by allowlist** — blocks private/loopback/link-local IPs, no redirects
- Enable with:
  ```bash
  venice config set allow_exec_tools true
  venice config set allowed_exec "example.com,*.trusted.com"
  ```

### Secrets Management

- Never commit API keys or secrets
- Use `.env` for local development (see `.env.example`)
- Use `gitleaks` for secret scanning (configured in CI)

### Dependency Auditing

- `cargo-deny` checks for vulnerabilities and license compliance
- `deny.toml` configures allowed licenses and security advisories

## CI/CD Workflows

### Pull Request CI (`.github/workflows/ci.yml`)

Runs on: Ubuntu, macOS, Windows

1. `cargo fmt --all -- --check`
2. `cargo clippy --all-targets --all-features -- -D warnings`
3. `cargo test --all --all-features`
4. `cargo build --locked`
5. UI: `npm ci`, `npm run lint`, `npm run test`

### Desktop CI (`.github/workflows/desktop.yml`)

Runs when UI or Tauri files change:
1. UI lint and test
2. Tauri build check

### Release (`.github/workflows/release.yml`)

Triggers on version tags (`v*`):
- Builds for 5 targets (macOS arm64/x86, Linux arm64/x86, Windows x86)
- Packages as `.tar.gz` (Unix) or `.zip` (Windows)
- Generates SHA256 checksums
- Uploads to GitHub Releases

### Security Scans

- Dependency review on PRs
- Secret scanning with `gitleaks`
- Security advisories via `cargo-deny`

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create git tag: `git tag v0.1.0`
4. Push tag: `git push origin v0.1.0`
5. Release workflow builds and uploads assets
6. Update Homebrew formula if needed (see `docs/HOMEBREW_TAP.md`)

## Architecture Notes

### Async Runtime

- Tokio multi-threaded runtime
- All API calls are async with retry logic (exponential backoff)

### Caching Strategy

- SQLite database for persistence
- TTL-based cache invalidation for models/characters
- Conversations stored with UUID threading

### Tool Calling Flow

1. User message sent to API with available tool specs
2. If assistant requests tool calls:
   - Execute through `ToolRegistry`
   - Send results as tool messages
   - Continue loop (up to `max_tool_loops`)
3. Return final assistant response

### Request Retry Logic

- 3 retries with exponential backoff (1s, 2s, 4s)
- Retries on server errors (5xx) and rate limits (429)
- Retries on connect/timeout errors

## Documentation Files

| File | Purpose |
|------|---------|
| `README.md` | User-facing documentation and quick start |
| `CONTRIBUTING.md` | Contributor setup and workflow |
| `SECURITY.md` | Security policy and reporting |
| `CHANGELOG.md` | Version history |
| `docs/ARCHITECTURE.md` | High-level architecture |
| `docs/UPSTREAM.md` | API provenance and update procedures |
| `RULESET.md` | Safety and privacy best practices |
| `LEGAL.md` | Compliance and legal references |
| `MIGRATION.md` | Breaking change guidance |

## Common Tasks

### Adding a New Slash Command

1. Add command parsing in `src/slash.rs`
2. Add handler in `src/repl.rs` (in the slash command match)
3. Add tests in `tests/repl_flows.rs`

### Adding a New Built-in Tool

1. Define tool spec and handler in `src/tools/builtin.rs`
2. Register in `builtins()` function
3. Add tests for the tool
4. Document in `README.md` and `SECURITY.md`

### Updating API Models

1. Update structs in `src/api/models.rs` or `src/api/chat.rs`
2. Update cache schema in `src/cache/sqlite.rs` if needed
3. Add migration logic for schema changes
4. Run `scripts/update_openapi.sh` to refresh upstream docs

### Adding Config Options

1. Add field to `Config` struct in `src/config.rs`
2. Add validation/default in `Config::default()`
3. Update CLI commands that interact with config
4. Document in `README.md`

## Debugging Tips

### Enable Debug Output

```bash
venice --verbose repl
# or
RUST_LOG=debug cargo run -- repl
```

### View Cache Contents

```bash
sqlite3 ~/.local/share/venice-cli/cache.db ".tables"
sqlite3 ~/.local/share/venice-cli/cache.db "SELECT * FROM conversations;"
```

### Test Against Mock Server

Tests use `wiremock` for HTTP mocking. See `tests/stream_tool_loop.rs` for examples.

---

*This guide is maintained alongside the codebase. For the latest information, refer to the source files and inline documentation.*

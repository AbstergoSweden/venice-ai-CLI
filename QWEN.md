# Venice CLI (Rust) - Project Context

## Project Overview

Venice CLI is a ship-ready, privacy-first Rust-based command-line interface for the Venice.ai API. It provides functionality for chat completions (with streaming), tools/function calling, character management, and local chat caching with automatic model syncing. The CLI is designed to be OpenAI-compatible with Venice-specific features under `venice_parameters` and supports tool calls/functions.

**Key Features:**
- Automated Model Sync: Cached diffs and TTL-based refreshes
- Interactive REPL with slash commands (`/init`, `/settings`, `/tools`, etc.)
- Tool Calling: OpenAI-style tools with local execution (safe built-ins: `calc`, `time_now`, `http_get`)
- Local chat caching for conversation persistence
- Character management system
- Governance policies for acceptable use and safety

## Architecture

The project follows a modular Rust architecture with the following key components:

- `src/main.rs`: Application entry point
- `src/cli.rs`: Command-line interface definitions using Clap
- `src/config.rs`: Configuration management and settings
- `src/api/`: Venice API integration modules
  - `api/chat.rs`: Chat completion functionality
  - `api/models.rs`: Model listing and synchronization
  - `api/characters.rs`: Character management
  - `api/mod.rs`: Venice API client
- `src/cache/`: Local SQLite-based caching system
- `src/repl.rs`: Interactive REPL implementation
- `src/slash.rs`: Slash command parsing and handling
- `src/tools/`: Tool calling functionality with built-in tools
  - `tools/builtin.rs`: Built-in tools like `calc`, `time_now`, `http_get`

## Building and Running

### Prerequisites
- Rust toolchain (stable)

### Build Commands
```bash
# Build in release mode
cargo build --release

# Build in debug mode
cargo build

# Run tests
cargo test

# Run linter (warning-free required)
cargo clippy -- -D warnings

# Format code
cargo fmt
```

### Running the CLI
```bash
# After building
./target/release/venice --help

# Or run directly from source
cargo run -- --help
```

### Basic Usage
```bash
# List models (auto-caches results)
venice models list

# One-shot chat
venice chat "hello from rust"

# Start interactive REPL
venice repl
```

## Configuration

The application uses the following defaults:
- Base URL: `https://api.venice.ai/api/v1`
- Config path: `~/.config/venice-cli/config.toml`
- Cache DB: `~/.local/share/venice-cli/cache.db`

Configuration can be set via:
- Environment variable: `VENICE_API_KEY`
- Config file: `api_key` in `~/.config/venice-cli/config.toml`

## Development Conventions

### Coding Style
- Formatting: `rustfmt` is enforced
- Linting: `clippy` with no warnings allowed
- Testing: New features must include tests

### Git Workflow
- Use descriptive branch names (e.g., `feat/new-tool` or `fix/auth`)
- Follow [Conventional Commits](https://www.conventionalcommits.org/)
- Example: `feat(api): add new endpoint`

### Testing
Run the full test suite with:
```bash
cargo test
```

### Tool Calling System
The CLI implements a flexible tool calling system with:
- Built-in tools: `calc` (arithmetic), `time_now` (UTC time), `http_get` (URL fetching)
- Policy-based execution controls
- Support for custom tool definitions via JSON files
- Safe execution with allowlists and private IP blocking

### REPL Commands
The interactive REPL supports various slash commands:
- `/init`: Start a new conversation
- `/settings`: Show current settings
- `/character list|use|clear`: Manage characters
- `/models refresh`: Fetch latest models
- `/tools on|off`: Enable/disable tool loop
- `/exit`: Quit the REPL

## Security & Governance
The project includes governance policies for safety and acceptable use:
- Built-in safety mechanisms
- Tool execution policies with allowlists
- Private IP blocking for HTTP tools
- Privacy-focused design with local caching
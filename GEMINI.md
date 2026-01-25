# Venice AI CLI (Rust)

## Project Overview

**Venice AI CLI** is a privacy-first, ship-ready command-line interface for [Venice.ai](https://venice.ai), built in Rust. It provides a robust environment for interacting with Venice's OpenAI-compatible API, featuring local caching, tool calling, and an interactive REPL.

**Key Features:**
*   **Chat Completions:** Streaming support with local history management.
*   **Tool Calling:** OpenAI-style tool execution (e.g., calculator, time).
*   **Local Caching:** SQLite-based caching for conversations and model lists (`~/.local/share/venice-cli/cache.db`).
*   **Interactive REPL:** A rich slash-command interface (`/init`, `/tools`, `/history`, etc.).
*   **Model Sync:** Automatic synchronization of available models with TTL-based refreshing.
*   **Governance:** Integrated safety and policy guardrails (`RULESET.md`, `GOVERNANCE.md`).

## Building and Running

The project is built using standard Rust tooling (`cargo`).

### Prerequisites
*   Rust toolchain (stable)

### Key Commands

*   **Build (Release):**
    ```bash
    cargo build --release
    ```
*   **Run (Development):**
    ```bash
    cargo run -- <args>
    # Example: cargo run -- chat "Hello world"
    ```
*   **Run REPL:**
    ```bash
    cargo run -- repl
    ```
*   **Run Tests:**
    ```bash
    cargo test
    ```
*   **Format Code:**
    ```bash
    cargo fmt
    ```
*   **Lint Code:**
    ```bash
    cargo clippy -- -D warnings
    ```

### Scripts
The `scripts/` directory contains maintenance utilities:
*   `generate_cargo_lock.sh`: Helper to regenerate `Cargo.lock`.
*   `update_openapi.sh`: Updates the local Swagger/OpenAPI spec (`venice_api-swagger.yaml`) from the upstream source.

## Development Conventions

*   **Code Style:** Strict adherence to `rustfmt`.
*   **Linting:** `clippy` must pass with **no warnings**.
*   **Commit Messages:** Follow [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `feat(api): add new endpoint`).
*   **Dependencies:** Managed via `Cargo.toml`.
*   **Architecture:**
    *   **Entry Point:** `src/main.rs` initializes the async runtime and parses CLI arguments.
    *   **CLI Parsing:** Handled in `src/cli.rs` using `clap`.
    *   **API Interaction:** `src/api/` contains client logic and model definitions.
    *   **Caching:** `src/cache/` manages SQLite interactions.
    *   **REPL:** `src/repl.rs` and `src/slash.rs` handle the interactive loop and commands.

## Configuration

Configuration is managed via `~/.config/venice-cli/config.toml` (or env var `VENICE_API_KEY`).
*   **Base URL:** Defaults to `https://api.venice.ai/api/v1`

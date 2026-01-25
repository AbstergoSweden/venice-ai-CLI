# Contributing

## Development Setup

1. **Fork and Clone** the repository.
2. Install Rust toolchain (stable).
3. Install dependencies (handled by cargo):

    ```bash
    cargo build
    ```

4. Optional local config overrides for tests or multiple sandboxes:

    ```bash
    export VENICE_CONFIG_DIR="$HOME/.config/venice-cli-dev"
    export VENICE_DATA_DIR="$HOME/.local/share/venice-cli-dev"
    ```

## Workflow

1. **Create a Branch**: Use a descriptive name (e.g., `feat/new-tool` or `fix/auth`).
2. **Make Changes**: Follow the coding style.
3. **Verify Locally**:

    ```bash
    # Format code
    cargo fmt
    
    # Run linter (must be warning-free)
    cargo clippy -- -D warnings
    
    # Run tests
    cargo test
    ```

4. **Commit**: Use [Conventional Commits](https://www.conventionalcommits.org/).
    Example: `feat(api): add new endpoint`

## Code Style

- **Formatting**: We use `rustfmt`.
- **Linting**: We check with `clippy`. No warnings allowed.
- **Tests**: New features must have tests.

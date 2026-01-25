# Venice CLI (Rust)

![Banner](README_banner.png)

**Project name:** VENICE CLI (Rust)  
**Maintainer:** Faye Hakansdotter  
**Contact:** <2-craze-headmen@icloud.com>

A **ship-ready** Rust-based CLI for [Venice.ai](https://venice.ai).: chat completions (streaming), **tools/function calling**, characters, and **local chat caching**, with automatic model syncing.

> Venice is OpenAI-compatible, with Venice-specific features under `venice_parameters` and support for tool calls/functions.  
> The full API Swagger spec is published by Venice. See `docs/UPSTREAM.md` for update commands and provenance.

## Features

- **Automated Model Sync**: Cached diffs and TTL-based refreshes.
- **Slash Commands**: Interactive REPL with `/init`, `/settings`, `/tools` and more.
- **Tool Calling**: OpenAI-style tools with local execution (safe built-ins: `calc`, `time_now`).
- **Governance**: Policies for acceptable use and safety cooked in.

## Installation

### From Source

```bash
cargo build --release
./target/release/venice --help
```

## Configuration

Set `VENICE_API_KEY` in your environment (recommended) or set `api_key` in `~/.config/venice-cli/config.toml`.

**Defaults:**

- Base URL: `https://api.venice.ai/api/v1`
- Config path: `~/.config/venice-cli/config.toml`
- Cache DB: `~/.local/share/venice-cli/cache.db`

## Usage

### Quick Start

List models (auto-caches results):

```bash
venice models list
```

Start a one-shot chat:

```bash
venice chat "hello from rust"
```

Resume a conversation:

```bash
venice chat --resume <id> "continue"
```

Start an interactive REPL with slash commands:

```bash
venice repl
```

Start a fresh REPL session (new conversation even if history exists):

```bash
venice repl --fresh
```

### Slash Commands (REPL)

- `/init`: Start a new conversation (new cache thread)
- `/help`: Show available slash commands
- `/settings`: Show current settings
- `/system_prompt <text>`: Set system prompt for this session
- `/system_prompt save`: Persist current system prompt to config
- `/system_prompt clear`: Clear session prompt
- `/character list`: List available characters
- `/character use <slug>`: Set character
- `/models refresh`: Fetch latest models
- `/tools list`: List available tools
- `/tools on|off`: Enable/disable tool loop
- `/history list|show|export`: Inspect cached conversations
- `/exit`: Quit

### Tools

List available tool specs:

```bash
venice tools list
```

### History

List cached conversations:

```bash
venice history list
```

Show a conversation:

```bash
venice history show <id>
```

Export a conversation:

```bash
venice history export <id> --format json
```

### Config

Show config (redacted):

```bash
venice config show
```

Update config:

```bash
venice config set default_model venice-uncensored
```

Clear config keys:

```bash
venice config clear system_prompt
```

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup instructions.

```bash
# Run tests
cargo test

# Run linter
cargo clippy -- -D warnings
```

## Governance & Policies

- `AGENTS.md` — contributor and agent workflow rules.
- `RULESET.md` — safety, privacy, and operational best practices.
- `LEGAL.md` — compliance references and legal guardrails.
- `APP_TOS.md` — Venice CLI terms of service for CLI usage.
- `MIGRATION.md` — migration guidance for breaking changes.

## License

MIT — see `LICENSE`.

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
venice chat --resume 9b3e7f1a-2f5c-4b7a-9d6f-3d9e7a8c2b1f "continue"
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
- `/settings [show|list|set|path]`: Inspect or update boolean settings
- `/system_prompt Answer in short bullet points.`: Set system prompt for this session
- `/system_prompt save`: Persist current system prompt to config
- `/system_prompt clear`: Clear session prompt
- `/character list`: List available characters
- `/character use venice-mentor`: Set character
- `/model list`: List available models
- `/model use venice-uncensored`: Set default model
- `/models refresh`: Fetch latest models
- `/tools list`: List available tools
- `/tools on|off`: Enable/disable tool loop
- `/history list|show|export`: Inspect cached conversations (e.g., `/history show 9b3e7f1a-2f5c-4b7a-9d6f-3d9e7a8c2b1f`)
- `/stats`: Show token and request stats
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
venice history show 9b3e7f1a-2f5c-4b7a-9d6f-3d9e7a8c2b1f
```

Export a conversation:

```bash
venice history export 9b3e7f1a-2f5c-4b7a-9d6f-3d9e7a8c2b1f --format json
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

### Settings

Settings are stored as JSON at `settings.json` next to your config file. All settings are boolean and can be updated via CLI.

Show settings:

```bash
venice settings show
```

List settings keys:

```bash
venice settings list
```

Set a setting:

```bash
venice settings set tools.useRipgrep true
```

### Stats

Show per-model usage and latency:

```bash
venice stats
```

### Tool Policy (http_get allowlist)

`http_get` is disabled unless you explicitly enable exec tools and allowlist hosts. Allowlist entries can be bare hosts (`example.com`), wildcard subdomains (`*.trusted.com`), or full URLs to enforce scheme/port/path. Requests to private/loopback/link-local IPs are blocked, and redirects are disabled.

Tool loop limits are configurable via `max_tool_loops`, `tool_exec_timeout_secs`, and `tool_result_max_bytes`.

Enable and allowlist:

```bash
venice config set allow_exec_tools true
venice config set allowed_exec example.com,*.trusted.com,https://api.venice.ai
```

### Config Overrides

You can override the config and data directories per run. If you set only one, the other uses the default Venice CLI location.

```bash
export VENICE_CONFIG_DIR="$HOME/.config/venice-cli-dev"
export VENICE_DATA_DIR="$HOME/.local/share/venice-cli-dev"
```

### Config Keys

Supported keys for `venice config set`:

- `base_url` (string)
- `api_key` (string)
- `default_model` (string)
- `system_prompt` (string)
- `character_slug` (string)
- `include_venice_system_prompt` (bool)
- `parallel_tool_calls` (bool)
- `models_ttl_hours` (integer)
- `characters_ttl_hours` (integer)
- `tool_loop` (bool)
- `allow_exec_tools` (bool)
- `allowed_exec` (comma-separated list)
- `prompt_cache_key` (string)
- `max_tool_loops` (integer)
- `tool_exec_timeout_secs` (integer)
- `tool_result_max_bytes` (integer)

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

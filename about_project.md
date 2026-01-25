# Venice.ai CLI implementation
> Interactive REPL + slash commands, local chat cache, model auto-sync, characters support, and OpenAI-style tool calling with a safe tool-execution loop.

## What’s included

### Core features

* **Chat Completions** (`/chat/completions`) with optional **streaming** ([docs.venice.ai][1])
* **Tool calling / function calling** (OpenAI-style `tools: [{type:"function", ...}]`) with a **local tool-execution loop** (built-ins enabled by default) in both stream and non-stream modes ([docs.venice.ai][1])
* **Local caching** (SQLite): conversations, messages, cached models, cached characters
* **Auto model syncing** via `GET /models` with TTL + diffing ([docs.venice.ai][2])
* **Characters** via `GET /characters` and `GET /characters/{slug}` plus `venice_parameters.character_slug` support ([docs.venice.ai][3])
* **REPL + slash commands**: `/settings`, `/system_prompt`, `/character ...`, `/models refresh`, `/init`, etc.

### Repo “ready to ship” bits

* MIT **LICENSE**, **SECURITY.md**, **PRIVACY.md**, **CONTRIBUTING.md**, **CHANGELOG.md**, **CODEOWNERS**, governance docs
* GitHub Actions:

  * **CI** (fmt + clippy + tests) on Linux/macOS/Windows
  * **Security** (cargo-audit + cargo-deny)
  * **Dependency Review**
  * **Release** workflow on tags

### Swagger / upstream specs

Venice publishes the **official OpenAPI/Swagger YAML**; the repo includes a reproducible fetch script (`scripts/update_openapi.sh`) and provenance notes. ([docs.venice.ai][4])

## How to run

```bash
unzip venice-cli-rs.zip
cd venice-cli-rs/venice-cli-rs
export VENICE_API_KEY=...   # set in your shell
cargo build --release
./target/release/venice --help
```

REPL:

```bash
./target/release/venice repl
```

## Notes and sharp edges (explicit)

* **Streaming mode** parses SSE events and supports tool-call loops; tool-call deltas are buffered and reassembled before execution.
* Built-in tool handlers are intentionally **non-destructive** (`time_now`, `calc`, `http_get`). “Exec tools” are **off by default** (security reasons), and `http_get` is gated by an explicit allowlist.
* Most commands require `VENICE_API_KEY` to be set; only settings and cache-clear commands work without a key.

If you want, I can extend this next pass to:

* add `models/traits` syncing (Venice documents traits as the stable aliasing mechanism),
* add a `tools.json` generator + `venice tools add` command (so you can define tool schemas from CLI).

[1]: https://docs.venice.ai/api-reference/endpoint/chat/completions?utm_source=chatgpt.com "Chat Completions | Venice API Docs"
[2]: https://docs.venice.ai/api-reference/endpoint/models/list?utm_source=chatgpt.com "List Models | Venice API Docs"
[3]: https://docs.venice.ai/api-reference/endpoint/characters/list?utm_source=chatgpt.com "List Characters | Venice API Docs"
[4]: https://docs.venice.ai/api-reference/api-spec?utm_source=chatgpt.com "API Reference | Venice API Docs"

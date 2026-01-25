# Architecture

## Components

- `src/api/*` — Venice API client (reqwest)
- `src/repl.rs` + `src/slash.rs` — interactive session + slash command parsing
- `src/cache/*` — local SQLite cache (conversations, messages, models)
- `src/tools/*` — tool registry + built-in tool handlers

## Data flow (chat)

1. Build a `chat/completions` request with messages from the active conversation
2. If `tools` configured, include them in request
3. On response:
   - Print assistant content (streaming supported)
   - If tool calls returned: execute tool handlers and send tool messages, then continue loop

## Model syncing

- Uses `/models` to refresh model IDs and metadata.
- Stores raw JSON in cache for fidelity and forward-compat.

# Privacy

This CLI stores local state on your machine:
- SQLite cache with conversation transcripts (if enabled)
- Cached model metadata (from `/models`)

No telemetry is sent by this CLI.

You control deletion:
- Remove `~/.local/share/venice-cli/cache.db`
- Remove `~/.config/venice-cli/config.toml`

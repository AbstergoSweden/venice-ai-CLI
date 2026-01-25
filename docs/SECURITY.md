# Security notes

## Tool execution

This CLI supports tool calling. By default:

- Only built-in, non-destructive tools are enabled (`time_now`, `calc`, `http_get`).
- External command execution is **disabled**.

`http_get` is gated by the tool policy allowlist and will refuse to run unless explicitly enabled.

### Reporting a Vulnerability

Please report vulnerabilities to [security@venice.ai](mailto:security@venice.ai).

We will verify and acknowledge reports within 48 hours.

If you enable exec tools, use a tight allowlist and treat tool inputs as untrusted data.

Security contact: <2-craze-headmen@icloud.com> (Faye Hakansdotter).

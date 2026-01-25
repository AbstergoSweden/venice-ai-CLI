# Security notes

## Tool execution

This CLI supports tool calling. By default:

- Only built-in, non-destructive tools are enabled (`time_now`, `calc`, `http_get`).
- External command execution is **disabled**.

`http_get` is gated by the tool policy allowlist and will refuse to run unless explicitly enabled. It also blocks private/loopback/link-local IPs and does not follow redirects.

### Reporting a Vulnerability

Please report vulnerabilities to [security@venice.ai](mailto:security@venice.ai).

We will verify and acknowledge reports within 48 hours.

If you enable exec tools, use a tight allowlist and treat tool inputs as untrusted data.

Security contact: <2-craze-headmen@icloud.com> (Faye Hakansdotter).

## Secret scanning

We use gitleaks for secret scanning. The `.gitleaksignore` file is only for verified false positives and should stay small and well-justified.

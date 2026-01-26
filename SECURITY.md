# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

Only the latest release receives security updates.

## Reporting a Vulnerability

**Do NOT report security vulnerabilities through public GitHub issues.**

### Preferred Contact Methods

1. **Email**: [security@venice.ai](mailto:security@venice.ai)
2. **Backup**: <2-craze-headmen@icloud.com> (Faye Håkansdotter)

### What to Include

- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Any suggested fixes (optional)

### Response Timeline

| Action | Timeframe |
| :--- | :--- |
| Initial acknowledgment | 48 hours |
| Severity assessment | 7 days |
| Fix development | 30 days (critical), 90 days (other) |
| Public disclosure | After fix is released |

### Disclosure Policy

We follow a **90-day coordinated disclosure** policy. If a fix is not available within 90 days, we will work with the reporter to determine an appropriate disclosure timeline.

## Security Best Practices

When using Venice CLI:

1. **Protect your API key**: Never commit your API key to version control.
2. **Use environment variables**: Store sensitive configuration in environment variables.
3. **Review tool permissions**: Be cautious when enabling tool execution in the REPL.

## Tool Execution Policy

This CLI supports tool calling. By default:

- Only built-in, non-destructive tools are enabled (`time_now`, `calc`, `http_get`).
- External command execution is **disabled**.
- `http_get` is gated by the tool policy allowlist and will refuse to run unless explicitly enabled. It also blocks private/loopback/link-local IPs and does not follow redirects.

If you enable exec tools, use a tight allowlist and treat tool inputs as untrusted data.

## Security Features

- API keys are stored in user-local config files with restricted permissions
- No credentials are logged or transmitted beyond the Venice API
- `cargo-deny` is used to audit dependencies for known vulnerabilities
- Secret scanning is enabled via `gitleaks`

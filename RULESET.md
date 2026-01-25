# Rule Set & Best Practices

## 1. Safety-First Mindset

- Assume any AI response can be biased or mistaken; always validate outputs before acting.
- Never use the CLI or API to generate content that violates Venice.ai’s Acceptable Use (unlawful, defamatory, violent, or privacy-violating), U.S. export controls, or emerging AI regulations such as the EU AI Act. Document any high-risk content patterns encountered.
- Treat any request that could be harmful, coercive, or exploitative as out-of-policy and stop the run before continuing.
- Lock down secrets: CLI configuration should default to `~/.config/venice-cli/config.toml` and honor environment-only credentials (e.g., `VENICE_API_KEY`). Never hardcode tokens in scripts or logs.

## 2. CLI Stewardship

- Respect `venice --help` guidance before adding new flags; keep interfaces atomic and composable.
- Prefer explicit opt-in for destructive tooling (exec, file manipulation). Gate risky flags behind `--force` or `--confirm`.
- Log only necessary telemetry; redact personal data from human-readable logs and avoid logging full AI responses that could contain sensitive information.
- Provide clear defaults for stderr vs stdout so automation and aliasing remain predictable.

## 3. Testing & Documentation

- Tie new behavior to regression tests under `tests/` or targeted unit suites. Use `assert_cmd`, `wiremock`, and `tempfile` to keep CLI tests deterministic.
- Document commands, slash helpers, and security knobs in README, `AGENTS.md`, and relevant help text before merging.
- When adding automation (workflows, scripts), include README references and update `.github/AGENTS.md` so the new tool lives in the public map.

## 4. Incident & Harm Mitigation

- When encountering abusive or unsafe prompts/responses in the CLI, capture a sanitized bug report referencing `RULESET.md` and `LEGAL.md`, then notify maintainers.
- Maintain a safe fallback: if AI output could harm minors, propagate disallowed content, or trigger weaponization, abort the automation run and log the incident.
- Align new features with the Venice.ai Terms of Service; refusal to comply with the Acceptable Use Policy should trigger an explicit halt and review before continuing.

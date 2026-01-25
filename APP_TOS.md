# Venice CLI App Terms of Service

## 1. Acceptance
By using this Venice CLI-based app, you agree to these terms plus the [Venice.ai Terms of Service](https://venice.ai/legal/tos) (version dated 18 December 2025). We align with their Acceptable Use and compliance expectations while adding CLI-specific guidance for automation, safety, and operational transparency.

## 2. Scope
- This TOS governs the CLI binary, associated scripts, and any hosted dashboards that ship from this repository.
- We provide the tool for lightweight automation, safe tool calling, and Venice.ai-compatible chat sessions. You license reproducible builds for personal or internal organizational use only.

## 3. Access & Authentication
- Authenticate via `VENICE_API_KEY` stored outside the repo; the CLI honors standard OS config directories (`~/.config/venice-cli`). Avoid versioning secret-bearing files.
- Rate limits default to Venice.ai quotas. Respect backoff headers, inspect HTTP 429 responses, and do not retry without exponential delay.

## 4. Acceptable Use and Harm Prevention
- Do not use the CLI or automation to produce content that violates Venice.ai’s Acceptable Use (harmful, unlawful, manipulative, or harassing). Abort workflows that could weaponize output, impersonate individuals, or mislead decisions.
- Monitor for outputs that could trigger defamation, hate speech, or disallowed disinformation patterns. When flagged, record sanitized prompt/response logs and halt automation until a human reviews.
- Integrate documented safety mitigations (temperature caps, tool confirmations, `--confirm` semantics) before exposing advanced options.

## 5. CLI Usage Best Practices
- Prefer explicit flags (`--model`, `--timeout`, `--tools`) over defaults in automated scripts. Document new flags in `README.md`, `AGENTS.md`, and `RULESET.md`.
- Provide a dry run or `--no-exec` mode when touching external resources. Use `--no-store` for ephemeral sessions to protect privacy.
- Keep commands idempotent and log-friendly: include ISO8601 timestamps, `AI-AUDIT` prefixes, and CLI version output (`venice --version`) at the start of automation runs.

## 6. Data, Privacy & Security
- Cache only metadata (IDs, timestamps, model params) unless the user explicitly opts into conversation storage; always honor `--no-store`.
- If the CLI uploads user files (audio, images), validate they exist, are ≤25 MB, and do not contain sensitive PII. Log consent verbs like “User agreed to upload file X.”
- Regularly run `cargo audit --deny warnings` and `cargo deny` as part of CI to avoid known vulnerabilities. Document results in PR descriptions.

## 7. Third-Party Dependencies
- We depend on Venice.ai, Rust crates, and CLI tooling. Review license compatibility before adding dependencies that alter redistributable terms.
- When referencing Venice.ai models or API features, cite the upstream Swagger in `docs/UPSTREAM.md` and note the version in release notes.

## 8. Disclaimers & Limits of Liability
- The CLI is provided “as is” without warranties. We disclaim liability for outcomes arising from AI-generated content or automation side effects.
- Users remain responsible for compliance with export controls, privacy laws, and sector-specific regulations (e.g., healthcare, finance). If in doubt, consult legal counsel before deploying.

## 9. Termination & Enforcement
- Violations of Acceptable Use or these CLI-specific obligations may result in revoked API access or halted updates.
- Document enforcement actions in `LEGAL.md` and notify maintainers (see owner contact in `README.md: Governance & Legal`).

## 10. Changes
- We reserve the right to amend these terms. Updates roll out with tagged releases and correspond with entries in `CHANGELOG.md`.

## 11. Contact
- Questions or concerns? File an issue titled `Legal: <topic>` and tag `triage`. Provide affected commands, relevant logs, and any remediation steps already tried.

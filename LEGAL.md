# Legal & Compliance Handbook

## Reference
- Source: [Venice.ai Terms of Service](https://venice.ai/legal/tos) (last updated 18 December 2025) — this repository inherits Venice’s Acceptable Use, termination, and liability guardrails for any interactions with Venice.ai APIs and services.

## 1. Acceptable Use & Prohibited Conduct
- Prohibit content that is unlawful, violent, politically manipulative, sexually explicit, or otherwise disallowed by Venice.ai’s Acceptable Use Policy and by emerging jurisdictional regulations (e.g., EU AI Act). Require agents to escalate any prompt that might generate such content before executing it.
- Disallow the CLI from being used as a launchpad for phishing, social engineering, or automated harassment campaigns. All automation must include human review when using prompts derived from sensitive personal data.
- If a Venice.ai model or tool call returns disallowed content, log the incident, include sanitized IDs, and avoid replaying the content in automation scripts.

## 2. CLI-Specific Liability & Authentication
- The CLI must surface a prominent warning when sensitive flags (e.g., `--exec`, `--config`) are used. Document these warnings in `README.md`, `RULESET.md`, and `AGENTS.md`.
- Require users to authenticate with `VENICE_API_KEY` stored outside version control; the repo provides sample config in `docs/` but never commits secrets.
- Maintain an audit trail for automated runs: prefix logs with `AI-AUDIT` tags, include user/org identifier, and capture command invocation timestamps.

## 3. Data Handling & Privacy
- Cache only the minimum metadata needed for `history`/`cache` features (conversation IDs, timestamps, tool call args). Do not persist raw API keys, user files, or unredacted PII. Provide `--no-store` for sensitive sessions.
- If the CLI transmits user-provided files (images, audio), validate file size (≤25 MB) and confirm consent before upload. Document this behavior in `LEGAL.md` and `APP_TOS.md`.

## 4. Export Controls & Regulations
- Adhere to U.S. Export Administration Regulations (EAR) and their digital service equivalents by blocking requests tied to embargoed countries or sanctioned individuals. Surface a legal notice when geolocation hints trigger such restrictions.
- Treat the EU AI Act and similar frameworks as design constraints: bias mitigation, documentation (e.g., via `RULESET.md`), and risk assessments accompany each new capability that could influence high-stakes decisions.

## 5. Security & Incident Response
- Enforce least privilege: only install dependencies from vetted sources, keep Dockerfiles minimal, and periodically run `cargo audit` and `cargo deny` (CI already does this).
- In case of exposure (leaked API key, vulnerability), use the incident template in `.github/` or `LEGAL.md` to log: description, severity, MITIGATION steps, and responsible maintainer.

## 6. Disclaimers & Damage Limitation
- The CLI and documentation are provided “as is.” Venice.ai retains the right to suspend access if the Acceptable Use policies are violated, and maintainers must communicate such suspensions in `LEGAL.md`.
- Users bear responsibility for downstream decisions made with AI output. Encourage them to consult qualified professionals where regulatory compliance is required (financial, medical, legal).

## 7. Review Cadence
- Re-sync this legal handbook quarterly or when Venice.ai publishes a new Terms of Service. Document revision dates and scope changes in the next section.

### Revision history
| Date | Change | Owner |
|------|--------|-------|
| 2026-01-24 | Initial compliance handbook tied to Venice.ai TOS | Venice CLI maintainers |

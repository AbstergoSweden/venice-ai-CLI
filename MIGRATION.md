# Migration Guide

Use this template when introducing breaking changes that require migrations, version bumps, or user-visible adjustments.

## Migration: `v{old}` → `v{new}`

### Breaking Changes

#### Change 1
- **What**: _Describe the code or configuration change._
- **Why**: _Explain the motivation or user impact._

**Before**
```rust
{old_code}
```

**After**
```rust
{new_code}
```

#### Change 2 (if needed)
- **What**: Describe the secondary change or additional breaking impact.
- **Why**: Provide the motivation or user benefit for this addition.

## Rollout Steps
1. Document new version/tag.
2. Notify downstream users (CHANGELOG, release notes).
3. Update PR/issue checklist with migration verification.

## Verification
- Commands to run: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test --all-features`
- Manual steps:

## Related Issues
- Closes #

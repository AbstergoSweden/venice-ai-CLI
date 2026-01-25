# Generating Cargo.lock

`Cargo.lock` is a machine-generated dependency lockfile created by Cargo.  
It should **not** be hand-authored.

## One-liner

From the repo root:

```bash
cargo generate-lockfile
cargo build --locked
```

## Scripted

Use the included script:

```bash
bash scripts/generate_cargo_lock.sh
```

## What to commit

- `Cargo.lock`

## CI expectation

CI should run at least:

- `cargo build --locked`
- `cargo test --locked`

This ensures the lockfile is consistent and reproducible.

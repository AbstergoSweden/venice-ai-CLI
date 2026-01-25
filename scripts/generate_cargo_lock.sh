#!/usr/bin/env bash
set -euo pipefail

# Generate (or refresh) Cargo.lock for this workspace.
# Run from the repo root.

if ! command -v cargo >/dev/null 2>&1; then
  echo "ERROR: cargo not found. Install Rust (https://rustup.rs) and re-run." >&2
  exit 1
fi

# Prefer sparse protocol for faster, modern resolution.
export CARGO_REGISTRIES_CRATES_IO_PROTOCOL="${CARGO_REGISTRIES_CRATES_IO_PROTOCOL:-sparse}"

# Ensure we're at the repo root (contains Cargo.toml)
if [ ! -f "Cargo.toml" ]; then
  echo "ERROR: Cargo.toml not found in current directory. cd to the repo root and re-run." >&2
  exit 1
fi

echo "==> Generating Cargo.lock"
cargo generate-lockfile

echo "==> Verifying lockfile by building (no network preferred if cache exists)"
cargo build --locked

echo "==> Done. Cargo.lock updated."

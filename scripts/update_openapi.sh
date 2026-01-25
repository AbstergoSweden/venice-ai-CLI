#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT}/docs/upstream"
mkdir -p "${OUT_DIR}"

URL="https://api.venice.ai/doc/api/swagger.yaml"

if ! command -v curl >/dev/null 2>&1; then
  echo "curl not found"
  exit 1
fi

echo "Fetching: ${URL}"
curl -L --fail --silent --show-error "${URL}" -o "${OUT_DIR}/swagger.yaml"
date -u +"%Y-%m-%dT%H:%M:%SZ" > "${OUT_DIR}/fetched_at.txt"
echo "Wrote ${OUT_DIR}/swagger.yaml"

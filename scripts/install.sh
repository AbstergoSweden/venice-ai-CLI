#!/usr/bin/env bash
set -euo pipefail

REPO="AbstergoSweden/venice-ai-CLI"
BIN_NAME="venice"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

fail() {
  echo "venice install: $1" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || fail "missing required command: $1"
}

need_cmd curl
need_cmd tar

os="$(uname -s)"
arch="$(uname -m)"

case "${os}" in
  Darwin)
    case "${arch}" in
      arm64) target="aarch64-apple-darwin" ;;
      x86_64) target="x86_64-apple-darwin" ;;
      *) fail "unsupported macOS arch: ${arch}" ;;
    esac
    ;;
  Linux)
    case "${arch}" in
      aarch64|arm64) target="aarch64-unknown-linux-gnu" ;;
      x86_64) target="x86_64-unknown-linux-gnu" ;;
      *) fail "unsupported Linux arch: ${arch}" ;;
    esac
    ;;
  *)
    fail "unsupported OS: ${os}"
    ;;
 esac

api_url="https://api.github.com/repos/${REPO}/releases/latest"
tag_name="$(curl -fsSL "${api_url}" | grep -m1 '\"tag_name\"' | sed -E 's/.*\"([^\"]+)\".*/\1/' || true)"

if [ -z "${tag_name}" ]; then
  fail "could not determine latest release tag"
fi

archive="${BIN_NAME}-${tag_name}-${target}.tar.gz"
asset_url="https://github.com/${REPO}/releases/download/${tag_name}/${archive}"
checksum_url="${asset_url}.sha256"

workdir="$(mktemp -d)"
trap 'rm -rf "${workdir}"' EXIT

curl -fL "${asset_url}" -o "${workdir}/${archive}" || fail "failed to download ${asset_url}"

if curl -fL "${checksum_url}" -o "${workdir}/${archive}.sha256"; then
  expected="$(cut -d ' ' -f1 "${workdir}/${archive}.sha256" | tr -d '\n\r')"
  if command -v shasum >/dev/null 2>&1; then
    actual="$(shasum -a 256 "${workdir}/${archive}" | cut -d ' ' -f1)"
  elif command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "${workdir}/${archive}" | cut -d ' ' -f1)"
  else
    fail "no SHA256 tool found (need shasum or sha256sum)"
  fi
  if [ "${expected}" != "${actual}" ]; then
    fail "checksum mismatch for ${archive}"
  fi
else
  echo "venice install: checksum not found; skipping verification" >&2
fi

mkdir -p "${INSTALL_DIR}"

tar -xzf "${workdir}/${archive}" -C "${workdir}"
if [ ! -f "${workdir}/${BIN_NAME}" ]; then
  fail "archive missing ${BIN_NAME}"
fi

install -m 0755 "${workdir}/${BIN_NAME}" "${INSTALL_DIR}/${BIN_NAME}"

echo "venice install: installed to ${INSTALL_DIR}/${BIN_NAME}"

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*)
    ;;
  *)
    echo "venice install: add ${INSTALL_DIR} to your PATH"
    echo "  export PATH=\"${INSTALL_DIR}:$PATH\""
    ;;
 esac

"${INSTALL_DIR}/${BIN_NAME}" --help >/dev/null 2>&1 || true

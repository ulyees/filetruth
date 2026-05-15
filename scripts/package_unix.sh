#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)"
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "$OS" in
  linux*) OS_NAME="linux" ;;
  darwin*) OS_NAME="macos" ;;
  *) OS_NAME="$OS" ;;
esac

NAME="filetruth-v${VERSION}-${OS_NAME}-${ARCH}"
OUT_DIR="dist/${NAME}"
TAR="dist/${NAME}.tar.gz"

cargo build --release

rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

cp "target/release/filetruth" "$OUT_DIR/"
cp README.md LICENSE-MIT LICENSE-APACHE filetruth.magic.example "$OUT_DIR/"

tar -C dist -czf "$TAR" "$NAME"

echo "Created $TAR"

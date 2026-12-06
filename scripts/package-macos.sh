#!/usr/bin/env sh
set -eu

ROOT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT_DIR"

case "$(uname -m)" in
    arm64|aarch64) ARCH=aarch64 ;;
    x86_64) ARCH=x86_64 ;;
    *) echo "Unsupported macOS architecture: $(uname -m)" >&2; exit 1 ;;
esac

cargo build --release --locked
VERSION=$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)
mkdir -p dist
ARCHIVE="dist/vimpp-${VERSION}-macos-${ARCH}.tar.gz"
tar -czf "$ARCHIVE" \
    -C "$ROOT_DIR/target/release" vimpp \
    -C "$ROOT_DIR" README.md README.uk.md LICENSE
printf 'Created %s\n' "$ARCHIVE"

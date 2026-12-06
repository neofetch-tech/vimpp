#!/usr/bin/env sh
set -eu

REPO="neofetch-tech/vimpp"
API="https://api.github.com/repos/$REPO/releases/latest"
BIN_DIR="${HOME}/.local/bin"
mkdir -p "$BIN_DIR"

case "$(uname -m)" in
    arm64|aarch64) ASSET_ARCH=aarch64 ;;
    x86_64) ASSET_ARCH=x86_64 ;;
    *) echo "Unsupported macOS architecture: $(uname -m)" >&2; exit 1 ;;
esac

if command -v curl >/dev/null 2>&1; then
    release=$(curl -fsSL "$API")
elif command -v wget >/dev/null 2>&1; then
    release=$(wget -qO- "$API")
else
    echo "Install curl or wget first." >&2
    exit 1
fi

suffix="macos-${ASSET_ARCH}\.tar\.gz"
url=$(printf '%s' "$release" | sed -n "s/.*\"browser_download_url\": \"\([^\"]*${suffix}\)\".*/\1/p" | head -n 1)
if [ -z "$url" ]; then
    echo "No macOS ${ASSET_ARCH} release asset found for $REPO." >&2
    exit 1
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$url" -o "$tmp/vimpp.tar.gz"
else
    wget -q "$url" -O "$tmp/vimpp.tar.gz"
fi
tar -xzf "$tmp/vimpp.tar.gz" -C "$tmp"
install -m 755 "$tmp/vimpp" "$BIN_DIR/vimpp"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) echo "Add this to your shell profile: export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
esac
echo "Installed vimpp to $BIN_DIR/vimpp"
echo "Run: vimpp [file-or-directory]"

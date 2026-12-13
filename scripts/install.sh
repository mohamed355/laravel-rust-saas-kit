#!/bin/sh
# Install the saas-kit CLI from GitHub Releases (Linux/macOS).
#   curl -fsSL https://raw.githubusercontent.com/mzet97/laravel-rust-saas-kit/main/scripts/install.sh | sh
# Options via env: SAAS_KIT_VERSION=v0.3.0 (default: latest release),
# SAAS_KIT_INSTALL_DIR=$HOME/.local/bin (default).
set -eu

REPO="mzet97/laravel-rust-saas-kit"
VERSION="${SAAS_KIT_VERSION:-}"
INSTALL_DIR="${SAAS_KIT_INSTALL_DIR:-$HOME/.local/bin}"

OS=$(uname -s)
ARCH=$(uname -m)
case "$OS" in
    Linux) OS_PART="unknown-linux-gnu" ;;
    Darwin) OS_PART="apple-darwin" ;;
    *) echo "Unsupported OS: $OS (Windows: download the .zip from the release page)" >&2; exit 1 ;;
esac
case "$ARCH" in
    x86_64 | amd64) ARCH_PART="x86_64" ;;
    arm64 | aarch64) ARCH_PART="aarch64" ;;
    *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
esac
TARGET="${ARCH_PART}-${OS_PART}"

if [ -z "$VERSION" ]; then
    VERSION=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)
fi
[ -n "$VERSION" ] || { echo "Could not resolve the latest release version." >&2; exit 1; }

ASSET="saas-kit-${VERSION#v}-${TARGET}.tar.gz"
URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET}"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
echo "Downloading ${ASSET}..."
curl -fsSL "$URL" -o "$TMP/$ASSET"
tar -xzf "$TMP/$ASSET" -C "$TMP"

mkdir -p "$INSTALL_DIR"
cp "$TMP/saas-kit-${VERSION#v}-${TARGET}/saas-kit" "$INSTALL_DIR/saas-kit"
chmod +x "$INSTALL_DIR/saas-kit"

echo "Installed: $INSTALL_DIR/saas-kit"
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *) echo "Note: add $INSTALL_DIR to your PATH to run 'saas-kit' directly." ;;
esac
"$INSTALL_DIR/saas-kit" --help | head -n 3

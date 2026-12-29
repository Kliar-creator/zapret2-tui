#!/usr/bin/env bash
# Build a .xbps package for zapret2-tui (Void Linux).
# Requires xbps-create (package xbps) and Cargo.
set -euo pipefail

PKG="zapret2-tui"
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
ROOT_DIR="$(cd -- "$SCRIPT_DIR/../.." && pwd -P)"
cd "$ROOT_DIR"

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found; install Rust (xbps-install rust cargo)" >&2
    exit 1
fi
if ! command -v xbps-create >/dev/null 2>&1; then
    echo "error: xbps-create not found; install the xbps package" >&2
    exit 1
fi

VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
if [ -z "$VERSION" ]; then
    echo "error: cannot read version from Cargo.toml" >&2
    exit 1
fi
PKG_REVISION="${PKG_REVISION:-1}"

if command -v xbps-uhelper >/dev/null 2>&1; then
    ARCH="$(xbps-uhelper arch)"
else
    ARCH="$(uname -m)"
fi

if [ "${SKIP_BUILD:-0}" != "1" ]; then
    echo "==> Building release binary..."
    cargo build --release --locked
fi

OUT_DIR="${OUT_DIR:-$ROOT_DIR/dist}"
mkdir -p "$OUT_DIR"
STAGE="$(mktemp -d "$OUT_DIR/.xbps-stage.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT

install -d \
    "$STAGE/usr/bin" \
    "$STAGE/usr/share/doc/$PKG" \
    "$STAGE/usr/share/licenses/$PKG"

install -m 0755 "target/release/$PKG" "$STAGE/usr/bin/$PKG"
install -m 0644 LICENSE "$STAGE/usr/share/licenses/$PKG/LICENSE"
install -m 0644 README.md README.en.md INSTALL.md INSTALL.ru.md \
    "$STAGE/usr/share/doc/$PKG/"

DESC="Terminal UI for managing zapret2 (nfqws2) DPI bypass on Linux"
LONG_DESC="Terminal interface for the zapret2 service (systemd, OpenRC or runit):
service control, DPI-bypass presets, hostlists, logs, connectivity tests and
DNS settings. Zapret2 itself is installed separately or from the TUI."
OUTPUT="$OUT_DIR/${PKG}-${VERSION}_${PKG_REVISION}.${ARCH}.xbps"
rm -f "$OUTPUT"

(
    cd "$OUT_DIR"
    xbps-create \
        --architecture "$ARCH" \
        --pkgver "${PKG}-${VERSION}_${PKG_REVISION}" \
        --desc "$DESC" \
        --long-desc "$LONG_DESC" \
        --dependencies "glibc>=0 libgcc>=0" \
        --maintainer "Kliar-creator <Kliar-creator@users.noreply.github.com>" \
        --homepage "https://github.com/Kliar-creator/zapret2-tui" \
        --license "MIT" \
        --tags "net" \
        --quiet \
        "$STAGE"
)

echo "Built: $OUTPUT"

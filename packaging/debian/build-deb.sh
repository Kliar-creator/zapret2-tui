#!/usr/bin/env bash
# Build a .deb package for zapret2-tui.
# Run on Debian/Ubuntu (or in a container/CI) so the binary matches the target glibc.
set -euo pipefail

SCRIPT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ROOT=$(cd "$SCRIPT_DIR/../.." && pwd)
cd "$ROOT"

if ! command -v dpkg-deb >/dev/null 2>&1; then
    echo "error: dpkg-deb not found; install dpkg-dev (Debian/Ubuntu)" >&2
    exit 1
fi

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
if [ -z "$VERSION" ]; then
    echo "error: cannot read version from Cargo.toml" >&2
    exit 1
fi

ARCH=${ARCH:-$(dpkg --print-architecture)}
OUT_DIR=${OUT_DIR:-"$ROOT/dist"}
PKG=zapret2-tui

if [ "${SKIP_BUILD:-0}" != "1" ]; then
    cargo build --release --locked
fi

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

install -Dm755 target/release/zapret2-tui "$STAGE/usr/bin/zapret2-tui"
install -Dm644 LICENSE "$STAGE/usr/share/doc/$PKG/copyright"
install -Dm644 README.md "$STAGE/usr/share/doc/$PKG/README.md"
install -Dm644 README.en.md "$STAGE/usr/share/doc/$PKG/README.en.md"
install -Dm644 INSTALL.md "$STAGE/usr/share/doc/$PKG/INSTALL.md"
install -Dm644 INSTALL.ru.md "$STAGE/usr/share/doc/$PKG/INSTALL.ru.md"

mkdir -p "$STAGE/DEBIAN"
INSTALLED_SIZE=$(du -sk "$STAGE/usr" | cut -f1)
cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION-1
Section: net
Priority: optional
Architecture: $ARCH
Installed-Size: $INSTALLED_SIZE
Maintainer: Kliar-creator <Kliar-creator@users.noreply.github.com>
Depends: libc6 (>= 2.34), libgcc-s1
Recommends: curl, network-manager, dnsutils
Homepage: https://github.com/Kliar-creator/zapret2-tui
Description: Terminal UI for managing zapret2 (nfqws2) DPI bypass
 Terminal interface for the zapret2 service (systemd, OpenRC or runit):
 service control, DPI-bypass presets, hostlists, logs, connectivity tests
 and DNS settings.
 Zapret2 itself is installed separately or from the TUI.
EOF
chmod 0644 "$STAGE/DEBIAN/control"

(cd "$STAGE" && find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums)
chmod 0644 "$STAGE/DEBIAN/md5sums"

mkdir -p "$OUT_DIR"
DEB="$OUT_DIR/${PKG}_${VERSION}-1_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$STAGE" "$DEB"
echo "Built: $DEB"

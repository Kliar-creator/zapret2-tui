#!/bin/sh
# Build and sign an XBPS repository from zapret2-tui .xbps packages.
#
# Usage:
#   build-repo.sh <dir-with-.xbps> <repo-dir> <private-key.pem>
#
# Existing packages in <repo-dir> are preserved.
set -eu

SRC="${1:?usage: build-repo.sh <dir-with-.xbps> <repo-dir> <private-key.pem>}"
OUT="${2:?usage: build-repo.sh <dir-with-.xbps> <repo-dir> <private-key.pem>}"
KEY="${3:?usage: build-repo.sh <dir-with-.xbps> <repo-dir> <private-key.pem>}"

if ! command -v xbps-rindex >/dev/null 2>&1; then
    echo "error: xbps-rindex not found (install xbps)" >&2
    exit 1
fi
if [ ! -f "$KEY" ]; then
    echo "error: private key not found: $KEY" >&2
    exit 1
fi

set -- "$SRC"/*.xbps
if [ ! -e "$1" ]; then
    echo "error: no .xbps packages in $SRC" >&2
    exit 1
fi

mkdir -p "$OUT"
for pkg in "$@"; do
    install -m 0644 "$pkg" "$OUT/$(basename "$pkg")"
done
OUT="$(cd "$OUT" && pwd)"

xbps-rindex -a "$OUT"/*.xbps
xbps-rindex -c "$OUT"
xbps-rindex --privkey "$KEY" \
    --signedby "Kliar-creator <Kliar-creator@users.noreply.github.com>" \
    --sign "$OUT"
# Re-sign package archives. Removing stale .sig2 files first avoids relying on
# `xbps-rindex -f --sign-pkg`, which does not create missing output files.
rm -f "$OUT"/*.xbps.sig2
xbps-rindex --privkey "$KEY" \
    --signedby "Kliar-creator <Kliar-creator@users.noreply.github.com>" \
    --sign-pkg "$OUT"/*.xbps

echo "XBPS repository written to $OUT"

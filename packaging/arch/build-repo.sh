#!/usr/bin/env bash
# Build a signed pacman repository from zapret2-tui packages.
#
# Usage:
#   GPGKEY=<fingerprint> ./build-repo.sh DEST package.pkg.tar.zst [...]
#
# If GPG_PRIVATE_KEY is set, it is imported into a temporary GNUPGHOME first.
# Set KEY_FILE to also export the public key (for pacman-key --add).
set -euo pipefail

DEST=${1:?usage: build-repo.sh DEST package.pkg.tar.zst [...]}
shift

if [ "$#" -eq 0 ]; then
    echo "error: no package files given" >&2
    exit 1
fi

for cmd in repo-add gpg; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "error: $cmd not found" >&2
        exit 1
    fi
done

: "${GPGKEY:?GPGKEY must be set to the signing key fingerprint}"
KEY_FILE=${KEY_FILE:-}
GPG_PASSPHRASE=${GPG_PASSPHRASE:-}

if [ -n "${GPG_PRIVATE_KEY:-}" ]; then
    GNUPGHOME=$(mktemp -d)
    export GNUPGHOME
    chmod 700 "$GNUPGHOME"
    trap 'rm -rf "$GNUPGHOME"' EXIT
    printf '%s' "$GPG_PRIVATE_KEY" | gpg --batch --import
fi

mkdir -p "$DEST"
packages=()
for pkg in "$@"; do
    if [ ! -f "$pkg" ]; then
        echo "error: package not found: $pkg" >&2
        exit 1
    fi
    base=$(basename "$pkg")
    install -m 0644 "$pkg" "$DEST/$base"
    packages+=("$DEST/$base")
done

DB="$DEST/zapret2-tui.db.tar.gz"
rm -f "$DEST/zapret2-tui.db" "$DEST/zapret2-tui.db.tar.gz"* \
    "$DEST/zapret2-tui.files" "$DEST/zapret2-tui.files.tar.gz"*
repo-add --nocolor "$DB" "${packages[@]}"

sign() {
    gpg --batch --yes --pinentry-mode loopback \
        --passphrase "$GPG_PASSPHRASE" --detach-sign --output "$1" "$2"
}

for pkg in "${packages[@]}"; do
    sign "$pkg.sig" "$pkg"
done

for kind in db files; do
    src="$DEST/zapret2-tui.$kind.tar.gz"
    [ -f "$src" ] || continue
    dst="$DEST/zapret2-tui.$kind"
    rm -f "$dst"
    cp "$src" "$dst"
    sign "$src.sig" "$src"
    sign "$dst.sig" "$dst"
done

if [ -n "$KEY_FILE" ]; then
    mkdir -p "$(dirname "$KEY_FILE")"
    gpg --batch --export "$GPGKEY" > "$KEY_FILE"
fi

echo "Pacman repository written to $DEST"

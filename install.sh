#!/usr/bin/env bash
# Build and install zapret2-tui.
set -euo pipefail

PREFIX="${PREFIX:-/usr/local}"
DEST="$PREFIX/bin/zapret2-tui"

if ! command -v cargo >/dev/null 2>&1; then
    echo "error: cargo not found; install Rust from https://rustup.rs" >&2
    exit 1
fi

echo "== building release =="
cargo build --release --locked

if [ "$(id -u)" -eq 0 ]; then
    install -Dm755 target/release/zapret2-tui "$DEST"
else
    echo "== installing to $DEST (sudo required) =="
    sudo install -Dm755 target/release/zapret2-tui "$DEST"
fi

echo
echo "Installed: $DEST"
echo "Run:       zapret2-tui"
echo "As root:   sudo zapret2-tui"

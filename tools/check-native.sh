#!/bin/sh
# Resolve the SDK-provided psio crate for Cargo without changing SDK inputs.
set -eu
pin=c9504032f069cdb49c6d6b7f6cf6a7add4a0413d
if [ "$#" -ne 1 ] || [ ! -f "$1/Cargo.toml" ]; then
    echo 'usage: tools/check-native.sh PATH_TO_PSIO/rust/psio' >&2
    exit 2
fi
psio=$(CDPATH='' cd "$1" && pwd -P)
if [ "$(git -C "$psio" rev-parse HEAD)" != "$pin" ] ||
   [ -n "$(git -C "$psio" status --porcelain -- . ../psio-macros)" ]; then
    echo "Use a clean checkout of gofractally/psio at $pin. See rust/README.md." >&2
    exit 1
fi
# Pass one quoted TOML value, including when the checkout path has spaces.
path=$(printf '%s' "$psio" | sed 's/\\/\\\\/g; s/"/\\"/g')
cd "$(dirname "$0")/../rust"
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR=$(mktemp -d)
    export CARGO_TARGET_DIR
    trap 'rm -rf "$CARGO_TARGET_DIR"' EXIT
fi
cargo test --locked --workspace --all-features --config "patch.crates-io.psio.path=\"$path\""

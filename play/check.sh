#!/usr/bin/env bash
# Project-owned runner. A selector asking for all tests does not execute Cargo.
# Run with the project read-only, the network off and a private build directory.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
if [[ "${RUN-all}" != all ]]; then
    printf 'RustCity requires full test selection.\n' >&2
    exit 2
fi
browser=0
with_original=1
for arg in "$@"; do
    case "$arg" in
        --browser) browser=1 ;;
        --live-only) with_original=0 ;;
        *) printf 'Usage: bash play/check.sh [--browser] [--live-only]\n' >&2; exit 2 ;;
    esac
done
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/play/target}"
if ((with_original)); then
    cargo fmt --all --check
    cargo clippy --all-targets --frozen --no-deps
    cargo test --release --locked --offline --all-targets
    cargo test --release --locked --offline --doc
    node --check view/home.js
    python3 -B -E -m unittest discover -s tests -p test_household.py
fi
manifest=play/Cargo.toml
cargo fmt --manifest-path "$manifest" --all --check
cargo clippy --manifest-path "$manifest" --all-targets --frozen --no-deps
cargo test --manifest-path "$manifest" --release --locked --offline --all-targets
cargo test --manifest-path "$manifest" --release --locked --offline --doc
cargo build --manifest-path "$manifest" --release --locked --offline --bin rustcity-live
for file in play/web/*.js play/tests/*.cjs; do node --check "$file"; done
python3 -IB -m unittest discover -s play/tests
out="$CARGO_TARGET_DIR/RustCity.html"
python3 -IB play/build.py --replace "$out"
native="$CARGO_TARGET_DIR/release/rustcity-live"
wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/rustcity_live.wasm"
node play/tests/parity.cjs --commands |
    while read -r -a orders; do
        "$native" "${orders[@]}" --json
        "$native" "${orders[@]}" --world
    done | node play/tests/parity.cjs "$wasm"
if ((browser)); then
    options=()
    if [[ -n "${CHROMIUM:-}" ]]; then options+=(--chromium "$CHROMIUM"); fi
    records=$(mktemp -d "$CARGO_TARGET_DIR/exports.XXXXXXXX")
    python3 -IB play/tests/browser.py "$out" --record "$records" "${options[@]}"
    for width in 320 390 1280; do
        python3 -IB play/replay.py "$records/$width.json" --world | cmp - "$records/$width.world"
        echo "Native replay of the $width px browser download matches all 500 residents."
    done
fi

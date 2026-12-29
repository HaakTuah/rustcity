#!/usr/bin/env bash
# Last line: yes
# Done: Resolve every target graph offline and exercise the Bevy client.
# Use a disposable sandbox with the reviewed sources and package cache read-only.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
if [[ ${RUN-all} != all ]]; then
    echo 'Refusing partial selection in test-window.sh. Mend: Select RUN=all and rerun the full suite.' >&2
    exit 2
fi
features=()
if [[ $# == 1 && $1 == --local-scenes ]]; then
    : "${RUSTCITY_SCENES:?Missing pack. Mend: Supply the reviewed absolute directory outside the checkout}"
    if [[ $RUSTCITY_SCENES != /* ]]; then
        echo 'Relative RUSTCITY_SCENES. Mend: Use an absolute path outside the repository.' >&2
        exit 2
    fi
    if ! pack=$(realpath -e "$RUSTCITY_SCENES") || [[ ! -d $pack ]]; then
        echo 'Missing scene directory. Mend: Point RUSTCITY_SCENES to a reviewed directory.' >&2
        exit 2
    fi
    root=$(pwd -P)
    if [[ $pack == "$root" || $pack == "$root/"* ]]; then
        echo 'Private scene directory in Git tree. Mend: Move the scene pack outside Git.' >&2
        exit 2
    fi
    features=(--features local-scenes)
elif [[ $# != 0 ]]; then
    echo 'Unknown client option. Mend: Run bash scripts/test-window.sh [--local-scenes]' >&2
    exit 2
fi
rustc -Vv
cargo -V
python3 -IB scripts/check-boundary.py --negative
cd window
cargo fmt --check
cargo check --frozen --all-targets "${features[@]}"
cargo clippy --frozen --all-targets --no-deps "${features[@]}" -- -D warnings
cargo test --frozen --all-targets "${features[@]}" -- --test-threads=1
cargo check --frozen --all-targets --release --target wasm32-unknown-unknown "${features[@]}"
cargo clippy --frozen --all-targets --release --target wasm32-unknown-unknown --no-deps "${features[@]}" -- -D warnings
echo 'Window checks passed. Verify the running desktop and browser builds separately.'

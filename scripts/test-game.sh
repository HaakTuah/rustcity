#!/usr/bin/env bash
# Last line: yes
# Done: Reject a partial selection, unexpected options or a failed game check.
# Run only inside an isolated environment as described in AGENTS.md.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1

# The core requests the entire suite in a Rust project. Fail visibly if it
# ever stops doing so. Partial selection would omit Cargo's inline tests.
if [[ ${RUN-all} != all ]]; then
    echo 'RustCity requires full test selection. Check the selector result.' >&2
    exit 2
fi
live_options=(--live-only)
for option in "$@"; do
    case "$option" in
        --browser) live_options+=(--browser) ;;
        --survey) ;;
        *) echo 'Usage: bash scripts/test-game.sh [--browser] [--survey]' >&2; exit 2 ;;
    esac
done

# Exercise the public week reader. Require its validation error and no replay output.
week_dir=$(mktemp -d)
reject_week() {
    local rc=0
    printf '%s' "$1" > "$week_dir/week.json"
    python3 -IB play/replay.py "$week_dir/week.json" > "$week_dir/out" 2> "$week_dir/error" || rc=$?
    if [[ $rc != 2 || -s "$week_dir/out" ]] || ! grep -Fq "Invalid RustCity week. $2" "$week_dir/error"; then
        echo "The week reader failed the rejection check for $3." >&2
        exit 1
    fi
}
week='{"version":1,"home":0,"seed":0,"town":0,"turns":[]}'
printf -v too_long '%-100001s' "$week"
reject_week "$too_long" 'Week file too large.' length
reject_week "${week/version\":1/version\":2}" 'Out-of-range number in this week.' version
for rejected in true '"<b>"' '"../week"' 250; do
    reject_week "${week/home\":0/home\":$rejected}" 'Out-of-range number in this week.' home
done
reject_week '' '' empty
echo 'Seven malformed weeks refused by the native replay reader.'

rustc -Vv
cargo -V
node --version
python3 --version
cargo check --workspace --all-targets --frozen
cargo clippy --workspace --all-targets --frozen --no-deps
cargo fmt --all --check
cargo test --release --locked --offline --all-targets
cargo test --release --locked --offline --doc
node --check view/home.js
python3 -B -E -m unittest discover -s tests -p test_household.py
manifest=play/Cargo.toml
cargo check --manifest-path "$manifest" --workspace --all-targets --frozen
cargo check --manifest-path "$manifest" --lib --target wasm32-unknown-unknown --frozen
cargo clippy --manifest-path "$manifest" --lib --target wasm32-unknown-unknown --frozen --no-deps
bash play/check.sh "${live_options[@]}"

for option in "$@"; do
    case "$option" in
        --browser) python3 -B -E check_household.py ;;
        --survey)
            cargo run --release --locked --offline --example household -- --survey |
                cmp evidence/household-survey.txt -
            echo 'All six survey rows match.'
            ;;
    esac
done

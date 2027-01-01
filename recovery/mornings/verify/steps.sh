#!/usr/bin/env bash
# Only called inside run.sh. Work with the exact game in /source.
set -euo pipefail
umask 077
rustc -Vv
cargo -V
if [[ $1 == derive ]]; then
    (cd /kit; sed 's|  originals/|  |' /expected/original.sha256 | sha256sum -c -)
    python3 -B /adapter/prepare.py /kit/FlightKit /out/maps
    python3 -B /adapter/fit_roads.py alignment4
    cp /maps/{FlightKit.md,_Lisens_License.txt} /out/alignment4
    python3 -B /adapter/step_bridge.py /out/alignment4 /out/alignment5
    mkdir /out/pack /out/route-export
    cp /maps/{*.plan,*.streets,*.land,FlightKit.md,_Lisens_License.txt} /out/pack
    cp /out/alignment5/*.glb /out/pack
    cp /maps/{FlightKit.md,_Lisens_License.txt} /out/route-export
    cargo build --frozen --release --bin rustcity
    for city in RustCity LongyearCity; do
        /build/release/rustcity export-routes "/maps/$city.plan" "/maps/$city.streets" >"/out/route-export/$city.routes.tsv"
    done
    (cd /out; sha256sum -c /expected/derived.sha256)
    python3 -B /adapter/tools/check_sources.py /kit/FlightKit /out/route-export
    python3 -B /adapter/survey_approaches.py
    exit
fi
if [[ $1 != check ]]; then
    (cd /data; sha256sum -c /expected/derived.sha256)
fi
if [[ $1 == headless ]]; then
    cargo build --frozen --release --lib --bin rustcity --example replay_session
    cp /build/release/{rustcity,examples/replay_session} /out/
    rustc --edition=2021 -C overflow-checks=yes -O \
        --extern rustcity=/build/release/librustcity.rlib -L dependency=/build/release/deps \
        /verify/ledger.rs -o /out/ledger
    rustc --edition=2021 -C overflow-checks=yes -O \
        --extern rustcity=/build/release/librustcity.rlib -L dependency=/build/release/deps \
        /verify/mornings.rs -o /out/mornings
    cp /maps/{*.plan,*.streets,FlightKit.md,_Lisens_License.txt} /out/
    cd /out
    for city in RustCity LongyearCity; do
        ./rustcity export-routes "$city.plan" "$city.streets" | cmp - "/data/route-export/$city.routes.tsv"
        for order in false true; do
            mkdir "/tmp/$city-$order"
            (
                cd "/tmp/$city-$order"
                {
                    printf 'step 27\nselect 106\n'
                    if [[ $order == true ]]; then printf 'bike\n'; fi
                    printf 'save 0\nstep 6\nsave 1\nstep 51\nsave 2\nload 1\nstep 51\nsave 3\nquit\n'
                } | /out/rustcity play-mapped "/maps/$city.plan" "/maps/$city.streets" > cli.log
                if grep -q 'Refused' cli.log; then cat cli.log >&2; exit 1; fi
                slot=0
                for tick in 27 33 84; do
                    base="/direct/exact/$city-$order-$tick"
                    /out/replay_session "/maps/$city.plan" "/maps/$city.streets" 1 "via-journal-$tick.rct" <"$base.play" >"report-$tick"
                    cmp "rustcity-$slot.rct" "$base.rct"
                    cmp "via-journal-$tick.rct" "$base.rct"
                    slot=$((slot+1))
                done
                cmp rustcity-2.rct rustcity-3.rct
                echo "$city bikes=$order direct Rust, terminal and journal agree at 06:45, 08:15 and 21:00, including an in-transit restore"
            )
        done
    done
    ./replay_session --sample >/tmp/terminal-check
    mkdir /tmp/ledgers
    (cd /tmp/ledgers; /out/ledger /out /direct/exact /direct/social)
    for file in /tmp/ledgers/*.tsv; do cmp "$file" "/direct/${file##*/}"; done
    mkdir /tmp/mornings
    (cd /tmp/mornings; /out/mornings /out)
    diff -qr /tmp/mornings /direct/mornings
    for city in RustCity LongyearCity; do
        for aim in own talk breakfast; do
            kind=$aim
            [[ $aim != talk ]] || kind=together
            dir="/tmp/direct-$city-$aim"
            mkdir "$dir"
            (
                cd "$dir"
                {
                    printf 'step 27\nselect 106\nselect 129\n'
                    if [[ $aim != own ]]; then printf 'priority %s\n' "$aim"; fi
                    printf 'select 106\nsave 0\nstep 1\nsave 1\nstep 2\nsave 2\nstep 50\nselect 129\nsave 3\n'
                    printf 'load 1\nstep 52\nselect 129\nsave 4\nload 2\nstep 50\nselect 129\nsave 5\nquit\n'
                } | /out/rustcity play-mapped "/maps/$city.plan" "/maps/$city.streets" >actions.txt
                if grep -q Refused actions.txt; then cat actions.txt >&2; exit 1; fi
                slot=0
                for tick in 27 28 30 80; do
                    /out/replay_session "/maps/$city.plan" "/maps/$city.streets" 1 "saved-$tick.rct" <"/direct/mornings/$city-$kind-$tick.play" >"report-$tick"
                    cmp "rustcity-$slot.rct" "saved-$tick.rct"
                    slot=$((slot+1))
                done
                cmp rustcity-4.rct saved-80.rct
                cmp rustcity-5.rct saved-80.rct
                echo "$city $kind terminal and replay match at 4 checkpoints and 2 restores"
            )
        done
    done
    sha256sum rustcity replay_session ledger mornings
    exit
fi
if [[ $1 == receipts || $1 == rate ]]; then
    cargo build --frozen --release --lib
    cases=(rate)
    if [[ $1 == receipts ]]; then
        mkdir /out/exact /out/social
        cp /maps/{FlightKit.md,_Lisens_License.txt} /out/
        cases=(one_decision portraits social ledger payday second choice mornings)
    fi
    for name in "${cases[@]}"; do
        rustc --edition=2021 -C overflow-checks=yes -O \
            --extern rustcity=/build/release/librustcity.rlib -L dependency=/build/release/deps \
            "/verify/$name.rs" -o "/tmp/$name"
        if [[ $name == ledger ]]; then
            (cd /out; /tmp/ledger /maps /out/exact /out/social)
        elif [[ $name == mornings ]]; then
            mkdir /out/mornings
            (cd /out/mornings; /tmp/mornings /maps)
        else
            "/tmp/$name"
        fi
    done
    exit
fi
if [[ $1 == check ]]; then RUN=all bash scripts/test-window.sh; exit; fi
# Check each actual embedded byte, even when a pack was already produced.
for city in RustCity LongyearCity; do
    for suffix in .plan .streets .land; do
        cmp "/pack/$city$suffix" "/maps/$city$suffix"
    done
    cmp "/pack/$city.glb" "/data/alignment5/$city.glb"
done
if [[ $1 == check-local ]]; then RUN=all bash scripts/test-window.sh --local-scenes; exit; fi
cd window
cp /maps/{FlightKit.md,_Lisens_License.txt} /NOTICES.txt /out/
case "$1" in
  desktop)
    python3 -IB /verify/measure_build.py compile cargo build --locked --offline --release -j2 --features local-scenes --message-format=json-render-diagnostics
    python3 -IB /verify/build_graph.py x86_64-unknown-linux-gnu
    python3 -IB /verify/delivery.py --in-build /build/release/rustcity-window
    cp /build/release/rustcity-window /out/
    sha256sum /out/rustcity-window ;;
  web)
    [[ $(wasm-bindgen-130 --version) == 'wasm-bindgen 0.2.130' ]]
    python3 -IB /verify/measure_build.py compile cargo build --locked --offline --release -j2 --features local-scenes --target wasm32-unknown-unknown --message-format=json-render-diagnostics
    python3 -IB /verify/build_graph.py wasm32-unknown-unknown
    python3 -IB /verify/measure_build.py bindgen wasm-bindgen-130 --target web --no-typescript --remove-name-section --remove-producers-section \
        --out-name game --out-dir /tmp/web /build/wasm32-unknown-unknown/release/rustcity-window.wasm
    python3 -IB /verify/delivery.py --in-build /tmp/web/game_bg.wasm
    python3 -IB /verify/measure_build.py embed /py/bin/python3 -IB /verify/offline.py /tmp/web /kit/FlightKit /out/RustCity.html --notices /NOTICES.txt
    sha256sum /out/RustCity.html ;;
  *) exit 2 ;;
esac

#!/bin/bash
set -euo pipefail
rustc -Vv
cargo -V
cat /study.txt /NOTICES.txt > /tmp/all-notices.txt
if [[ $1 == check-local ]]; then RUN=all bash scripts/test-window.sh --local-scenes; exit; fi
cd window
cp /maps/{FlightKit.md,_Lisens_License.txt} /out/
cp /tmp/all-notices.txt /out/NOTICES.txt
case "$1" in
  desktop)
    python3 -IB /verify/measure_build.py compile cargo build --locked --offline --release -j2 --features local-scenes --message-format=json-render-diagnostics
    python3 -IB /verify/build_graph.py x86_64-unknown-linux-gnu
    cp /build/release/rustcity-window /out/
    sha256sum /out/rustcity-window ;;
  web)
    [[ $(wasm-bindgen-130 --version) == 'wasm-bindgen 0.2.130' ]]
    python3 -IB /verify/measure_build.py compile cargo build --locked --offline --release -j2 --features local-scenes --target wasm32-unknown-unknown --message-format=json-render-diagnostics
    python3 -IB /verify/build_graph.py wasm32-unknown-unknown
    python3 -IB /verify/measure_build.py bindgen wasm-bindgen-130 --target web --no-typescript --remove-name-section --remove-producers-section \
        --out-name game --out-dir /tmp/web /build/wasm32-unknown-unknown/release/rustcity-window.wasm
    python3 -IB /verify/measure_build.py embed /py/bin/python3 -IB /verify/offline.py /tmp/web /kit/FlightKit /out/RustCity.html --notices /tmp/all-notices.txt
    sha256sum /out/RustCity.html ;;
  *) exit 2 ;;
esac

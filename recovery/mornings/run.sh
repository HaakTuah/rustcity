#!/usr/bin/env bash
# Private, offline Linux build. The host provides already qualified tools.
set -euo pipefail
umask 077
kit=$(cd "$(dirname "$0")" && pwd -P)
base=$(cd "$kit/.." && pwd -P)
mode=${1:-unset}
case "$mode" in
  derive|receipts|headless|rate|check|check-local|web|desktop) ;;
  *) echo "Choose derive, receipts, headless, rate, check, check-local, web or desktop" >&2; exit 2 ;;
esac
run=${RC_RUN:-"$base/private-runs"}
compiler=${RC_RUST:-"$base/build/rust"}
registry=${RC_REGISTRY:-"$base/cargo/registry"}
python=${RC_PYTHON:?Set RC_PYTHON to an absolute Python prefix}
geo=${RC_GIS:-"$base/geo/python"}
bindgen=${RC_BINDGEN:-"$base/bin/wasm-bindgen-130"}
mkdir -p "$run"
run=$(cd "$run" && pwd -P)
if [[ $run == "$kit" || $run == "$kit/"* ]] || git -C "$run" rev-parse --show-toplevel >/dev/null 2>&1; then
    echo 'Use a private working directory outside Git and outside this kit' >&2
    exit 2
fi
args=()
for d in "$compiler" "$python" "$geo"; do
    test -d "$d" || { echo "Missing tool directory $d" >&2; exit 2; }
done
if [[ $mode == check* || $mode == web || $mode == desktop ]]; then
    test -d "$registry"
    args+=(--ro-bind "$registry" /cache/registry)
fi
if [[ $mode == web ]]; then
    test -x "$bindgen"
    args+=(--ro-bind "$bindgen" /tools/wasm-bindgen-130)
fi
if [[ $mode == headless ]]; then
    test -d "$run/receipts/exact" || { echo "Run receipts first" >&2; exit 2; }
    args+=(--ro-bind "$run/receipts" /direct)
fi
# A scene-embedded build never shares a target with an ordinary check.
if [[ $mode == derive ]]; then
    if [[ -e "$run/data" ]]; then echo "Choose a fresh RC_RUN for derivation" >&2; exit 2; fi
    mkdir "$run/data"
    args+=(--bind "$run/data" /out --symlink /out/maps /maps)
elif [[ $mode != check ]]; then
    args+=(--ro-bind "$run/data" /data --ro-bind "$run/data/maps" /maps)
    if [[ $mode == web || $mode == desktop || $mode == check-local ]]; then
        args+=(--ro-bind "$run/data/pack" /pack --setenv RUSTCITY_SCENES /pack)
    fi
fi
case "$mode" in
    derive) ;;
    receipts|headless|web|desktop)
      if [[ -e "$run/$mode" ]]; then echo "Output $run/$mode already exists" >&2; exit 2; fi
      mkdir "$run/$mode"
      args+=(--bind "$run/$mode" /out) ;;
    *) args+=(--dir /out) ;;
esac
case "$mode" in
    receipts|derive|rate|headless) flavour=rules ;;
    check) flavour=unmapped ;;
    *) flavour=local ;;
esac
mkdir -p "$run/targets/$flavour"
target=$(cd "$run/targets/$flavour" && pwd -P)
if [[ $target != "$run/targets/$flavour" ]]; then
    echo 'Use a dedicated local target directory' >&2
    exit 2
fi
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
 --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
 --symlink /usr/bin/gcc /etc/alternatives/cc --dev /dev --proc /proc --tmpfs /tmp \
 --ro-bind "$compiler" /rust --ro-bind "$python" /py --ro-bind "$geo" /geo \
 --ro-bind "$kit/adapter" /adapter --ro-bind "$kit/originals" /kit --ro-bind "$kit/expected" /expected \
 --ro-bind "$kit/game" /source --ro-bind "$kit/checks/scripts" /source/scripts --chdir /source \
 --ro-bind "$kit/verify" /verify --ro-bind "$kit/NOTICES.txt" /NOTICES.txt \
 --bind "$target" /build "${args[@]}" \
 --setenv HOME /tmp --setenv LC_ALL C.UTF-8 --setenv CARGO_HOME /cache --setenv CARGO_TERM_COLOR never \
 --setenv CARGO_TARGET_DIR /build --setenv CARGO_NET_OFFLINE true --setenv CARGO_BUILD_JOBS 2 \
 --setenv PYTHONPATH /geo:/adapter --setenv PYTHONDONTWRITEBYTECODE 1 --setenv PROJ_NETWORK OFF \
 --setenv OPENBLAS_NUM_THREADS 1 --setenv PATH /tools:/rust/bin:/py/bin:/usr/bin \
 -- /bin/bash /verify/steps.sh "$mode"

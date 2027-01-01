#!/bin/bash
# Local overlay on the verified earlier build and its qualified toolchain.
set -euo pipefail
umask 077
study=$(cd "$(dirname "$0")/.." && pwd -P)
mode=$1
target=$2
out=$3
compiler=$RC_RUST
python=$RC_PYTHON
geo=$RC_GIS
kit=$FG
case "$mode" in desktop|web|check-local) ;;*)exit 2;;esac
test ! -e "$out"
mkdir -p "$out" "$target"
target=$(cd "$target" && pwd -P)
out=$(cd "$out" && pwd -P)
args=(--dir /pack --ro-bind "$RC_REGISTRY" /cache/registry --ro-bind "$RC_BINDGEN" /tools/wasm-bindgen-130
  --bind "$out" /out --ro-bind "$study/tools/steps.sh" /steps.sh --ro-bind "$study/report/NOTICE.txt" /study.txt)
pack="$RC_VERIFIED/pack"
(cd "$pack";sha256sum -c "$study/baseline/pack-sha256.txt")
cmp "$study/pack/RustCity.plan" "$pack/RustCity.plan"
for f in "$pack/"*;do
  name=$(basename "$f")
  case "$name" in RustCity.land|RustCity.streets) f="$study/pack/$name";;esac
  args+=(--ro-bind "$f" "/pack/$name")
done
for name in layers.bin thresholds.tsv;do args+=(--ro-bind "$study/pack/$name" "/pack/$name");done
args+=(--symlink /pack /maps --setenv RUSTCITY_SCENES /pack)
for path in Cargo.toml Cargo.lock src examples window/Cargo.toml window/Cargo.lock;do diff -qr "$study/source/$path" "$kit/game/$path";done
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
 --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
 --symlink /usr/bin/gcc /etc/alternatives/cc --dev /dev --proc /proc --tmpfs /tmp \
 --ro-bind "$compiler" /rust --ro-bind "$python" /py --ro-bind "$geo" /geo \
 --ro-bind "$kit/adapter" /adapter --ro-bind "$kit/originals" /kit --ro-bind "$kit/expected" /expected \
 --ro-bind "$study/source" /source --ro-bind "$kit/checks/scripts" /source/scripts --chdir /source \
 --ro-bind "$kit/verify" /verify --ro-bind "$kit/NOTICES.txt" /NOTICES.txt \
 --bind "$target" /build "${args[@]}" \
 --setenv HOME /tmp --setenv LC_ALL C.UTF-8 --setenv CARGO_HOME /cache --setenv CARGO_TERM_COLOR never \
 --setenv CARGO_TARGET_DIR /build --setenv CARGO_NET_OFFLINE true --setenv CARGO_BUILD_JOBS 2 \
 --setenv PYTHONPATH /geo:/adapter --setenv PYTHONDONTWRITEBYTECODE 1 --setenv PROJ_NETWORK OFF \
 --setenv OPENBLAS_NUM_THREADS 1 --setenv PATH /tools:/rust/bin:/py/bin:/usr/bin \
 -- /bin/bash /steps.sh "$mode"

#!/bin/bash
# Isolated, CPU only. No compiled test programme goes to the playable branch.
set -euo pipefail
umask 077
if git rev-parse --show-toplevel >/dev/null 2>&1;then echo 'Run in the private study' >&2;exit 2;fi
for p in "$RC_VERIFIED/pack/LongyearCity.plan" "$RC_PRIOR/RustCity-reconsider-28.play" pack/RustCity.streets source/src/lib.rs evidence/journals/LongyearCity-reconsider-28.play;do test -s "$p";done
test -x "$RC_RUST/bin/rustc"
test -x "$RC_NODE"
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
    --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
    --symlink usr/bin /bin --symlink /usr/bin/gcc /etc/alternatives/cc \
    --proc /proc --dev /dev --tmpfs /tmp --setenv PATH /rust/bin:/usr/bin \
    --setenv HOME /tmp --setenv LC_ALL C.UTF-8 --ro-bind "$RC_RUST" /rust \
    --ro-bind "$RC_NODE" /node --ro-bind "$PWD/source/fixtures" /fixtures \
    --ro-bind "$PWD/source/src" /src --ro-bind "$PWD/tools" /tools \
    --ro-bind "$RC_VERIFIED/pack" /pack --ro-bind "$PWD/pack" /lab/pack \
    --ro-bind "$RC_PRIOR" /prior --ro-bind "$PWD/evidence/journals" /lab/evidence/journals \
    --chdir /tmp -- bash -euc '
        rustc -V; /node -v
        sha256sum /pack/{RustCity,LongyearCity}.{plan,streets} /lab/pack/RustCity.streets
        opts=(--edition=2021 -O -C overflow-checks=yes -C panic=abort)
        for target in x86_64-unknown-linux-gnu wasm32-unknown-unknown; do
            r=(rustc "${opts[@]}" --target "$target")
            "${r[@]}" --crate-name rustcity --crate-type=rlib /src/lib.rs -o /tmp/librustcity.rlib
            app=(-o /tmp/check)
            if [[ $target == wasm* ]];then app=(--crate-type=cdylib -o /tmp/check.wasm);fi
            "${r[@]}" /tools/portable.rs --extern rustcity=/tmp/librustcity.rlib "${app[@]}"
        done
        /node /tools/portable.js
    '

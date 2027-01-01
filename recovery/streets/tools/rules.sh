#!/bin/bash
# Optional paired and speed controls from the root of a recovered private study.
set -euo pipefail
umask 077
test -s source/src/lib.rs
test -s source/fixtures/buildings-v1.tsv
test -s pack/RustCity.streets
test -s "$RC_VERIFIED/pack/LongyearCity.streets"
test -x "$RC_RUST/bin/rustc"
if git rev-parse --show-toplevel >/dev/null 2>&1; then echo 'Choose a private directory outside Git' >&2;exit 2;fi
out=$1
mkdir -m 700 "$out"
out=$(cd "$out" && pwd -P)
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
 --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
 --symlink usr/bin /bin --symlink /usr/bin/gcc /etc/alternatives/cc \
 --proc /proc --dev /dev --tmpfs /tmp --setenv PATH /rust/bin:/usr/bin \
 --setenv HOME /tmp --setenv LC_ALL C.UTF-8 --ro-bind "$RC_RUST" /rust \
 --ro-bind "$PWD/source/fixtures" /fixtures \
 --ro-bind "$PWD/source/src" /src --ro-bind "$PWD/tools" /tools \
 --ro-bind "$RC_VERIFIED/pack" /pack --ro-bind "$PWD/pack/RustCity.streets" /pack/RustCity.streets \
 --ro-bind "$PWD/pack/RustCity.plan" /pack/RustCity.plan \
 --bind "$out" /results --chdir /results -- bash -euc '
     rustc -Vv > compiler.txt
     sha256sum /pack/{RustCity,LongyearCity}.{plan,streets} > inputs.sha256
     opts=(--edition=2021 -C overflow-checks=yes -O)
     rustc "${opts[@]}" --crate-name rustcity --crate-type rlib /src/lib.rs -o /tmp/librustcity.rlib
     for f in branches speed;do
        rustc "${opts[@]}" "/tools/$f.rs" --extern rustcity=/tmp/librustcity.rlib -o "/tmp/$f"
     done
     /tmp/branches > branches.log
     /tmp/branches long > long.log
     /tmp/speed > timing.tsv
     sha256sum *.play first.tsv days.tsv people.tsv branches.log > consistent.sha256
   '

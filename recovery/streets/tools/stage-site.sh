#!/usr/bin/env bash
# Local only. Produces one fresh playable folder. Nothing is sent or committed.
set -euo pipefail
umask 077
test "$#" = 3 || { echo 'Use stage-site.sh current|pr-3 game-directory new-output-directory' >&2; exit 2; }
lab=$(cd "$(dirname "$0")/.." && pwd -P)
game=$(cd "$2" && pwd -P)
test -s "$game/RustCity.html"
test -d "$RC_VERIFIED/pack"
test -x "$RC_PYTHON/bin/python3"
test -d "$lab/cards/$1"
mounts=()
profile=()
verify=()
case "$1" in
    current)
        test -f "$game/BUILD.sha256" && test -s "$game/NOTICES.txt"
        mounts+=(--ro-bind "$lab/pack/RustCity.streets" /pack/RustCity.streets
                 --ro-bind "$lab/pack/RustCity.land" /pack/RustCity.land)
        ;;
    pr-3)
        test -s "$game/linux/NOTICES.txt"
        profile=(pr-3)
        verify=(--pr-3)
        ;;
    *) exit 2;;
esac
mkdir "$3"
dest=$(cd "$3" && pwd -P)
if git -C "$dest" rev-parse --show-toplevel >/dev/null 2>&1;then
    echo 'Use a separate staging area, never the Git worktree.' >&2
    exit 1
fi
bwrap --die-with-parent --unshare-all --clearenv --new-session \
    --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
    --dev /dev --proc /proc --tmpfs /tmp --setenv HOME /tmp --setenv PATH /py/bin:/usr/bin \
    --setenv LC_ALL C.UTF-8 --setenv PYTHONDONTWRITEBYTECODE 1 --ro-bind "$RC_PYTHON" /py \
    --ro-bind "$lab/tools" /lab/tools --ro-bind "$lab/pack" /lab/pack \
    --ro-bind "$lab/cards/$1" /cards \
    --ro-bind "$RC_VERIFIED/pack" /pack "${mounts[@]}" \
    --ro-bind "$game" /game --bind "$dest" /out --chdir /lab \
    -- python3 tools/public.py "${profile[@]}"
(cd "$dest" && sha256sum --quiet -c SHA256SUMS)
"$RC_PYTHON/bin/python3" -IB "$lab/tools/check_site.py" "$dest" "$game/RustCity.html" "${verify[@]}"

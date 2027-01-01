#!/usr/bin/env bash
# Inside check-ui.sh. Never attach to a running X server.
set -euo pipefail
umask 077
[[ $DISPLAY == :89 && $PWD == /game && $HOME == /tmp && ! -e /tmp/.X11-unix ]]
mkdir -m 700 /tmp/run
/usr/lib/xorg/Xorg "$DISPLAY" -noreset -nolisten tcp -config /work/xorg.conf -logfile /out/x.log \
    -novtswitch -sharevts > /out/xboot.log 2>&1 &
xp=$!
trap 'kill "$xp" 2>/dev/null || true' EXIT
for _ in $(seq 1 120); do
    if xdpyinfo >/tmp/display 2>/dev/null; then break; fi
    kill -0 "$xp"
    sleep .1
done
grep 'dimensions:.*1280x800' /tmp/display
if [[ $1 == web-phone || $1 == web-pages || $1 == web-taps || $1 == web-cards || $1 == web-retry ]];then
    python3 -uB /work/pages.py "$1" 2>&1 | tee /out/observe.log
elif [[ $1 == webstay || $1 == webreturn ]];then
    # Preserve the earlier sequence intact. Change only the study slot and
    # insert a camera-only visit before switching to the established controls.
    name=unprompted
    if [[ $1 == webreturn ]];then name=returning-RustCity;fi
    sed -e 's/rustcity-island.play/street-study-island.play/g' \
        -e 's/"rustcity-"+("valley"/"street-study-"+("valley"/g' \
        -e '/^                sequence(v, args.case)$/i\                v.input("n"); v.input("4","RUSTCITY_MODEL edition=1"); v.input("c"); v.input("o"); frames(v,6)' \
        /work/check_browser.py > /tmp/morning.py
    PYTHONPATH=/work python3 -uB /tmp/morning.py /game/RustCity.html "/out/$1" "$name" \
        --width 1152 --height 720 --settle 5500 2>&1 |tee /out/observe.log
elif [[ $1 == native-morning ]];then
    sed -e 's/rustcity-island.play/street-study-island.play/g;s/rustcity-valley.play/street-study-valley.play/g' \
        -e '/^    morning(.RustCity.)$/i\    key("n"); key("6","RUSTCITY_MODEL edition=3"); key("o"); frames(6)' \
        /work/observe_mornings.py > /tmp/morning.py
    PYTHONPATH=/work python3 -uB /tmp/morning.py /game/rustcity-window native-morning 2>&1 |tee /out/observe.log
elif [[ $1 == web* ]];then
    python3 -uB /work/web.py /game/RustCity.html "$1" 2>&1 |tee /out/observe.log
else
    python3 -uB /work/play.py /game/rustcity-window "$1" 2>&1 |tee /out/observe.log
fi

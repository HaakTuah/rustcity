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
if [[ $1 == native-morning ]]; then
    python3 -uB /work/observe_mornings.py /game/rustcity-window native-morning 2>&1 | tee /out/native.log
elif [[ $1 == native ]]; then
    python3 -uB /work/check_native.py /game/rustcity-window native directory journeys 2>&1 | tee /out/native.log
    python3 -uB /work/read_directory.py /out/native | tee /out/colours.log
else
    width=1152
    height=720
    if [[ $1 == compact ]]; then
        width=768
        height=900
    elif [[ $1 == minimum ]]; then
        width=748
        height=700
    fi
    python3 -uB /work/check_browser.py /game/RustCity.html "/out/$1" "$1" \
        --width "$width" --height "$height" --settle 5500 2>&1 | tee /out/browser.log
fi

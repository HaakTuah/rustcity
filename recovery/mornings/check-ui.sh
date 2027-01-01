#!/usr/bin/env bash
# Observe only a new local display inside the network-isolated test environment.
set -euo pipefail
umask 077
kit=$(cd "$(dirname "$0")" && pwd -P)
base=$(cd "$kit/.." && pwd -P)
run=${RC_RUN:-"$base/private-runs"}
run=$(cd "$run" && pwd -P)
if [[ $run == "$kit" || $run == "$kit/"* ]] || git -C "$run" rev-parse --show-toplevel >/dev/null 2>&1; then
    echo 'Choose a private RC_RUN outside this kit and outside version control.' >&2
    exit 2
fi
python=${RC_PYTHON:?Set RC_PYTHON to an absolute Python prefix}
test -x "$python/bin/python3"
test -d "$run/receipts/exact"
test -d "$run/receipts/social"
case "${1:-}" in
    native|native-morning)
        product=${RC_WINDOW:-"$run/desktop/rustcity-window"}
        mesa=${RC_MESA:-"$base/build/mesa/unpack/usr"}
        icd="$mesa/share/vulkan/icd.d/lvp_icd.json"
        test -r "$icd"
        test -x "$product"
        extra=(--ro-bind "$mesa" /mesa --setenv VK_ICD_FILENAMES /mesa/share/vulkan/icd.d/lvp_icd.json
            --setenv LD_LIBRARY_PATH /mesa/lib/x86_64-linux-gnu --setenv WGPU_BACKEND vulkan
            --ro-bind "$product" /game/rustcity-window)
        ;;
    neighbours|week|returning-RustCity|returning-LongyearCity|unprompted|RustCity|LongyearCity|directory-RustCity|directory-LongyearCity|social-RustCity|social-LongyearCity|compact|minimum|fly|occlusion|payday|second|choice|boot)
        product=${RC_WEB:-"$run/web/RustCity.html"}
        node_bin=${RC_NODE:-$(command -v node)}
        test -f "$product"
        test -x /usr/bin/chromium
        extra=(--ro-bind "$node_bin" /tools/node --setenv PLAYWRIGHT_NODEJS_PATH /tools/node
            --ro-bind /etc/chromium.d /etc/chromium.d --ro-bind "$product" /game/RustCity.html)
        ;;
    *)
        echo "Choose neighbours, week, returning-TOWN, unprompted, native-morning, native, RustCity, LongyearCity, directory-TOWN, social-TOWN, compact, minimum, fly, occlusion, payday, second, choice or boot." >&2
        exit 2 ;;
esac
test -x /usr/lib/xorg/Xorg
dest=$(mktemp -d "$run/visible-$1.XXXXXX")
printf 'Private test output %s\n' "$dest"
sha256sum "$product" | cut -d ' ' -f1 >"$dest/product.sha256"
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
    --ro-bind /usr /usr --ro-bind /etc/fonts /etc/fonts --ro-bind "$python" /py \
    --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
    --dev /dev --proc /proc --tmpfs /tmp --dir /var/log --dir /var/lib/xkb --dir /var/run \
    --ro-bind "$kit/verify" /work --bind "$dest" /out \
    --ro-bind "$run/receipts/exact" /out/exact --ro-bind "$run/receipts/social" /out/social --ro-bind "$run/receipts/mornings" /spot \
    "${extra[@]}" --chdir /game \
    --setenv PYTHONDONTWRITEBYTECODE 1 --setenv HOME /tmp --setenv LC_ALL C.UTF-8 \
    --setenv DISPLAY :89 --setenv XDG_RUNTIME_DIR /tmp/run --setenv LIBGL_ALWAYS_SOFTWARE 1 \
    --setenv GALLIUM_DRIVER llvmpipe --setenv LP_NUM_THREADS 3 --setenv PATH /py/bin:/tools:/usr/bin \
    -- /bin/bash /work/draw.sh "$1"

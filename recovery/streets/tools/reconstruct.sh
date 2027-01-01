#!/bin/bash
# Run from a fresh, privately recovered study directory. Do not run on unreviewed sources.
set -euo pipefail
umask 077
test -e tools/foundation.py && test -e SOURCE.sha256
test ! -e pack && test ! -e variants
test -d "$RC_ORIGINAL" && test -x "$RC_HEADLESS/mornings"
test -s "$RC_VERIFIED/pack/RustCity.glb" && test -s "$RC_PRIOR/RustCity-own.tsv"
if git rev-parse --show-toplevel >/dev/null 2>&1; then echo 'Keep local data outside Git.' >&2; exit 2; fi
sha256sum -c --quiet SOURCE.sha256
if [[ ! -e source ]]; then
  cp -r "$FG/game" source
  patch -s -p1 --fuzz=0 < study.patch
fi
for f in check_browser.py read_directory.py xorg.conf observe_mornings.py;do
  test -f tests/verify/"$f" || cp "$FG/verify/$f" tests/verify/
done
(cd "$RC_VERIFIED/pack";sha256sum -c --quiet "$OLDPWD/baseline/pack-sha256.txt")
sha256sum -c --quiet evidence/roads-source.sha256
mkdir variants
# One new namespace. No network or writable access to the input packs.
exec bwrap --die-with-parent --unshare-all --new-session --clearenv \
  --ro-bind /usr /usr --symlink usr/lib /lib --symlink usr/lib64 /lib64 --symlink usr/bin /bin \
  --dev /dev --proc /proc --tmpfs /tmp \
  --ro-bind "$RC_PYTHON" /py --ro-bind "$RC_GIS" /geo \
  --ro-bind "$RC_ORIGINAL" /flight --ro-bind "$RC_HEADLESS" /headless --ro-bind "$FG" /final \
  --ro-bind "$RC_VERIFIED" /data --ro-bind "$RC_PRIOR" /prior \
  --bind "$PWD" /lab --chdir /lab --setenv LC_ALL C.UTF-8 --setenv PATH /py/bin:/usr/bin \
  --setenv HOME /tmp --setenv PYTHONPATH /lab/tools:/geo:/final/adapter \
  --setenv PYTHONDONTWRITEBYTECODE 1 --setenv OPENBLAS_NUM_THREADS 1 --setenv PROJ_NETWORK OFF \
  -- bash -euc '
    python3 tools/foundation.py > evidence/foundation.log
    python3 tools/streets.py > evidence/streets.log
    /headless/rustcity export-routes pack/RustCity.plan pack/RustCity.streets > evidence/routes.tsv
    python3 tools/compile.py --cold
    sha256sum pack/* > evidence/built.sha256
    python3 tools/compile.py
    sha256sum --quiet -c evidence/built.sha256
    mkdir /tmp/worlds /tmp/days
    cp pack/RustCity.{plan,streets} /data/pack/LongyearCity.{plan,streets} /tmp/worlds/
    (cd /tmp/days && /headless/mornings /tmp/worlds) > evidence/mornings.log
    cp /tmp/days/RustCity*.tsv evidence/
    cp -R /tmp/days evidence/journals
    python3 tools/audit.py
    python3 tools/heights.py > evidence/heights.log
    python3 tools/nave.py
    python3 tools/holdout.py > evidence/holdout.log
    python3 tools/incremental.py > evidence/incremental.log
    sha256sum --quiet -c evidence/built.sha256
    cp /data/pack/{FlightKit.md,_Lisens_License.txt} ./
    cp report/NOTICE.txt ./
  '

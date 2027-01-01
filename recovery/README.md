# Recover RustCity from pinned source

[Handover and open work](../HANDOVER.md) · [Base build](mornings/README.md) · [Branch controls](streets/report/Branch-design.md) · [Individual replay](streets/report/Replay.md) · [Browser delivery](streets/report/Pages.md)

This checkpoint leaves the original game tree unchanged. It preserves the household build helpers in `mornings/` and the street overlay, checks and browser launcher sources in `streets/`. The patch modifies the Bevy presentation, with no edits to the Rust rule library. The experimental graph is a separate input. Reconstruct outside Git on an isolated machine. Do not run a downloaded script without reviewing it. Source recovery alone does not resume development or publish a product.

## Without any settlement files

The dependency-free headless controls in the [project root](../README.md) still work independently of the mapped window. Use a Rust toolchain supporting edition 2021. The recorded builds used Rust 1.101.0. From the repository root, run these directly when authorised.

```sh
cargo run --release --locked --offline --example replay_session -- --sample
cargo test --release --locked --offline --test portable_session
cargo run --release --locked --offline --manifest-path play/Cargo.toml -- island 20261205 130 evening --view 080
cargo run --release --locked --offline --manifest-path play/Cargo.toml -- island 20261205 130 bikes evening --view 080
```

The full Bevy suite needs two complete settlement packs. Preserve the expected refusal when either is absent. The [non-rendering comparison](streets/tools/portable.rs) and [host](streets/tools/portable.js) also need the right map pairs and generated journals.

## Prepare a fresh directory

Use this revision for `REPO`. Use a read-only checkout of `gh-pages` at `bbe097ccad872180307e3faa047b5d6c57480eca` for `PAGES`. Have both named source commits below in your local Git object store. Use absolute paths and a fresh `WORK` outside all repositories.

```sh
set -eu
umask 077
GAME=b417233164fd963c3fe8b6899737c7fbf67887cb
SETUP=2abcf9f84a1f6e58bc54f054d5b22f0893ba8f1a
test "$(git -C "$REPO" rev-parse "$GAME^{tree}")" = 1d7d90304ffd939bbbcee6510d302564c594f1f0
test "$(git -C "$PAGES" rev-parse HEAD)" = bbe097ccad872180307e3faa047b5d6c57480eca
(cd "$REPO/recovery" && sha256sum -c --quiet FILES.sha256)
mkdir "$WORK/base"
mkdir "$WORK/base/game" "$WORK/base/checks"
git -C "$REPO" archive "$GAME" | tar -x -C "$WORK/base/game"
git -C "$REPO" archive "$SETUP" scripts/test-game.sh scripts/test-window.sh scripts/check-boundary.py | tar -x -C "$WORK/base/checks"
python3 -IB - "$PAGES/credits.txt" "$WORK/base/NOTICES.txt" <<'PY'
import hashlib, pathlib, sys
credits = pathlib.Path(sys.argv[1]).read_bytes()
notices = credits[credits.index(b'RustCity | third-party credits and notices'):]
if hashlib.sha256(notices).hexdigest() != 'b360b35e898f7e7c70d644f881bc5bc0647636bce26224823931c55c3418a4c7':
    raise SystemExit('Software notice block changed')
with open(sys.argv[2], 'xb') as file:
    file.write(notices)
PY
```

The [earlier notice collector](https://github.com/HaakTuah/rustcity/blob/db7135ca31e74ce7117616f86f6ded962a00fbe8/packaging/notices.py) remains available. Always keep the original map licence and data credits with derived products. Neither checksums nor this procedure confer rights to redistribute inputs.

## Complete an authorised reconstruction

1. Supply the ten original files under `$WORK/base/originals/FlightKit`. Check [the input manifest](mornings/expected/original.sha256) relative to `$WORK/base`. There should now be 154 files in `base`, including 140 in `game` and three in `checks`.
2. Use the verified preceding overlay directory as `PREVIOUS`. Obtain the restricted JSON supplement and its SHA-256 through the existing authorised recovery channel. They contain the inventory, source-specific substitutions and restricted notes. Reusable source is here. Files ending in `.in` are deliberately incomplete templates. Do not weaken the staging guard or treat missing data as empty.
3. Review [restore.py](restore.py). It applies verified line replacements in memory, writes only into a new tree, checks every file and does not execute recovered code. Run these checks before reading the resulting instructions.

```sh
(cd "$WORK/base" && sha256sum --quiet -c "$REPO/recovery/mornings/expected/original.sha256")
(cd "$PREVIOUS" && sha256sum --quiet -c SOURCE.sha256)
python3 -IB "$REPO/recovery/restore.py" "$WORK/base" "$PREVIOUS" "$SUPPLEMENT" "$DIGEST" "$WORK/rebuilt"
export FG="$WORK/rebuilt/mornings"
LAB="$WORK/rebuilt/streets"
(cd "$FG" && sha256sum --quiet -c SHA256SUMS)
(cd "$LAB" && sha256sum --quiet -c SOURCE.sha256)
```

Expect 194 files plus the base manifest and 93 files plus the street manifest. The latter adds 38 files and revises ten over the previous 55. The actual `study.patch` is unchanged, SHA-256 `cb376296bcd4c96bd18cef5a15632c0be3fc6a6cc9ab150cce40483f0a53f765`. The original instructions inside those kits describe an earlier point in time. Consult the [handover](../HANDOVER.md) and current approvals before acting.

## Reproduction sequence for the next authorised pass

Follow the [base requirements](mornings/README.md). Set `RC_RUN` to a new empty absolute path and supply `RC_RUST`, `RC_REGISTRY`, `RC_BINDGEN`, `RC_PYTHON` and `RC_GIS`. The street work also needs SciPy, Shapely 2.1, pyproj and NumPy. Use `RC_MESA` and `RC_NODE` for the display and target checks. Use Python with assertions enabled.

```sh
(cd "$FG" && bash run.sh derive && bash run.sh receipts && bash run.sh headless)
export RC_VERIFIED="$RC_RUN/data"
export RC_HEADLESS="$RC_RUN/headless"
export RC_PRIOR="$RC_RUN/receipts/mornings"
cd "$LAB"
(cd "$RC_VERIFIED/pack" && sha256sum --quiet -c "$LAB/baseline/pack-sha256.txt")
sha256sum --quiet -c evidence/roads-source.sha256
bash tools/reconstruct.sh
bash tools/rules.sh evidence/paired-3
bash tools/portable.sh
"$RC_HEADLESS/replay_session" pack/RustCity.plan pack/RustCity.streets 1 < evidence/journals/RustCity-reconsider-28.play
"$RC_HEADLESS/replay_session" pack/RustCity.plan pack/RustCity.streets 1 < evidence/journals/RustCity-together-80.play
```

Before the road check, set `RC_ORIGINAL` to the complete, verified external FlightKit including the survey inputs. Stage the eight dated NVDB responses in `refs/roads`. The recovered `tools/fetch-public.sh` has a separate, explicit `roads` mode for an empty destination. Do not replace a failed digest with today's result. The geographic inputs, optional imagery, toolchains and registry caches travel separately. Photographs are unnecessary for the game. Keep the optional projection output separate.

For a mapped build use `bash tools/build.sh check-local "$WORK/target" "$WORK/check"` followed by `desktop` and `web` with distinct fresh output directories. Keep the stock household run separate. Inspect the staging procedure, review the six game frames and run the [site checks](streets/report/Pages.md) on each product. `tools/frames.py` restores pinned frames from the Pages checkout. The staging code writes a local directory. It never pushes.

## Interpret the checks

- The [paired controls](streets/tools/branches.rs) preserve orders, first differences and person-level outcomes through seven days. Compare deterministic outputs across runs. Timings vary.
- [Replay](streets/tools/replay_cases.py) pins the previously delivered Linux executable. It checks 176 invocations, 126 days and 296 changed person-days. Copy the matching revised island plan and streets alongside the original valley inputs when assembling that product. Use the direct commands above for a fresh build.
- Two recorded [cross-target runs](streets/report/Portable.md) each matched 1,455 observations, with 135 restores on Wasm and all 500 people observed every time. The logs matched SHA-256 `60172892bb57ebafd7ab79f49990104353bd959229aa174d1c32d99060328d3a`. Both targets share the same rules. This leaves common mistakes and actual rendering untested.
- Test the actual client separately. The existing [WebGL and touch checks](streets/tests/verify/pages.py) run in Chromium. Real phones, recognition and acceptance remain open.

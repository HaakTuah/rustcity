# Keeping RustCity playable in a browser

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

**[Current game](https://haaktuah.github.io/rustcity/)** · **[Household preview](https://haaktuah.github.io/rustcity/pr-3/)** · [A morning in three pictures](https://haaktuah.github.io/rustcity/#morning) · [Public files](https://github.com/HaakTuah/rustcity/tree/gh-pages)

These are the two browser builds checked on 31 December 2026. This record grants no deployment authority.

## What is running

| Address | Source and maps | Wasm SHA-256 | SHA-256 of SHA256SUMS |
|---|---|---|---|
| Root | Street experiment over b4172331, 10 game inputs | dfa65de42c2ea1942cbd9012a7c02be0e46fab6ab8792552f66e044df7ae6196 | 6a4b84b2c9af14ae12357742e388a7b5a7063140d28eee9bc34023bddc2954b9 |
| pr-3/ | b4172331 household client, 8 original game inputs | 12795aaac367cc697442f6bc482efe8af14459903cbc5f1f0d1c96f8b74cbe27 | b248a32d004cd293d8bf9c3642263595f2de0e8de295e3e640f1c95c1eb77070 |

Branch history preserves the [first playable](https://github.com/HaakTuah/rustcity/actions/runs/53017780357), [phone fixes](https://github.com/HaakTuah/rustcity/actions/runs/53019274290) and [PR preview](https://github.com/HaakTuah/rustcity/actions/runs/53020374812). The [illustrated start](https://github.com/HaakTuah/rustcity/actions/runs/53025204190) at bbe097ccad872180307e3faa047b5d6c57480eca keeps the same two game binaries and map offers as f1b7646d. Two older root modules and one PR module remain available for cached pages. The active manifests describe only the files their versions use. The root's graph and graphics differ from the PR. The PR's 140 tracked game files match the tested Mornings kit's corresponding files at tree 1d7d90304ffd939bbbcee6510d302564c594f1f0.

## If 3D is unavailable

The [current example](https://haaktuah.github.io/rustcity/#morning) and [PR example](https://haaktuah.github.io/rustcity/pr-3/#morning) each show a morning in Røst in three real game views. They open without booting Bevy, creating a save or fetching any game parts. Choose a view to read a short caption and tap the picture for full resolution. Choose **Play in 3D** to load your own game. The regular URL automatically shows this guide if the initial WebGL 2 or decompression check fails. Download errors offer a retry. This helps people see the outcome even in an embedded browser that cannot render the game. The illustrated views have no running world.

There are 18 files in each staged folder, including the empty marker. After the build completed, all 34 active HTTP responses and three older modules matched individually, without authentication. The six PNGs come from clean play under the local version of each route at 1152 × 720. The export checks every image digest and allows only IHDR, IDAT and IEND data. The normal supported mobile route fetched no screenshots during the test. The illustrations never come from a player's save.

## Saving

The two builds use separate storage names. GitHub Pages projects under the same host share a browser origin. Browser storage is a convenience, not a secure vault. Never store credentials or sensitive information in these saves. Loading a new build does not import saves from a file URL or a different browser. The current town is local to that running tab. Leave it paused before closing and use the game's save controls. Do not silently translate old saves to a different graph.

The root and preview are separate products on gh-pages. GitHub deploys that branch automatically. Building a source revision alone does not publish it.

## Repeat one release check

Read RECOVER.md first. Work in the recovered private street workspace. Set the local environment described there and give the two verified product folders as STREET and M. Use empty output paths. The first command takes the last web build from STREET and checks its recorded hash. The second supports only the earlier verified PR client. Refresh the reference digest intentionally if the PR changes and then rerun all checks.

```sh
# Use a read-only checkout of bbe097ccad872180307e3faa047b5d6c57480eca for PAGES.
test "$(git -C "$PAGES" rev-parse HEAD)" = bbe097ccad872180307e3faa047b5d6c57480eca
python3 -IB tools/frames.py "$PAGES" cards
mkdir -p launch
bash tools/stage-site.sh current "$STREET" launch/candidate
bash tools/stage-site.sh pr-3 "$M" launch/households
export RC_WEB="$PWD/launch/candidate/index.html"
unset RC_SPOT
for mode in web-cards web-pages web-phone web-taps web-retry
do
    bash tests/show.sh "$mode"
done
export RC_WEB="$PWD/launch/households/index.html"
export RC_SPOT="$M/evidence/mornings"
for mode in web-cards web-pages web-phone web-taps web-retry
do
    bash tests/show.sh "$mode"
done
```

The staging process uses only the expected HTML, Wasm, bindings, reviewed controls, six allowlisted game views split across both editions, attribution, original licence and game map files. It requires every map member in the offer to occur verbatim inside the matching Wasm. It checks GLB node names and absence of textures, validates the compressed map archive, looks for selected sensitive strings and refuses extra files. Inspect new source, output assets, licences and entitlements as well. A text scan cannot make that decision alone.

In a clean checkout of the current gh-pages head, copy only the corresponding manifest files and SHA256SUMS under the correct path. Preserve other previews and allow clients using the last index to finish loading. Check the diff, the current lease and stop conditions, registry terms and review limits. A normal fast-forward push to gh-pages is enough. Recheck the deployed SHA and workflow outcome and then compare unauthenticated live responses.

```sh
python3 -IB tools/check_site.py launch/candidate "$STREET/RustCity.html" --live
python3 -IB tools/check_site.py launch/households "$M/RustCity.html" --pr-3 --live
```

The offline checks require an exact file set in a fresh stage. The live checks exclude the empty .nojekyll build marker. Each current response was compared byte for byte. The root and preview passed the local WebGL replay at their actual nested paths. With WebGL disabled, both editions passed at 320 × 568, 390 × 844, 844 × 390 and 1152 × 720. The tests checked captions, full-size links, credits, no save, retry and the missing-gzip path. Phone emulation exercised the controls at 390 × 844 and 844 × 390, including the map change, and repeated a three-visit journey using touch events on a high-density viewport. Keyboard and touch each produced exactly the appropriate direct save. No physical phone or iOS Safari was tested. A recent WebGL 2 browser, gzip DecompressionStream and enough address space for the uncompressed client are required.

## Interrupted download

I tested both staged builds again after deployment with the [same isolated browser driver](../tests/verify/pages.py). Each new browser context had a known home 23 journal in its matching slot and a marker in the other edition's slot. I made the isolated server return a short response for a single game part. The user saw an interrupted download and an illustrated example. No scene started. **Try again** requested all eight parts, started the real town and allowed **Load**. Both games reopened the correct resident in home 23 at 07:00. I opened the history, confirmed a save and compared the exact stored string. The journal and the other slot were unchanged. A browser can reuse a successful part from its cache. This exercise establishes recovery under one controlled interruption. It cannot guarantee recovery from operating system memory pressure or eviction of browser storage.

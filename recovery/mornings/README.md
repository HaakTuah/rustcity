# Rebuild the household client

These instructions apply to the assembled base kit. Recreate the Bevy game on a disposable Linux x86-64 machine. Supply the geographic inputs separately. Preserve the attributions in FlightKit.md, _Lisens_License.txt, the font terms and NOTICES.txt. No real household identity, access or cycling rights are implied.

## Sources

- Use the 140 game files at b417233164fd963c3fe8b6899737c7fbf67887cb with an empty game/scripts mount.
- The three test scripts from setup draft #4 at `2abcf9f84a1f6e58bc54f054d5b22f0893ba8f1a` are in **checks/scripts**. That proposal pins agent-core `dbdd310c4a9e29902a3108c04c8e840ea5092a02`. This is a build kit. It carries neither the full agent-core installation nor a Git checkout. The checks that these scripts run belong to RustCity.
- Input digests are under expected. The adapter derives the two settlement packs outside version control.
- The original synthetic browser control remains in the game source for regression testing. The playable page produced by this kit uses the Rust and Bevy window crate. It draws both settlements in WebGL 2 with a single simulation. Its loader supplies the local startup screen and credits.

## Prepare a private workspace

The tools and third-party registry cache are external. This is an offline recipe with prequalified dependencies. No command here installs anything or requests network access. First verify the archive contents. Use a new output directory for each independent build. Never point the build at a general home directory or shared writable cache.

```sh
cd RustCity-rebuild
sha256sum -c SHA256SUMS
umask 077
export RC_RUN="$(mktemp -d)"
```

Set all RC_ paths as described in the recovery instructions.

- Tested on Debian 13 using Bash, coreutils, Git, bubblewrap with unprivileged namespaces, the C linker and Linux X11 and Vulkan libraries. Use a fresh environment with no credentials. The scripts mount tool roots, code, data and package sources read-only. Only the selected run directory is used for durable output. If isolation is unavailable, use a suitable disposable computer.
- RC_RUST is a self-contained Rust 1.101.0 toolchain with Cargo, Clippy, rustfmt and the Linux and wasm32-unknown-unknown standard libraries. RC_BINDGEN is the wasm-bindgen 0.2.130 executable. SHA-256 for this CLI was `ca4df773020dae87d92b9eadb2b85412bea7a9cf6318ab9999dd119fd9f46931`.
- RC_PYTHON is a Python 3.12.14 prefix with NumPy 2.3.5, certifi 2026.10.19, Pillow 13.0.0 and Playwright 1.62.0. RC_GIS contains pyproj 3.7.2 and Shapely 2.1.2 with their bundled libraries. The two wheel digests are under **expected**. Network-based projection data is disabled.
- For the optional graphical verification use the Xorg dummy driver, xdpyinfo, XTest, Chromium 156 at /usr/bin/chromium, Node 26.15.1 and Mesa software Vulkan with **share/vulkan/icd.d/lvp_icd.json**. Each run creates a separate private display. It never attaches to an existing desktop.

## Derive and test

```sh
bash run.sh derive
bash run.sh receipts
bash run.sh headless
bash run.sh rate
bash run.sh check
bash run.sh check-local
```

Derivation first checks the originals. It generates both world packs and checks fourteen output digests including both route exports. The controls use the real plan and graph with full routines before advancing. Missing models, missing connections and source mismatches are errors. Check the original Røst route in Home 106. Liv 213 travels 2,645.521 metres on streets plus 37.4524 metres on access links. She leaves at 08:00 and arrives at 09:30 walking or 08:45 cycling.

The receipt programs record individual wages, actions, feelings and wallets. They check both jobs, schedule changes, comparison scope, and an in-progress reload. The headless step builds the terminal, journal replay and ledger tools. It compares every row of each first-day table and the restored direct saves. Run the timing step when the machine is quiet for a useful rate. Test jobs need fresh disk space for separate graphics and data-free targets. The graphical tests are independent of those jobs.

The **mornings** program compares direct Rust with the observed session every quarter for both towns. It generates 26 journals, eight short timelines and six tables of 500 people. It checks that a refusal can turn into a conversation without an order. It repeats home 129 with three priorities from the same seed. The headless step compares those files byte for byte and restores a conversation and a commute. See **game/window/README.md** for controls and the distinction between orders, preferences and the later comparison.

## Build and run the same client

```sh
bash run.sh desktop
bash run.sh web
python3 -IB verify/delivery.py "$RC_RUN/data" "$RC_RUN/desktop/rustcity-window" "$RC_RUN/web/RustCity.html"
```

Desktop and web need the verified output of **derive**. Build both from the same run. For the desktop, launch **rustcity-window** from a writable private directory with X11 and a supported driver. For the browser, open **RustCity.html** directly on a desktop with WebGL 2. Use G to approach a marked roof. Click it, enter a home, buy bikes with B and follow the selected resident with F. Space pauses. The period key steps 15 minutes. Press T to switch settlements.

The build writes **compile.json**, **compile.jsonl**, **packages.json** and logs per target. It compares the locked inputs, Cargo tree, emitted compiler records and cached archives before delivery. Platform metadata lists additional packages beyond the build. The two build-only declarations without compiler artifacts are rustc_version and semver. Their dependent derive_more-impl 2.1.1 declares a build dependency but sets build to false. The final delivery check searches the native and unpacked WebAssembly binaries for each of the eight derived inputs and both fonts. It checks the page script hash, licence and software notices. These checks neither establish licence clearance nor verify executable behavior.

## Test real rendered frames

Run one case at a time after **receipts**. The Linux check waits for fresh Bevy frames before capturing the window. It checks decoded pixels, the visible journal surface and individual directory colors against the direct game. It never repeats a purchase while waiting. A slow machine may take minutes per case.

```sh
(
for mode in native-morning returning-RustCity returning-LongyearCity unprompted week neighbours \
    native RustCity LongyearCity choice second payday \
    social-RustCity social-LongyearCity directory-RustCity directory-LongyearCity \
    minimum compact fly occlusion
do
    bash check-ui.sh "$mode" || exit 1
done
)
```

Use a shell with the same environment settings. The default paths use your built products. To check separately supplied files set RC_WINDOW and RC_WEB to the absolute filenames. The program checks selected journeys, interactions and journal bytes against the reference runs. Each **visible-** directory contains a product hash, logs and captures. Inspect the pictures alongside the logs. Frame intervals include the overhead of observation. No hardware GPU timing, mobile play or universal compatibility is claimed.

If a build stops, inspect its final log and choose a new RC_RUN for a clean attempt. Preserve the previous run if it holds saves or evidence. Do not turn a failed verification into a passing report by editing expected hashes or substituting another scene.

## Using the reconstruction

Use the specific game tree and both locked targets. Archived controls may rely on priority orders that earlier editions cannot load. For the independent no-order case, run the unprompted check. It changes homes without directing either person. Use the neighbours and week replays to check the week, loading mid-journey, multi-day recaps and task times.

Recover the complete third-party notice block from the pinned public credits as described in the [recovery instructions](../README.md). The notice compilation has SHA-256 `b360b35e898f7e7c70d644f881bc5bc0647636bce26224823931c55c3418a4c7`. Keep the original terms with each build.

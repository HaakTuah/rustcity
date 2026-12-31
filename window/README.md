# One working day in Bevy

The client is a Rust binary for Linux and WebAssembly. The checkout contains the
source, its own Cargo lock and explicit test fixtures. It contains **no settlement
pack**. A normal launch without one explains what is missing. No geography is
invented to keep the presentation running.

## How to play with a local pack

Start at 06:45 on day one. The clock is paused. Fly to a building and pick the
roof. A workplace can have no residents. If several families share a roof,
choose one. You can also use **Browse homes** to aim at a roof and then confirm
the hit. Once inside, you can visit other homes from the directory or journal.

| Control | Action |
| --- | --- |
| W A S D, Q E, Shift | Fly, change altitude, speed up |
| Drag or arrow keys, wheel | Turn, look up or down, fly closer |
| G then R | Find the marked home, then cast through its roof |
| Tab or Shift+Tab, Enter | Focus a control and choose it |
| 1 or 2, F, H, Esc | Pick a resident, follow, return inside, close a panel or fly |
| B | Buy bikes for both residents, effective from their next leg |
| Space, period, Skip | Play or pause, advance a quarter hour, jump to a time |
| U, P, J | Homes, live residents, dated journal |
| Y inside a home | Pause and open household plans and morning history |
| K, T | Menu and motion settings, change settlement |
| V, L | Save or load the current settlement |

### Leave the morning in their hands

Inside a home, open **Plans & morning history** with Y. Choose **Time together**
or **Breakfast first**, or leave the pair on **Individual choices**. Go to a
different household, let time move and come back. **Back** switches between
the two most recent homes. Use P to return to any earlier one.

A standing goal stays in effect across days. Each person still weighs their
needs and the time left before leaving. Both must choose to talk. They have
to meet and spend six full minutes seated together. They may decide to talk
later after an initial refusal. A resident who promised to leave on time
will skip conversations that morning. A changed goal leaves current tasks
and previous choices intact.

On return, use Y to read the dated events marked **Away**. If several
mornings passed, the card counts their talks and opens the most recent
one. Use **Earlier day** or **Later day** to see how other mornings went.
A preference change holds that minute's circumstances fixed. Check the actual departures,
arrival order and pay below. When an opening fills, you can visit the other
household that day. **What if?  Compare** opens a separate replay. Check
which orders it removes before drawing conclusions about a particular one.

### Request one task

Try asking a resident to talk. Check **Orders** for the start, **Latest 15 min**
for interruptions and **Day record** for a completed conversation. A request
can wait for someone to wake up. Each home keeps its own request when you leave.

On a section marked with steps or a cycling restriction, riders carry their
bikes. They stay on foot throughout a continuous crossing with such a section.
This is a visual cue. The simulation still times the entire leg by its original
travel mode. The game does not check whether a real journey is possible.

Watch a worker travel. **Review outward trip** revisits the measured part of the
journey. **See outward crossing** appears after reaching a tagged bridge.
It reviews the outward trip even when the return uses another travel mode. Play a
section slowly, move in metres or use **Back to now**. Space stops this replay.
Esc returns to the current position. The town stays paused during review.
While following someone live, Enter opens the journal, or the comparison
when paused in the evening. Tab to choose another action.

At work, earlier arrivals take available places. **Who got in?** shows places left
at each arrival and the order of each simultaneous group. Count up from the
start ID determined by seed and time, wrapping through zero. A hire only earns
pay at the end of the shift. **Queue with no orders** shows that same workplace
and time without your decisions since the first morning. It finds your worker
again even when they arrive on a different page. The heading gives the
worker's own arrival time. If you turn to a different group it points to
the worker's page. **Back to your queue** returns to the page you left,
where you can visit other households.
**Compare with no orders** replays from the first
morning with all player decisions removed. Look at individual arrivals, pay,
cash and relationships. **Compare last order** keeps the earlier decisions
and leaves out only the most recent one accepted by the time of this entry.
The heading identifies its day, home and action. Changing homes never counts
as a decision. **Compare all orders** restores the initial comparison.
These views leave the save untouched.

Open **Compare pay** from a workplace to follow its workers. From the home
screen, check both jobs. Use **Previous** or **Next** to read another worker's
account. A different result can affect a household you have never visited.
Visit that worker and go back to see both sides.

At 20:00 **Net today** compares your shared wallet with its opening balance.
Select each resident to see their result. When they took
the last place in a tie or were first to miss out, their summary names both
people. If the job was already full, it shows who took the last place and
when. Check **Who got in?** for the
rest of the queue. Use the comparison to see
whether removing all your orders since day one changes either person's result.
The difference next to **Wallet** subtracts the right-hand balance from
your actual balance. The last person hired can differ from the new earner.
A hire with **Pay due** is still on shift. Only a completed shift pays.
Morning requests reopen the next day. **Leave on time** lasts for that morning.

Before leaving, compare the two arrival estimates with the time the workplace
first filled yesterday. The home and the current played queue show this clue
when a prior shift filled up. A different group could arrive today. In a pay
comparison the page count says which job you are browsing, or **Both jobs**
when the household comparison includes two workplaces.

Each city has one explicit local checkpoint. Opening a save or load prompt
pauses at the committed quarter. Overwriting needs a deliberate choice.
When a home has been entered, choose either resident on the load screen.
Both open the same town, paused indoors. Camera, speed,
uncommitted frame time and route review are transient. Switching parks the
other city and its selected resident tab in memory until you quit.
Native saves use the working directory.
Confirmations check for a changed slot before saving or loading. The Linux
client locks its directory when writing. Use one browser tab per town because
local storage has no atomic check and replace. Storage can be denied or reset and may depend
on the exact file URL. Keep backups of important saves. Use a desktop viewport
of at least 748 by 700 logical pixels and a keyboard and pointing device.

The direct Rust game accepts `priority own`, `priority talk` and
`priority breakfast` in `play-mapped`. Replay a private journal with
`replay_session` to see dated events for its active home. The replay checks
the supplied plan and street graph, restores the orders, then compares the
day with an unplayed morning. The window never supplies a second set of
rules. Saves from before priorities remain readable. Use this version or
later for a journal with priority orders or a version 5 town snapshot.

## Build and test

The root crate stays independent of the client and its dependencies. See the
[direct replay](../README.md#check-a-continuous-town) for the reference run.
This crate requires Rust 1.97.1 or newer. Local checks used 1.101.0 with
`wasm32-unknown-unknown`, Clippy and rustfmt. Run in a disposable offline
environment with the reviewed registry sources already present, no secrets,
a read-only source tree and a fresh writable target directory outside it.
The release build is expensive. Do not share work caches across trust boundaries.

```sh
cd window
cargo check --all-targets --frozen
cargo clippy --all-targets --frozen --no-deps
cargo test --frozen -- --test-threads=1
cargo check --all-targets --target wasm32-unknown-unknown --frozen
```

A local build may opt into `--features local-scenes` with `RUSTCITY_SCENES`
set to the absolute path of a reviewed, read-only directory outside Git. Both
slots, `RustCity` and `LongyearCity`, require matching `.plan`, `.streets`,
`.land` and `.glb` files. The first two go to `Game::routed`. The version
2 scene catalogue supplies the place label, credits, camera, typed identities
and street tags. The scene uses the same local east, elevation and south axes
in metres. Check the source and rights of every input before building. These
are trusted build inputs, never arbitrary content downloaded at runtime.
The pack is embedded. Keep every resulting executable, target directory,
page, trace and save local. Never commit them.

With that input and environment, run the tests again with the feature, then
build each client.

```sh
cargo test --frozen --features local-scenes -- --test-threads=1
cargo build --frozen --release --features local-scenes
cargo build --frozen --release --features local-scenes --target wasm32-unknown-unknown
```

Run the native binary from a private writable directory with X11 and a compatible
graphics driver. Pass `--frame-times` for Bevy frame intervals in milliseconds.
For the browser use the matching wasm-bindgen CLI with `--target web` and a
local launch page providing a full-size `canvas#town`. WebGL 2 is required.
Use an isolated origin. Neither local build exposes a remote control service.

## What the tests establish

- `host::Play` applies validated inputs before advancing the same Rust session.
  Every automatic step commits 15 minutes. Slow frames retain debt with at most
  four automatic steps per update. A deliberate pause clears uncommitted time.
  An explicit jump can commit up to one day. The figure can interpolate the
  most recently committed leg while the journal already shows its result.
- The week test compares the entire world after every tick against a directly
  driven game. It checks Bevy directory actor visibility, transforms and mesh
  choices for zero, two and all residents with normal and reversed mappings
  of residents to entities after spawn. With the feature
  off it uses an explicitly synthetic test track. With the feature on it reads
  both local plans and street graphs. It uses a test roof with the directory
  open and keeps the street scene unloaded.
- The separate Unix test with local scenes loads both glTF scenes and follows
  a moving resident with the directory closed. It compares the running
  schedule to a second schedule with no scene plugins and to a direct session.
  It checks the keyboard dispatcher, a pending request, an in-place restore
  during travel, a stale input and the other household. It supplies the
  catalogued roof and confirmation directly. The test slot is temporary.
  Same-seed restores can retain the loaded geometry. The test uses the
  opening commute in the initial packs and may need a new case for other maps.
- A second Unix test aims the camera at every household in each local scene.
  It projects the marker into a 1152 × 720 viewport, then uses the client's
  Bevy mesh ray cast. The nearest hit must belong to the intended building
  and include that home. A nearer test surface must block a previously
  successful hit until removed. Inspecting the roofs must leave the world
  and save unchanged. This test supplies the final pose after an approach.
- These tests do not open windows. Verify actual loading, building hits, movement,
  save recovery and the pixels produced on each graphics backend separately.
  The full route follows the supplied network. Routes are game rules and carry
  no assurance of real pedestrian or cycling access.

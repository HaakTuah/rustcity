# Choices that are hard to undo

Read whole: 2026-12-29

## Choice: The RustCity stack judged again as if written today

29 December 2026. A recommendation for review.

### Needs first

One town clock covers 500 people, 250 homes and a complete working week
in 672 quarter-hour steps. Try 2,000 on scalable inputs. Keep every person's
routine, pay and relationships exact after a change of selection, interrupted
journey or reload. A terminal must work without any client installation or
services. Stable IDs, explicit commands and replay must survive a camera
change. A step cannot depend on which meshes exist. One set of rules.

Aim for weeks below one second and p99 under 5 ms per step at 500. A mean of
1.49 ms already uses the entire week allowance. Aim for 33 ms frames and
input feedback within 100 ms on a hardware-accelerated reference desktop.
That hardware is still to be specified. Need depth-correct glTF selection at
about 800 structures, terrain-relative travel, keyboard access and a plausible
WebAssembly route without a second renderer. Want an isolated offline rule
test loop under a minute when warm. Account for build time, maintainer
effort, agent-editable code, diagnostics, licence terms and exit cost.
No subscription or privileged runtime service. These are engineering targets.

The three scheduling alternatives below compare how to run that complete model.
The scheduling experiment cannot choose a renderer by frame rate. The
screening of other graphical stacks is qualitative. No graphics benchmark
between engines was conducted.

### Long list

I searched public GitHub repositories and upstream project documentation
for Rust engines, glTF and web engines, deterministic settlement models,
fixed scheduling, test clocks and interpolation. I checked the time plugin
source at the tested version. Project names on this list name the upstream
repositories. No third-party game implementation was brought into the town.

- Keep A, direct typed Rust calls from a thin event loop. Plainest control for test and replay speed. Wrong if input and time ownership across clients drift.
- Keep B, a Rust model in one Bevy resource, validated orders and explicit advances in Update. Wrong if a frame hitch drops work, batching loses receipts or the client leaks into the rules.
- Keep C (found), Bevy FixedUpdate with an injected clock, a startup barrier and explicit pause tests. The search for fixed-step test helpers led to MolecularSadism/msg_testing and the stock TimeUpdateStrategy. Wrong if catch-up or event ordering silently drops elapsed work. Test the stock mechanism directly.
- Keep bevyengine/bevy for B and C. Rust types cross the boundary directly. A fast-changing API makes a large adapter expensive.
- Drop FyroxEngine/Fyrox for this trial, assumption for challenge. A native scene editor could reduce iteration cost. Its advantage for a largely imported settlement over scripted checks is unmeasured.
- Drop Godot plus godot-rust/gdext, assumption for challenge. Excellent editor candidate. Expect more binding and web export upkeep for one Rust authority than a typed resource. No binding benchmark.
- Drop PlayCanvas, Babylon.js and Three.js for this trial, assumption for challenge. Semantic HTML could improve access. A Rust–JavaScript boundary and desktop packaging add work if native play matters. Three.js would also leave more game systems to integrate.
- Drop Axmol and Wicked Engine, assumption for challenge. A C++ game client could be fast. Expect more work on cross-language command validation, exports and toolchains. No speed claim.
- Drop mosra/magnum and not-fl3/macroquad, assumption for challenge. Graphics middleware or a small library could lower build cost. Expect to assemble more scene, UI, picking and inspection infrastructure.
- Drop esengine/estella, assumption for challenge. Editor automation is attractive. Need evidence its automation can be excluded from the shipped runtime and a Rust model reused on both targets at lower cost.
- Drop amethyst/amethyst and AmbientRun/Ambient on maintenance evidence. The first repository is archived. The second README says runtime work is paused indefinitely.
- Drop ggez, Pyxel, melonJS and danielwh2/ply2d on scope. Their 2D focus cannot supply the whole required 3D scene and depth-tested client by itself.
- Drop lume/glas on scope. A WebGL binding addresses the drawing interface alone.
- Drop horizon-rust/horizon and ferrumc-rs/ferrumc on scope. They target a different game's client or server. The latter also warns of inactive maintenance.
- Drop BemusedVermin/achlydesa, GOTHENBERG/ParallelColonySim and sh0tybumbati/aeon-and-seed as frameworks on scope. Specific simulations or plans, useful evidence of possible splits between rules and views.
- Drop greysquirr3l/bevy-flock, illusion-tech/laneflow and sacha9214/subway-nocoin on scope. Crowd, traffic or planning work cannot provide the entire game host.
- Drop Jondolf/bevy_transform_interpolation, its Sofianel5 fork and janhohenheim/avian_interpolation for path authority on scope. Endpoint transforms alone cannot recover intervening street bends. The Avian repository is also archived.
- Drop 77ko88ok/bevy_physics and MolecularSadism/msg_testing as runtime dependencies on scope. A training example and test utilities. The fixed-step idea is included in C.
- Drop a second custom browser renderer by constraint. Only one new graphical client is in scope.

### What a fixed clock supplies

A and B use deliberate advances. C supplies a clock and an accumulator.
Each option uses standard Cargo manifests and locks, local files, ordinary
Rust tests and validated inputs.

- Initialization and pause. Fixed scheduling yielded zero on its first update, then one. A and B need an explicit start and pause guard.
- Partial frames. The stock fixed clock kept a 25 ms remainder through pause. A ignores wall time. B keeps its own remainder when speed changes and returns to a committed tick on deliberate pause.
- Catch-up. A 150 ms frame ran three 50 ms steps under C. A one-second hitch ran five because virtual time capped the delta at 250 ms. No debt remained. Requesting 20 steps via the time strategy still ran five. B must bound its per-frame work and carry the debt. A only advances the requested count.
- Event order. C can advance several times before Update. Commands must be buffered before stepping and every receipt retained. A and B explicitly validate each request at a tick and preserve the result before the next.
- Interpolation. Stock overstep is a fraction. All three still need distances along the actual street polyline and both access links. The renderer must never invent a diagonal shortcut.
- Diagnostics. Engine scheduling exposes timings. Instrument the explicit batch and its debt separately. The model still needs per-resident and balance checks.

### Equal work

The probe measures the same single-request Game calls in A, B and C.
It excludes the multi-home Session driver, renderer and their costs. Rust
1.101.0 on Linux x86-64, release level 2 with overflow checks, Bevy App,
ECS and Time 0.20.1. One pinned logical CPU on an AMD EPYC 9V74 with a
shared four-CPU quota. No display. Seed 20261227. One household selection per
tick, seven morning plans, transport, punctuality, travel and pay. The fixed
proof also reverses plan rows on the generated graphs. The built-in
controls use clones. Compare the entire world, save bytes, minute records,
pending plan and external accounts every step. The game reloads at ticks
23 and 29, then 34 on the built-in valley and 33 in the other cases.
Reload replaces the Game and clears the indoor path cache. The script,
pending request, cursor, counters and receipts remain in memory. Test
restoring an entire playing session separately.

Run six fresh weeks per driver per case, once in every driver order.
Time input through the step and collection of individual records. Exclude
construction, reloading and comparisons. Check the end state of every timed
week. Cells give median microseconds per step, pooled p99 milliseconds
and median wall milliseconds per week. There are 4,032 step samples per cell.

| Invented control and people | A direct | B Update | C FixedUpdate |
| --- | --- | --- | --- |
| Island 500 | 22.38 / 3.97 / 137 | 25.37 / 3.29 / 101 | 28.60 / 3.10 / 136 |
| Valley 500 | 21.65 / 4.07 / 143 | 26.30 / 5.85 / 166 | 28.79 / 6.80 / 271 |
| Island 2,000 | 91.72 / 6.00 / 277 | 98.46 / 11.46 / 371 | 101.69 / 6.62 / 257 |
| Valley 2,000 | 93.43 / 4.90 / 275 | 98.65 / 5.45 / 260 | 99.79 / 4.57 / 285 |
| Invented graph 1, 500 | 20.92 / 1.86 / 96 | 25.33 / 2.19 / 74 | 27.59 / 2.86 / 126 |
| Invented graph 2, 500 | 22.36 / 2.04 / 95 | 25.17 / 1.03 / 65 | 28.72 / 1.44 / 66 |

All six cases matched at every tick. All 108 timed weeks reached their
reference state. Each built-in 500-person case covered 250 homes, 2,100
payments, 1,400 refusals and 713 meetings. The current graph protocol
accepts 250 households and 50 workplaces. Only built-in towns reached
2,000. The direct call had the shortest median tick in every case.
All weeks met the one-second goal. On 12 of 36 built-in and 4 of 36
routed 500-person weeks p99 exceeded 5 ms. A first pass before consolidating
the admission observer had 15 and 22 such misses and seven of 36 weeks over
one second at 2,000. The worst took 3,156 ms with 1,865 ms of thread service.
CPU contention alone cannot account for it. These are two samples under
varying load. No speedup claim. Repeat on an idle machine.

For the latest run use #3 at `432cbe0738082c01dfb705cab848be4d42488c74`.
The Git tree at `src` was `b78e3d1041b85e11678c4dd4246b43ff81fbb20b`.
Sort Cargo.lock, Cargo.toml and the files under src by relative path in
byte order. Hash the SHA-256 listing of those paths with two spaces
between hash and path. The game is
`2835104d3901bc99d84ddf013df3522d2a984798e2edf0abb4c6d6de12792463`.
Including the embedded building fixture gives
`3fb0dd30da1b26c00342653f4d270897917b4c4cddd7603408c0acd9bd928914`.
The earlier inputs gave `859268dd…a914d` and `2f095fbe…8e35a` respectively.
The host and clock probes use the same recipe and produced
`f8cf043f0971aa6c17160b2ac27730f751c8f32151c74a0324f478e790d0e2b9`
and `081a2e1b8fe0b29e76a6e3d038f6b1d9d37aa0dd680091c7af9fdf03002ba3f2`.
These are experiment fingerprints. No benchmark suite ships with the game.

To repeat the workload, enable full routines at tick zero and visit
`(37 * tick + 3) % homes` before each step except at slots 21, 40 and 80
of a 96-tick day. There visit home 106 plus the zero-based day. At slot
21 buy bikes, promise member `1 - day % 2` an on-time departure and ask
member `day % 2` for a shower. Keep the plan with its home. Run the
three drivers in all six orders with the same seed, pinned to the last
available logical core, with the locked Rust packages already cached.
With 672 samples, p99 is the 666th observation after sorting. Report the aggregate and count
misses by week independently.

For each invented graph, number 100 nodes in row order at 150 m
spacing. Use ten columns on the island and twenty in the valley. Connect
a node to its left and upper neighbours where present. Workplace j has
six places, 15 m east of node `11 * j % 100`. Residential building b has
four residents, anchored at node `37 * b % 100` with a second-axis offset
of `10 + b / 100` metres. Each building contains homes `2 * b` and
`2 * b + 1`. Home h sends its residents to workplaces `2 * h % 50` and
the next one. All indices are zero-based. Use one-based way numbers for
workplaces and one-based relation numbers for homes in the input files.

### Independent first choice

The blind pick: A fresh Codex session given only criteria chose a Rust
library and a direct runner with a separate Bevy client in one workspace.
Its confidence was moderate. If desktop browsers suffice and semantic UI
dominates, it would test Babylon.js. If an editor dominates, it would test
Godot with Rust. It did no benchmarks. I agree on the split. I favour
separate manifests and locks to keep a renderer-free offline build possible
without resolving client dependencies. One provider was installed.

### Challenge and answer

Looked for: An independent challenger searched GitHub and upstream documentation for fixed step scheduling, Rust 3D engines, editor support, web export and headless scripting. It proposed bounded FixedUpdate for scheduling, bevy_fixed_update_task for overlap, Renzora for authoring, three-d and kiss3d for small viewers, RaZ and Crown for C++ and typed GDScript for a single-language option.

- Test bounded FixedUpdate beside Update below.
- Drop [bevy_fixed_update_task](https://github.com/ThierryBerger/bevy_fixed_update_task/blob/416b39dc961aa616748cf5eb0e0fd14209722804/Cargo.toml#L11-L19) for the test on compatibility. Its Bevy version is 0.15.
- Drop [Renzora](https://github.com/renzora/engine/blob/22b95635564a94adf1d184dfab59caa11ec4a867/README.md) as a required layer. The separate editor and export tools are facts. Their benefit for a scripted import is unknown. Likewise for Estella. Revisit if manual content editing becomes a bottleneck.
- Drop [three-d](https://github.com/asny/three-d/blob/0e5ece5fe124fa21b92fd96fe3e4bbb4357dbf03/examples/picking/src/main.rs) and [kiss3d](https://github.com/dimforge/kiss3d/blob/9fe2d7bd8d3e1dccaa70b0f5ea104916fed963d5/README.md) on the same integration assumption as Magnum and macroquad. Cameras, picking or a viewer still leave keyboard UI, an accessibility bridge, diagnostics and interactive inspection to integrate. I did not measure that work.
- Drop [RaZ](https://github.com/Razakhel/RaZ/blob/a7b66134f32a089fabce62f3234132914e4cc264/README.md) and [Crown](https://github.com/crownengine/crown/blob/2783ebc5396aaf7e13db6d62b14dcb3811ac5b2b/LICENSE) on the same assumptions as Axmol and Wicked Engine. C++ throughout needs no additional language binding. I expect more work to enforce memory safety, integer overflow policy, web builds and reproducible package selection. Crown has distinct tool and runtime terms. No C++ performance comparison.
- Drop [typed GDScript](https://github.com/godotengine/godot-docs/blob/stable/tutorials/scripting/gdscript/static_typing.rst) for the engine-free rule suite. Its headless execution still uses the engine. Godot with a separate Rust library is a different option. The [binding](https://github.com/godot-rust/gdext/blob/0d0db0ac0a22dd34a606241f76e3b1ffa64709e9/godot/src/lib.rs#L156-L173) describes its own Wasm support as experimental.

The challenger correctly objected that three schedules for the same Rust
code cannot establish a language winner. Rust is a preference for ownership
checking, value types and one build/test tool. B and C are the two Bevy
variants. The evidence for the renderer is narrower. [Fyrox has an editor
and a glTF importer](https://github.com/FyroxEngine/Fyrox/blob/8f81f8943334cd3f65160536963ac9a8bb4cd5f5/fyrox-impl/src/resource/gltf/mod.rs).
The assumption about editing cost remains open. I give more weight to a
tested scheduling boundary and native Rust types than to prospective editor
savings. If that weighting changes, compare two imported overlapping buildings
and a terrain occluder, a keyboard household change, a bent trip, one mapping
edit and a rebuild in each engine. Repeat at 800 structures. A browser-only
target also warrants the same trial with semantic HTML and a validated
Wasm command. Selector, accessibility, packaging and licence costs stay open
for those alternatives.

The initial experiment compared an explicit B step with a timed C step. It
verified batch endpoints only. A one-second hitch hit Bevy's configurable
[virtual clock cap](https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_time/src/virt.rs#L115-L142).
This was insufficient evidence about preserving work or event order.

I repeated the trial with 50 ms quarters, 500 people on both built-in layouts,
five schedules, commands received before each batch and each intermediate
receipt compared with the direct run. Prime the clocks, then supply 19 frames of 50 ms and two
25 ms halves around a one-second pause. Supply 150 ms crossing the first
order, pause 500 ms, supply one second, pause 500 ms and drain on four
zero-duration frames. Request 20 steps, then drain on four frames.
Supply three seconds, drain on 14 frames and finish with 549 frames of
50 ms. Wait for each batch before issuing the next input. All pending inputs and all intermediate game
bytes, minute records, counters and orders agreed including after Game reload
at tick 23. A retained plan is still owned by the caller. No saved UI is
implied. A pause in this experiment retains fractional time.

| Driver | First frame at 1 s / 20 steps / 3 s | Steps on nominal week | Extra 50 ms frames |
| --- | --- | --- | --- |
| A explicit | 20 / 20 / 60 | 672 | 0 |
| B with debt | 4 / 4 / 4 | 672 | 0 |
| C default | 5 / 5 / 5 | 587 | 85 |
| C cap of one second | 20 / 20 / 20 | 632 | 40 |
| C with debt | 4 / 4 / 4 | 672 | 0 |

Both bounded drivers took another four, four and fourteen zero-time
frames to catch up. The other clocks discarded elapsed time beyond their
caps. All reached the same 672 receipts after the stated extra frames.
Fixed with debt needed a separate balance and a test-oriented
`accumulate_overstep` call. Fixed ended at 33.6 seconds while Virtual
showed 29.2. B also separates the clocks, with Virtual at 29.35.
Use the Game tick for payroll, travel and routine deadlines in every case.
Fifty equal-work weeks of 168 four-step frames each also agreed. The
shared CPU gives no reliable speed advantage to either bounded schedule.

I used an empty temporary Cargo cache, kept a valid lock and ran
`cargo test --frozen --lib -j1` in the model before and after a comment
edit. Independent packages passed 19 tests twice. In a two-member resolver
3 workspace with the shared lock, both attempts stopped resolving Bevy.
The same lock resolved with the full cache. This tips the workspace
disagreement. Keep separate locks. It costs unified upgrades, profile
and lint inheritance, patch policy, target reuse and workspace-wide tests.
Use a common compiler policy, check every lock and target explicitly,
carry common profile settings in each manifest and review drift. There
is no shared update or licence audit by default.

The challenger requested independent receipts and restart proof. The
separate session tests reconstruct the pending log in a fresh caller,
reject altered input, keep up to 250 pending household requests through
switches, check starts against observed minutes, and check individual
wages and both external accounts. The synthetic sample pays resident
199 instead of 32 while total wages stay fixed. Existing snapshots retain
their reader. These tests cover rules. They do not prove graphics,
accessibility, scene creation order or performance on a reference GPU.

### Speed changes and pause

The judge requested a matched change of speed. Use the same seed and
Context routines with 250 homes on two invented graphs, 10 by 10 and
20 by 5 street grids. This second test uses Session. Measure game time
in whole microseconds. Scale the incoming frame by the requested speed
before applying the four-quarter cap. Preserve earlier time at its earned
value. Subtracting the already-scaled virtual delta from the unscaled real
delta underflows for 12.5 minus 25 ms. Ignoring the speed misses one tick.

- Prime the clocks. At 1×, 25 ms, then at 2×, 12.5 ms, earn exactly one quarter. Another 25 ms at each speed earns one more and leaves 25 ms.
- At tick 17 with that remainder, a 1 s hitch at 2× ends at tick 21 with 1,825 ms owed. Pause for 500 ms, reload the session with requests at two homes and resume on zero-time frames. Preserve all remaining work in this experiment, including on a change of speed.
- Every driver agreed on 42 frames and 96 ticks on each grid. Eight commands succeeded, six were refused including stale and duplicate input, both requested activities started and 300 residents were paid. The comparison covered accepted commands, pending state, outcomes, game bytes and outstanding time. Both runs produced identical observation lines. Fixed finished at 4.8 s while Virtual showed 3 s. Probe digest by the recipe above is `481499dc9187166d66babb08be4bca377b442a403b75605224947b6d95cee555`.

For play I recommend an explicit pause at the last committed tick. That
cancels all unused wall time, including complete quarters still waiting
to be simulated. Retain accepted requests in the session. Check the
difference with a ten-quarter hitch. Commit four, take a household request
and commit four more at reduced speed. Pause, resume with zero delta and
confirm the remaining two quarters have been discarded. Reload and verify
the request still starts. Keep automatic batches bounded to four. A
deliberate player skip may cover a whole 96-step day. A focus change must
never rewrite a command. Show the player when catch-up is in progress.

### Independent judgment

The judgment: The independent judge kept A as the direct Rust runner and B as a reversible Bevy client with separate locks. Both bounded schedules matched all 672 ordinary receipts, then 96 variable-speed receipts and 42 frame endpoints on each of two artificial grids. B keeps elapsed work with command delivery. C needed a separate pre-loop clock adjustment and finished 1.8 s ahead of Virtual. The offline build results settle the workspace question. The schedule evidence leaves permanent engine adoption open.

### Decision if starting today

I favour B for the client alongside A as a direct executable and oracle.
The primary benefit over C is an explicit contract for pause, deferred
steps, deliberate skips and retained debt. Both Bevy paths can be safe.
C buys standard integration with fixed-time plugins. Town time advances in discrete commands and each disputed wage must survive a frame hitch.
Prefer the simpler order boundary and make a repeated hitch test a condition of
keeping it. If C meets that contract more simply, the pick should change.

Use an independent Rust crate with checked integer rules and a typed input
log. Keep Bevy types on the display side, with a single resource and
read-only views. Cargo test, compiler errors and Clippy provide a quick
local edit path even when graphics fails. The separate client can use
Bevy's own glTF import, depth-tested picking, cameras, text, UI, input,
animation, diagnostics and rendering. Editor maturity is a cost. Screen
reader support, graphics drivers, fonts, licences and browser memory need
verification on real targets. Do not depend on an inspector or a local
server to run. Use a separate dev build if an inspector qualifies.

A dual MIT/Apache-2.0 engine licence is workable. The client's dependency
tree requires a full transitive check, retained notices, isolated builds
for scripts and proc macros, pinned matching WebAssembly glue and recurring
upgrade tests. An API change should only touch the client. Cargo locks
resolve exact versions and checksums. They do not check advisories,
artefact size, integration or a contributor's right to ship assets.

### Second judgment, what moving would change here

The current 3D milestone already calls for Rust and Bevy. Permanent adoption remains open.
Start with the reproducible control at `2e5c0ce2` on #3. Keep the terminal,
direct rules, street solver, typed identities, payroll, snapshot reader
and recorded and interactive controls. The legacy week binds a single
household. One session must now accept time-bound requests from different
homes without resetting the clock. Keep the old save readers separate
until formats, migrations and replay have their own proof. The present
session addition is about 640 lines of Rust before tests and the example.

Budget the work by what must change. First verify the input and full
replay APIs and direct tests. Then the reversible client needs six parts
reviewed together, namely input binding, the schedule, navigation and
selection, a home, outdoor presentation and persistence. A playable
browser also needs an offline launcher and matching toolchain. Compiling
and testing the native and browser clients is much more expensive than
running a headless week. A source-only change to a rule must keep a short
independent proof. CI needs actual native and WebAssembly jobs and an
explicit check on every manifest, including feature and target edges. The
starter kit supplies no Rust test runner. Retain the project runner,
lock reviews and human inspection where automated checks fall short.

The gain is one continuous game with no duplicate wage path, switchable
homes and a maintained 3D renderer. The alternative of extending the
older presentation incurs custom 3D scene and input maintenance. A later
exit retains the rules, replays and validated inputs and replaces display
code only. Revert the client package and launchers to recover a working
terminal. A rendering change does not justify changing the save format.
No migration of the controls or platform commitment follows from this
assessment.

The independent judge agrees on keeping the existing rules, terminal,
routes and save readers. A session is useful with any renderer. Proceed
with a removable client for this milestone. A broader migration lacks a
case until scene fidelity, accessibility, native and browser performance,
build and launch costs, and the cost of replacing controls are measured.
The exit path must include readable session metadata, keyboard access,
presentation, packaging and a way to load an existing session. Verify it
with the standalone replay example at #3 and its full-session checks.
Staying with the existing rules is the recommendation.

The suggestion: #7

Reopens it: Any repeatable per-person divergence, dropped command or lost clock debt during continuous play. Also repeat after two clean warm rule runs over a minute, two quiet 500-person runs over a second per week or above 5 ms p99, recurring driver failure, a licence conflict, or frame or input targets missed on the designated desktop. Recheck before a release or a permanent dependency decision.

The core cannot read: Rust function size, module boundaries and exact test reach (HaakTuah/agent-core#3392). Cargo origin and licence coverage is incomplete (HaakTuah/agent-core#278 and HaakTuah/agent-core#764). Full selection alone cannot prove execution or mutation coverage.

## Choice: The existing prototype stack

Stood before: 2026-12-29, in the first game snapshot at `a3c04d7d`. Rust
advances all residents and owns the clock, routes, decisions, ledger and
saves. The terminal runs that town directly. The example exports numeric
histories for local JavaScript playback. Python checks the data and controls.
This lets a player visit other homes without changing who was paid.

The optional local week in `play/` also runs the Rust simulation as WebAssembly
without a server. The headless command uses the same orders. The two crates
are checked separately, with full save equality across native and web runs.
This is a reversible project trial.

The public example uses 500 residents in each synthetic town. The survey
also covers 2,000. On Linux the current implementation reproduces the
recorded results without a renderer or third-party Rust crates. Linux is
the tested environment here. No release platform, engine or migration is
chosen in this record.

Reopens it: With the same rules, seed and orders, a repeatable difference
in a resident's paid day, a household balance, a completed conversation
or a restored save between the direct run and the observed run calls for
review. A replacement needs the same individual checks.

The core cannot read: Rust function size, module boundaries and exact test reach (HaakTuah/agent-core#3392). There is no Rust mutation tool here and a full test selection cannot prove execution. Cargo origin and licence checks remain incomplete (HaakTuah/agent-core#278 and HaakTuah/agent-core#764).

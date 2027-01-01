# What makes the game slow here?

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

The first place to look is the visible client. A recorded seven-day run of 500 people took about **38 ms** in direct Rust. A single frame of the street view took roughly **one third of a second** on this machine's software renderer. These measurements cover different work. Neither represents a phone or desktop with dedicated graphics.

## Same town, three ways of advancing it

A single process ran six permutations of the same three loops per town on seed 448289. Each trial starts a new mapped game with full routines. The direct version computes indoor routes on demand. The second reuses only deterministic path results. The third is the actual game session including daily receipts. The results were compared outside the timing loops, with a per-tick check first, an end-state comparison after every trial and a world audit. There were 24,192 timed ticks, each advancing 15 minutes. Rust 1.101.0, x86-64 Linux, optimised with overflow checks, one simulation thread, four shared CPU cores and a 16 GiB memory limit. The headless target has no graphics dependency.

| Settlement and loop | Setup, ms | Seven days, ms | Range, ms | Morning tick median / p95, µs | Other ticks median, µs |
|---|---:|---:|---:|---:|---:|
| Røst, direct | 29.56 | 117.80 | 98.24–126.31 | 704.83 / 3431.97 | 13.75 |
| Røst, path cache | 28.45 | 24.14 | 22.45–28.46 | 100.99 / 330.50 | 14.00 |
| Røst, recorded | 27.24 | 37.76 | 32.70–41.82 | 162.02 / 871.83 | 17.72 |
| Longyearbyen, direct | 21.76 | 109.12 | 94.89–116.34 | 694.23 / 3152.63 | 13.15 |
| Longyearbyen, path cache | 21.56 | 28.90 | 22.74–41.55 | 103.18 / 584.45 | 13.43 |
| Longyearbyen, recorded | 22.26 | 37.17 | 29.26–49.73 | 159.89 / 761.04 | 16.51 |

Morning is the 14 intervals starting at 05:30 through the interval ending at 09:00, from the actual rule constants. Those 14.6% of ticks consume 89–90% of the uncached time and 55–60% of the recorded time. The cache had 41 entries and 22,900 or 22,901 hits in the isolated cached runs. Dividing the week medians gives a factor of 4.88 on Røst and 3.78 in the valley. This is an existing optimisation checked independently. The session already pays the cost of useful explanations. Keep both the fast path and an uncached control. Repeat correctness tests if furniture, availability or path inputs change.

In the long control the six recovery checkpoints per map include the final day. Checked reconstruction at day 28 took 173 ms on Røst and 150 ms in the valley. These are single observed times including validation, never limits. The no-decision journals are 128 and 132 bytes at that point. They refer to the matching map, seed and rules. They cannot restore a different graph. With receipts, controls and comparison worlds still in the same process, sampled resident memory reached about 12 MiB. The process retained earlier allocations across towns. This is insufficient to claim a per-resident memory bound or a leak-free indefinite run.

## Same camera in native Bevy and Chromium

The opening, paused at 06:45, was observed at 1280 × 800. Mesa llvmpipe handled Vulkan and ANGLE WebGL 2. A, B, E and D were tested in that order with warm-up frames. There were 42 intervals per model per client. The native figures are app frame timings. Web measurements are browser animation intervals with an external WebGL call counter. For native graphics a separate Mesa overlay counted draw submissions over 18 more frames per model. The counters observe API calls at different layers. One indirect command may contain many draws. Neither number is the number of visible houses.

| Model | Native median / p95, ms | Web median / p95, ms | Web calls per frame | Native submissions |
|---|---:|---:|---:|---:|
| A · current | 342 / 601 | 334 / 518 | 232 | 13 |
| B · procedural | 334 / 475 | 318 / 518 | 232 | 13 |
| D · hybrid | 321 / 471 | 351 / 585 | 249 | 13 |
| E · measured surface | 402 / 633 | 309 / 585 | 232 | 13 |

Native counts were one ordinary draw, seven indexed and five indirect submissions, stable across these windows. In D the WebGL count included 240 array-instanced and eight element-instanced calls plus one ordinary call. The intervals overlap and the trial order was fixed. Do not rank modelling techniques by these times. Native first scene was logged at 0.91 s and a settled capture at 18.94 s. Chromium logged the scene at 10.06 s and the settled opening at 16.80 s. The captures include deliberate waits and view preparation. Native process peak was about 1.03 GiB. The browser process sum peaked near 1.56 GiB with shared memory potentially counted multiple times. These were offline lab runs.

The compiled Linux application is 228,477,168 bytes. The single-file web version is 45,608,523 bytes. The web host requests a small page and script, followed by 31,601,867 bytes in eight compressed parts for the same 123,022,348-byte Wasm. Separate licence and map downloads are on demand. Both towns are still embedded. The chunks improve transport and give progress, with two in flight at a time. They do not stream neighbourhood geometry as the player moves or eliminate the full decompression and compilation peak. Native recompilation here took 70.5 s. The web rebuild took 50.6 s plus 59.8 s of binding work and 9.8 s of packaging with an existing compiler cache.

## Geometry cost and scale

The clean recovered cold build of 54 variants across 18 sites took 5.96 s including validation and packing, peak 158,144 KiB. The B building tiles total 11,832 triangles and 567,936 bytes. D has 37,047 and 1,778,256. E has 48,102 and 2,308,896. The street object group adds 19,953 triangles. The combined layer file is 8,069,366 bytes including changed paving and other layers. A is already in the original scene. The elapsed time per site averaged 0.33 s for all three variants and shared work. This excludes raw-source acquisition and the earlier survey preparation.

All 54 cache entries hit on the unchanged run. Changing the paint on way 956063675 rebuilt just its D tile and site record. Reverting restored the exact hash. A one-byte corruption rebuilt only the church's E tile and restored the hash. The validator rejected all 11 deliberate contradictions in the final clean recovery. The warm pass still took 2.63 s and the single paint pass 2.59 s. Cache granularity works, but global validation and assembling the combined layer are still real costs. Preserve the global checks when testing faster reassembly.

| Outside the 18 | Generated / candidates | Tile work per successful building | Triangles | Raw bytes |
|---|---:|---:|---:|---:|
| Røst B | 753 / 753 | 5.70 ms | 217,875 | 10,458,000 |
| Røst D | 753 / 753 | 11.18 ms | 631,026 | 30,289,248 |
| Røst E | 730 / 753 | 16.74 ms | 606,428 | 29,108,544 |
| Longyearbyen B | 803 / 804 | 6.76 ms | 351,611 | 16,877,328 |
| Longyearbyen D | 803 / 804 | 14.55 ms | 1,019,511 | 48,936,528 |

For E the normalised total includes failed attempts. The off-sample script emitted measurements and discarded those trial meshes. Their scale does not imply an acceptable fit or a tested whole-town rendering speed. In Røst, 33 sites lacked a plane and 136 had a weak plane. The surface path withheld 23. The valley has no equivalent calibrated plane series and the vault portal is exceptional. B and D there demonstrate fallback throughput only. The complete off-sample passes took 33.54 s and 17.65 s. No paid resource was introduced. Human time for evidence selection, masks, landmarks, component design and corrections was not logged per building. Do not turn CPU times into a staffing estimate.

## Next performance decision

1. Test the published link on real, lower-memory mobile hardware. Measure time to interaction, texture limits, backgrounding, retained allocations after town changes, local save continuity and context loss. Desktop Chromium emulation verifies inputs and layout only.
2. Start with a single settlement render pack, defer alternate meshes and compare same-camera visuals and frame times on a GPU. Keep the tiny plan, street and job tables authoritative before the first tick. Do not drop or defer any household because a tile is unavailable.
3. Measure the effect of grouping repeated trim, windows, lamps and rails, with spatially bounded batches and near/far models. Test camera jumps, disappearing roofs and stale picks separately. Only consider a simulation worker if instrumented runs show main-thread stalls from the simulation. A second authority or lower off-screen fidelity would break the result.

Aggregates (`../evidence/metrics.json`) · Raw ticks (`../evidence/paired-3/timing.tsv`) · Long recovery (`../evidence/paired-3/long.log`) · Incremental checks (`../evidence/incremental.json`) · Off-sample tests (`../evidence/scaling.json`) · [Recompute](../tools/metrics.py)

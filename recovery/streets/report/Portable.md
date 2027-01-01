# Does the same town survive a change of machine?

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

Two independent compilations of RustCity's rules produced matching bytes on Linux x86-64 and WebAssembly with 32-bit pointers. **All 1,455 checkpoints matched in each run**, including 135 saves restored during the WebAssembly runs. Each run compared 1,367,712,930 bytes in memory. No resident was removed from the comparison. First record (`../evidence/portable-1.log`) and repeat (`../evidence/portable-2.log`) have the same SHA-256, `60172892bb57ebafd7ab79f49990104353bd959229aa174d1c32d99060328d3a`.

## Test conditions

I built the exact [Rust rules](https://github.com/HaakTuah/rustcity/tree/b417233164fd963c3fe8b6899737c7fbf67887cb/src) twice with rustc 1.101.0 (4fe83d837). I used optimisation, overflow checks and abort on panic for both. Only the driver is new. Both targets run locally with no graphics, engine or network access. Node 26.15.1 hosts a fresh WebAssembly instance with zero imports for every trial. A Linux process supplies the independent, uninterrupted execution. Neither target reads the other's outputs.

| Input | Check |
|---|---|
| Revised Røst, original Røst, Longyearbyen | Compare within each graph. Never require the different islands to agree. The two presentations use the same valley. |
| 06:45 at home 23, then 33, then back | No orders to the pair. Compare the saved journal at 07:00 with that map's direct journal used in the client checks. |
| Three fresh starts at 129, leaving for 106 | Choose time together, buy bikes, or request breakfast for one person. In the last case ensure an instruction is pending. Return at tick 80. |
| High seed | Repeat the first visit with 20261227 + 2⁴⁸. The low 32 bits are identical to the ordinary seed. Starting balances must differ somewhere before comparing architectures. |
| All trials | Also select the last household, 249, at tick 84. Compare the initial state, all 96 quarter hours and the completed prior day after midnight. |

The Wasm side restores at ticks 1, 27, 28, 31, 34, 55, 79, 95 and 96. At each restore it attempts a request created before the reload. The request must be rejected and the saved bytes must stay identical. Both sides require 250 households, 500 residents, a valid audit, constant total money and complete day records at every observation.

The compared bytes include the underlying game save, session journal and orders, pending commands and minute records for each home, each resident's position and distance on their journey, and the day's complete ledger. The first observation adds every measured route point. The last includes the previous day. The host compares each frame's length and then every byte before advancing. A mismatch reports map, scenario, tick and length or first unequal byte. [The branch test](Households.md) separately identifies first changed people, orders, activities, money and jobs. Its deliberate bike purchase at tick 27 is a check that a real change registers.

## Limits and repetition

These are **727,500 observations per run** of a 500-person town across 15 trials. The loop checks the same Rust implementation on two targets. A shared mistake in a rule can pass it. The debug text is a temporary test representation, unsuitable as a versioned interchange format. The check ends after one day. [Longer native runs](Performance.md), window interactions and [the live site's files](Pages.md) answer different questions. The portable check does not load Bevy, a browser, a GPU or a physical phone.

After [reconstruction](../../README.md), set RC_NODE to the Node binary, RC_RUST to the offline toolchain containing both targets, and RC_PRIOR and RC_VERIFIED as documented. Use `bash tools/portable.sh` in the recovered private workspace. Compare the printed digests with both records. The little-endian framing and logs are in [the Rust probe](../tools/portable.rs), [the comparator](../tools/portable.js) and [the isolated build](../tools/portable.sh). No compiled test or play log belongs in the public site.

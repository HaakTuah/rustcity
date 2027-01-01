# RustCity · 1 January 2027

[Play RustCity](https://haaktuah.github.io/rustcity/) · [See one morning](https://haaktuah.github.io/rustcity/#morning) · [Play the household preview](https://haaktuah.github.io/rustcity/pr-3/) · [Recover the source](recovery/README.md)

Development is paused. Check [the lead record](https://github.com/HaakTuah/rustcity/issues/2), stop switch, actual sessions, current directions and review holds before starting. This branch preserves the existing work for [#5](https://github.com/HaakTuah/rustcity/issues/5) and [#6](https://github.com/HaakTuah/rustcity/issues/6). Both stay open for independent assessment. No new build, merge, deployment, release, paid service, access change or permanent engine decision follows from this save.

## Try a morning without giving orders

Start in Røst at 06:45. Tap **Homes → Leave street → People**. From 000, choose **Row down → Previous → Previous** to find home 023. Press **Enter**, wait for the camera, choose **Pick roof → Enter** and read **History**. Visit 033, advance 15 minutes, go **Back 23** and read the **Away** events.

Åse wanted company at 06:34. Lars preferred a shower. At 06:47 he finished washing and they both chose to talk. By 06:54 the conversation had raised their trust by two and three points respectively. The journal has three visits and zero orders. The absence is time spent elsewhere in the running town. Leaving a browser closed does not advance it.

In another start, set **Time together** at 129 and spend the day in 106. At 06:58 Knut 258 chooses conversation over breakfast. He leaves at 07:30 instead of 07:15. At job 47 in Røst he arrives after all places have filled. Knut 58 in home 029 earns the displaced 63 kr. In Longyearbyen the walk is shorter. Resident 258 still earns 63 kr, fifteen minutes later. Compare at 16:00 or later there. A missing payment at 15:45 alone would mislead. See [individual decisions](recovery/streets/report/Households.md) and [play controls](recovery/streets/report/PLAY.md).

## Keep the controls distinct

| Version | What to use it for |
|---|---|
| Earlier browser week in `play/` | A generated island and a fixed week. Visit inspects without permitting orders. |
| [Direct routed example](README.md) | An invented street fixture and replayable decisions without a renderer. |
| [Household preview](https://haaktuah.github.io/rustcity/pr-3/) | The mapped 3D client from b4172331, with original routes. The clock can run in the directory and entering another home can change who receives orders. |
| [Current game](https://haaktuah.github.io/rustcity/) | The same Rust rules plus a Bevy street experiment and revised routes around 18 Røst sites. The valley keeps its previous model. Each edition and town has separate browser storage. |

**Why home 080 loses a shift in the week.** Run the [two commands](README.md#who-gained-a-shift) with seed 20261205. At 08:45 the rotation starts at 274. Ascending resident IDs wrap after 499. Jan 310 and Eli 160 get the two places ahead of Liv 260. Bikes at home 130 bring Liv to job 010 at 08:15. Jan still wins the later tie and Eli loses 63 kr. At 21:00 home 080 has 114.01 versus 177.01 kr. The closed Monday record has 110.76 versus 173.76. Use matching cutoffs. The seed and tick determine the starting ID. The last entrant in a batch can differ from the person gaining pay. Show the actual queue and use **Compare** for the changed earner.

## Decisions and open checks

1. **Keep all 500 people equally simulated.** The Rust town owns time, decisions, money and travel. Rendering and selection can change the view. Compare watched, away and restored states and retain a direct uncached execution. A household priority influences eligible proposals. Each person retains an individual choice. The current one-time Talk can interrupt both tasks. Compare a genuine invitation with a cooking partner, both selections and no order. Preserve the six seated minutes, refusal without penalty and later change of mind. Explain the two early automatic food charges before changing rules.
2. **Make the return precise.** Separate events in the absence interval from current status. On the seed 41 fixture, home 99 with bikes, leave at 15:45. Return at 16:00 and advance one quarter versus returning at 16:15. Both should show 63 kr for resident 199. Only the latter was away at payment. Check the timestamp, visible card and actual receipt. Compare 32's pay and time home after both alternatives settle. Label openings before the batch and the cutoff rank. Keep ID numbers distinct from ages.
3. **Protect the player's intent.** Check buying bikes with B in paused route review, Journal and live home separately. Verify one 45 kr debit only when intended. Check Space in Menu on Fast against People and pausing first. Test keyboard and touch load from the selected town with a saved, then cancelled pending meal at the same tick. Check the last day's advice, first action at 023, overlapping figures and rider occlusion. Distinguish looking at a home from directing it.
4. **Review entrances before expanding.** Match the same door to its path, map key, travel distance, journal and outcome. Test short approaches near 500 m boundaries, including valley 45 and island 13 and 0 in the preview. In the artificial fixture moving the shared first roof from −12 to −13 m in both rows should add one metre to routes 0–3, leave 496 unchanged and preserve two walking quarters. A tick alone cannot detect this. Sharing a roof does not pool wallets. Retain the original building as a control. Treat entrances, stairs, service locations and visual detail as estimates. Check recognition with people familiar with both places. Avoid blanket roof replacement or a uniform valley offset.
5. **Measure the client.** Keep camera and inputs fixed. Check frame time, memory, selection and restore on physical phones including Safari. Browser emulation and software graphics cannot settle that question. [Performance](recovery/streets/report/Performance.md) and [portability](recovery/streets/report/Portable.md) measure different things. Preserve the first differing decision rather than relying on a town total.

## Boundaries

- Public drafts stay separate. Preserve [#1](https://github.com/HaakTuah/rustcity/pull/1) at `a3c04d7d`, [#3](https://github.com/HaakTuah/rustcity/pull/3) at `b4172331`, [#4](https://github.com/HaakTuah/rustcity/pull/4) at `2abcf9f8` and [#8](https://github.com/HaakTuah/rustcity/pull/8) at `f2a05678`. Main was `7fec2781`. The original synthetic control stays at `2e5c0ce2`.
- The game starter in #4 came from green agent-core `dbdd310c`. Its combined tree with the game was `67d84fb9f97d23446355738ac8d5c5781a7e8d57`. Inventory found three Cargo manifest and lock pairs, 97 Rust files, seven Python files and eleven JavaScript files. RustCity supplies the Rust runners. Eleven local checks passed on each composition. Hosted Copies, Licences and Rust analysis problems and the distinct assessment in #7/#8 remain open.
- The [published build](https://github.com/HaakTuah/rustcity/actions/runs/53025204190) is on `gh-pages` at `bbe097cc`. Keep each verified playable current through its [separate staging and verification process](recovery/streets/report/Pages.md). The source branches do not auto-promote. Preserve the map offer, terms and credits. Keep raw inputs, research, saves, captures and local products out of source control.

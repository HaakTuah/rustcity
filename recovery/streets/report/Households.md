# While you were in another home

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

**[Play the current build](https://haaktuah.github.io/rustcity/)** · Open the recorded comparisons (`../Field-guide.html#households`) · [Replay instructions](PLAY.md)

Start in Røst at 06:45. In **Homes**, tap **Leave street** once, then **People**. From 000 go **Row down**, **Previous**, **Previous**. Check for home 023. Choose **Enter**, let the camera settle, use **Pick roof**, then **Enter**. Use **History**. Close it, visit 033 with People and advance 15 minutes. Choose **Back 23**. Read the entries marked **Away**. On a keyboard the controls are O, P, arrows, Enter, R, Enter, Y, Esc and period.

**Åse and Lars decided twice.** At 06:34 Åse wanted to talk. Lars chose a shower instead. At 06:47, alone in the household, he finished and they chose to talk. The encounter completed at 06:54. She gained five warmth and two trust. He gained four warmth and three trust, then packed. No conversation, mood, pay or departure command was sent. The replay journal has three selections and a final tick of 28. Each visitor's browser stores its own game. Time advances when the town is running or stepped. The demonstration concerns being elsewhere inside the same town.

## A costly morning

In a fresh game visit home 106 with Aim, Pick roof, Enter after leaving the street study. Use People, down one row, left twice and Enter to visit 129. Choose **Time together** in History. Go back to 106. Choose **Evening**, visit 129 again and read the morning. Look for a proposed task, agreement, completion, travel, employment and actual pay. Open **What if? Compare** to check the result without orders. The recorded panels let you investigate without replacing a save.

The household preference changes only the scores of eligible future proposals. It adds 54 points to talking or to breakfast. Eligibility, travel, available time, personal needs, promises and the other person's choice still matter. Both residents evaluate the same pre-decision circumstances. For the standing priority each must opt in to a conversation. One-time **Talk** follows an earlier, stronger path. It can interrupt a task and start a shared activity when both people are available. It is a poor test of spontaneous agreement. Keep separate labels for asking, committing, starting and completing.

At 06:58 Knut 258 chose conversation ahead of breakfast. Nora 259 was willing. The trace records the state after the minute, 419 minutes since midnight, while the in-game event is labelled by its start at 06:58. Their six seated minutes completed at 07:05. He gained 3 warmth and 3 trust, she gained 5 warmth and 1 trust. He was still eating at 07:15, finished at 07:17 and took the next departure at 07:30. The consequences depend on the town.

| Same seed 20261227, day one | Leave | Arrive | Rank / open places | Pay | Home 129 compared with no orders |
|---|---|---|---|---|---|
| Røst, personal, job 47 | 07:15 | 08:45 | 2 / 3 | 63 kr at 16:45 | 191 kr at 20:00 |
| Røst, together, job 47 | 07:30 | 09:00 | 1 / 0 | 0 | 128 kr at 20:00 |
| Longyearbyen, personal, job 15 | 07:15 | 07:45 | 1 / 6 | 63 kr at 15:45 | Baseline |
| Longyearbyen, together, job 15 | 07:30 | 08:00 | 3 / 6 | 63 kr at 16:00 | Same balance |

The game calculates the rotating starting ID from the town seed and clock tick in `src/schedule.rs`. After accounting for departing staff, the game visits arrivals in ascending resident ID order from that starting point and wraps through zero. Each workplace has its own rank counter. Selection and rendering do not enter the rule. The displayed number of openings is the capacity left before that batch. Admission reserves a place. Only a completed shift pays.

In Røst at 08:45, the start ID was 112. For three openings the order without a priority was 155, **258**, 351, 58. With Knut 258 absent, it became 155, 351, **58**. The first different resident outside the household at the labour market was Knut 58 of home 29. Our returning resident ranked first at 09:00 with zero openings. The other Knut received 63 kr at 16:45. The lost income and the social gain are both real outcomes in this model. Nora still missed job 9. In Longyearbyen the walk is only 30 minutes and the new arrival batch still has room. Here, too, the comparison records a pay difference at 15:45, which vanishes at 16:00. A single snapshot of pay would have drawn the wrong conclusion.

### The earlier home 080 question

The original control uses a different generated island, seed 20261205. At site 010, walking puts Jan 310, Eli 160 and Liv 260 in an 08:45 batch with two places, counted from 274. Jan and Eli work. When home 130 buys bikes, Liv arrives at 08:15 and takes one of those places. Jan still beats Eli in the smaller 08:45 batch. **Liv gains the shift. Jan is the last successful arrival in Eli's batch.** Home 080 falls from 177.01 to 114.01 kr by 21:00. Looking only at Eli's queue cannot establish who gained the wage. Compare workers in both timelines. This is why the current game includes a separate comparison and a visit to another home. The preserved [public instructions](https://github.com/HaakTuah/rustcity/blob/b417233164fd963c3fe8b6899737c7fbf67887cb/README.md#who-gained-a-shift) reproduce the control. Draft #1 remains at a3c04d7d.

## Would you give every home the same advice?

I chose the additional seeds before reading their outcomes, kept the same home and opening time and never searched for a winning run. The numbers below are differences in **home 129's closing cash after seven days**. The bike plan costs 45 kr immediately. Parentheses count shifts gained by this home and lost by other residents.

| Seed | Røst bikes | Valley bikes | Time together, Røst / valley | Breakfast first, Røst / valley |
|---|---:|---:|---:|---:|
| 20261227 | +270 kr (5) | +81 kr (2) | −63 / 0 kr | 0 / 0 kr |
| 448289 | +270 kr (5) | +81 kr (2) | 0 / 0 kr | 0 / 0 kr |
| 786133 | +333 kr (6) | −45 kr (0) | 0 / 0 kr | 0 / 0 kr |

- On the first Røst morning with bikes, Nora 259 earned the job 9 wage Maja 64 would have received. Across the week, 17 people outside home 129 had a changed trip record on at least one day. Only five lost shifts. A new queue rank alone can change the record.
- In the last valley run, 10 people outside 129 had changed records, yet no shift changed hands. The buyers bore the cost. Across every paired day the combined wages at each workplace were conserved. Town household cash after a purchase was 45 kr lower and the shop account got the money.
- In the eight fresh-seed preference comparisons there were **zero changed daily trip records** across all seven days. The saved priorities did change. On the initial seed, breakfast priority affected trip records but had no wage effect in either settlement. This test shows how contingent the example is. It does not estimate a population frequency.

The first useful improvement is a clearer return card. Keep a brief chronology of what the pair wanted, what they managed to do, when a constraint intervened, and the actual pay. Let the player expand the other worker's explanation and inspect the original queue. Put only genuinely observed events on the played timeline. Reserve the words “would have” for an independently replayed comparison with its removed orders named. A total-town counterfactual is for the player. It must never guide a resident's decision. Record uncertainty where an encounter, vacancy or route would not be known to that individual.

## What the controls prove

1. The [predeclared branches](Branch-design.md) start from six saved openings, after 27 quarter-hours. Every played branch leaves for 106 and returns to 129 at tick 80. Selection-only changes preserve every world state, individual minute sequence, pending request and daily record even though the selection histories differ. The direct checks run on a single authoritative Rust world per branch.
2. Three interventions × six openings give 18 comparisons of 645 ticks. For each intervention the run interrupted 11 times and the continuous run agree, including saved bytes at recovery, daily records, command state and stale-request rejection. A pending breakfast survived moving away and reloading. The comparison with the last decision removed and the no-orders comparison both agree with a separately evolved control in these single-decision cases.
3. As a positive control, buying bikes must be detected at tick 27, order index 1, home 129. The bike flag changes immediately, household cash falls by 4,500 øre, shop credit rises by the same amount and nobody has moved. The first-difference table uses one first event per class and an end-of-minute clock. It is a diagnostic, not a complete ledger.
4. The observer captured 126 daily comparisons, 296 changed person-days, 109 first differences and 30 journals. Two clean compilations agree on all 34 deterministic files. The per-person table contains changed rows only. The full-day examples in the journal folder contain 500 rows each. Cash appears twice per home. Never add it across both rows.
5. The 28-day control checked all 2,688 ticks per mapped town against the direct rules with six full restores, including at the end. Going beyond the horizon failed without changing the last save. Separate 2- and 250-household synthetic runs matched with and without the indoor path cache and with weekly restore. The latest mapped suite passed 50 tests. The unchanged earlier client checks cover 0, 2 and all 500 projected residents, two entity orders and both towns. The newer door checks include hidden and live scenes. Scheduled state tests, window replays and actual input trials cover different failure modes.
6. Independent play of the household build and an independent observer of the street study are separate from the lead's replay. None of these is owner acceptance or proof of real-world access. Check the old automatic hunger charge before dawn, the strong one-time action, the small probability of a changed preference under some conditions, and whether a new player recognises the distinction between a filled place and a wage gain.

[Reproduce](../../README.md) · [Timing and client limits](Performance.md) · Machine-readable summary (`../evidence/metrics.json`) · All branches (`../evidence/paired-3/days.tsv`) · People (`../evidence/paired-3/people.tsv`) · First differences (`../evidence/paired-3/first.tsv`)

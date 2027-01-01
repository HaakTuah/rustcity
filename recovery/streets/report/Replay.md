# Reproduce an individual morning

_Local paths in this record refer to the assembled offline kit or its generated outputs. See [recovery](../../README.md) for the inputs._

This is the private copy for Linux x86-64. Keep the game, its studies and any personal saves separate. The public browser editions contain no saved sessions. The small journals here are synthetic test cases for fictional people. Run the commands from the extracted **RustCity-Streets** directory. Inspect the material and verify the package first.

## What happened without an order?

```sh
sha256sum --quiet -c SHA256SUMS
cd linux/headless
./replay_session RustCity.plan RustCity.streets 1 \
  < ../../evidence/journals/RustCity-reconsider-28.play
```

The last tick is 28. All three actions were visits. The history shows the 06:34 refusal, the 06:47 unprompted choice and the 06:54 conversation marked away. There is no order for the conversation. The paired numbers are played / no orders. A positive value in both columns can be the same event in both worlds. Day numbers start at one.

## Who earned the money?

Still inside linux/headless, run the same morning in two places.

```sh
for place in RustCity LongyearCity
do
    ./replay_session "$place.plan" "$place.streets" 1 \
      < "../../evidence/journals/$place-together-80.play"
done
```

Look for 258 in home 129. In Røst he earns 0 / 6300 øre, while 58 in home 29 earns 6300 / 0. In the valley 258 earns 6300 / 6300 and is paid later in the played version. For every individual row, including unchanged people, open the two full island (`../evidence/journals/RustCity-together.tsv`) and valley (`../evidence/journals/LongyearCity-together.tsv`) tables. Each has 500 records. The household's balance and food spending appear on both individual rows. Count the household once.

The final seven-day journal can answer questions about a particular earlier day. Change the day argument from 1 to 7 to see the seventh day's work. The header, direct reload and final total always apply through the last tick in the supplied journal.

```sh
./replay_session RustCity.plan RustCity.streets 1 \
  < ../../evidence/paired-3/RustCity-20261227-together-final.play
./replay_session LongyearCity.plan LongyearCity.streets 7 \
  < ../../evidence/paired-3/LongyearCity-786133-bike-final.play
```

The first journal continues to tick 672. It reports a 121.50 / 184.50 kr balance for home 129 at the end of day one. The shorter tick 80 visit shows 128 / 191 kr. Later food charges explain the different cutoff. Both give the same 63 kr gap. The valley bike example ends 45 kr down. Never substitute a graph or a slot from the PR version.

## Try your own or check them all

```sh
./rustcity play-mapped RustCity.plan RustCity.streets
```

The direct terminal starts at midnight. Use `step 27`, `select 129` and the displayed commands. It has its own direct snapshot format. Keep the original journal for graphical comparisons and pending plans. Put personal game files in a writable copy.

For an automatic comparison, return to the extracted RustCity-Streets directory.

```sh
cd ../..
python3 -IB tools/replay_cases.py linux/headless evidence
```

The [checker](../tools/replay_cases.py) verifies the delivered executable, four map inputs and the 34 deterministic digests (`../evidence/paired-3/consistent.sha256`). It starts the executable separately for two short returns, six opening states, 42 control days and 126 intervention days. For each changed person-day it compares home, job, times, rotation, queue position, available places, admission, wages and meeting counts. It cross-checks the two-person household budget, the winning and losing workers and town wage totals. The CLI also reloads each reconstructed direct game. This tests consistency across two reporting paths through the same rules. It cannot establish that real schedules work this way.

Run one (`../evidence/delivery-1.log`) and run two (`../evidence/delivery-2.log`) both matched 176 invocations, 126 daily comparisons and all 296 changed person-days. The length-prefixed reports give SHA-256 `3f679f6d5c39369b6d3c085c292300caea6204bf112d32e3bf56c3cefd74181b`. The checker pins the exact delivered executable. A fresh local build may have a different binary digest. Review and compare it separately using [the source recovery](../../README.md) and [the cross-platform checks](Portable.md). The tutorial and all reported outcomes are independent of a network service.

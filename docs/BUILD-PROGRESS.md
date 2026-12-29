# Frozen playable checkpoint

Commit `2e5c0ce2399a02b781f83a69e8bef3cceecf8e68` preserves the synthetic
week, terminal town and recorded comparison. The [game brief](GAME.md)
defines the controls. The [README](../README.md) covers local builds,
saves and a repeatable comparison at home 080.

## Reproduce the checks

Run the [standard checks](../README.md#check-the-controls) from the project
root. With Python Playwright and Chromium installed, add the live browser
checks and run the original page checks separately.

```sh
bash play/check.sh --browser
python3 check_household.py
```

The live checks compare downloaded weeks with native replays at widths of
320, 390 and 1280 pixels. These checks cover the synthetic controls. The
3D experience needs its own gameplay evidence.

## Compare a week of bike purchases

```sh
cargo run --release --locked --offline --example household -- --survey
```

The [six recorded comparisons](../evidence/household-survey.txt) cover two
layouts, two seeds and two population sizes. In the first row, 216 of 250
households finish richer when each is the sole buyer in its own run. When
every household buys, 76 finish richer. Both comparisons use the same week
with no buyers as the baseline. The town pays for 2,100 shifts with no
buyers and 2,100 with everyone buying.

# Playable work

## One household, one week

The [game page](GAME.md) is the brief. Work in the local gameplay branch. Keep the original terminal and generated comparison intact. Keep the agent-core proposal separate.

1. Give the existing Rust simulation a live household controller that also works headlessly. Test the initial decision by resident, day and place. Check the same inputs in the browser and the native runner.
2. Play the morning on the screen. Follow both workers, visit the other end of a lost shift, understand the tie order and play until the week closes.
3. Keep a schedule of accepted inputs so the week survives a restart. Test the same seed and orders after replay. Try fixed choices and choices made from the moment, measuring income, conversations and individual outcomes.
4. Play the full loop on a phone and desktop. Record friction and the next change separately from the rules as built.

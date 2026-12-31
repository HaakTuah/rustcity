# Playing RustCity

## Who uses it

RustCity is for players who want to understand a community by living in
different households. The aim is to explore freely, care about the people
at one table and discover how their decisions affect strangers.

## What it does

RustCity is an original open-world 3D life simulation. The first playable
3D milestone uses Rust and Bevy.
Fly over the settlement and pick any building.
Choose a household, go inside and help plan the morning. Stay at the table
for a conversation or hurry someone out the door. Follow them to work.
When a shift changes hands, visit the home that lost the income. Take
control there and see what that household can afford. Return to the first
home to see how its day and relationships have unfolded. Save, resume and
continue from that moment.

Set a household priority and spend the morning elsewhere. Each resident
weighs their own needs against that aim. A conversation needs two willing
people. They can disagree, come back to it later, or run out of shared time.
On return, read their choices and see how the working day turned out for
them and for a neighbour. Visit the other home or try a different plan
tomorrow. A separate comparison can test whether an order made a difference.

All residents get the same simulation detail. A change of camera, a switch
of household or an unloaded scene must leave everyone's routines, travel,
pay and relationships intact. The [3D client](../window/README.md) runs
locally. The repository contains its source. Town packs and builds stay local.

## What it is not

The synthetic towns are frozen controls. Directing one home in the browser
or comparing recorded histories covers only part of the intended game.

## What is not known

Can a new player discover the shift desk and explain a lost wage without
help? Check this by asking players to follow a worker, inspect the queue
and visit a second home. Compare the resulting save with direct replay
after a routine and a journey. Test keyboard navigation, readable controls
and frame times on both clients with the same local inputs.

## Milestones

- #5 Play a working day across two households in a 3D settlement.

## Frozen control · A week at home

This is the specification for the preserved synthetic week. In each town,
500 people in 250 households share one clock. Direct one home for seven
days. Visit any other home to inspect its day. A visit pauses the clock and
keeps control with the original home. Starting a new week lets you choose
another household.

Two people share a table, a stove, a shower and a budget. Decide whose time
to protect. Finish a conversation, prioritise a departure or buy bikes.
Watch the journey and check who already had a place when the workers
arrived. The daybook keeps past decisions and outcomes. The skill is
reading a morning and predicting consequences. Players can look up earlier
events.

In the two opening challenges, win by reaching Sunday's cash reserve and
conversation target together. Home 130 needs 375 kr and two completed talks
in the first challenge, 625 kr and three in the second. A full shift pays
63 kr. Meeting the goals adds no bonus. Other seeds and homes offer open
weeks.

### Screen and pacing

The first meaningful choice has a ten-second design target. The clock
waits at decisions. Show both residents and the immediate choice together,
even on a phone. Keep detailed comparisons in the daybook. Use the
cutaway interior, moving workers, yellow action buttons, names and symbols
to make the next choice readable. The control supports keys, touch, a
pointer and reduced motion.

## Other frozen controls

The [interactive town](../README.md#run-the-original-town) lets the player
switch homes and advance one settlement. The [recorded comparison](../README.md#replay-six-minutes-together)
lets the player revisit the same morning along four histories.

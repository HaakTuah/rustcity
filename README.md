# RustCity

RustCity is an original open-world 3D community and life simulation in
development. The [Bevy client](window/README.md) uses one Rust simulation
on desktop and WebAssembly. This source checkout omits all settlement data.
Playing the 3D client requires a separately prepared local pack.

**The intended experience** begins above a settlement. Fly over it, pick
any building, choose a household and step inside. Help someone plan their
morning. Follow them to work. See who missed out on a wage and how a
hurried goodbye affected a relationship. Take over another home, return
to the first, then save and resume. Everyone lives on the same clock.
Every resident is simulated in full detail regardless of the camera,
the active household or which scenes are loaded.

Read the [3D controls and test guide](window/README.md) to work on the
current game. To play without a map pack, use the preserved live week
below. The [game brief](docs/GAME.md) describes the three synthetic controls.

## Check a continuous town

The new [working day](https://github.com/HaakTuah/rustcity/issues/6)
uses one Rust game. Start with a small invented street network, 250
households and 500 people. Use the same Rust tools as the live week.

```sh
cargo run --release --locked --offline --example replay_session -- --sample
cargo test --release --locked --offline --test portable_session
```

Read each pair as **played / no orders**. A hire reserves a place on
arrival. Only a completed shift earns pay. Check a worker's arrival,
tie rank and pay alongside the other workers and the household budget.
The tests compare the full state against direct Rust every quarter hour
and resume during a routine and a journey. The sample is opt-in. A bad
street file stops the game.

**Play with a local plan and graph.** In a private working directory, run
`rustcity play-mapped "$PLAN" "$STREETS"` with the compiled terminal binary.
Full household routines are active at midnight. Use `step 27` for the same
06:45 opening as the 3D client. `select N` chooses a home. `bike` buys bikes
for its residents. `save N` writes a numbered direct snapshot in the current
directory. `load N` replaces the current town and shows the loaded map and time.
It can open another fully routed town. During mapped play it refuses saves
without street routes and full routines.

The original experiments remain available as `mapped PLAN [GRAPH]` for
verification and `play-control PLAN [GRAPH]` for interactive use. These start
with routines off and use the old grid distances if you omit the graph.
Use `resume N` to reopen an old terminal slot explicitly. Direct snapshots
and the graphical client's session files serve different purposes.

To check a local session, pass its original plan and street files, a
one-based day already played and the saved orders on standard input.
Keep these files outside the checkout.

```sh
cargo run --release --locked --offline --example replay_session -- "$PLAN" "$STREETS" 1 < "$SAVE"
```

The day selects the comparison and household rows, through that day's
midnight or the last completed tick, whichever came first. The two people
in a home share its balance, bike and food costs. Count those amounts once.
The totals and optional export cover the whole session through its last
tick, even when you ask about an earlier day. Each shows its cutoff.
Give a fresh path after the day to export a direct game snapshot. It
contains the layout and street graph. Keep the original saved orders for
pending requests and the journal. Avoid sharing these files.

## Play A week at home

Would you cut a conversation short to make it to work? At 06:45 in home
130, Liv and Iver have six minutes left to talk. Liv wants a shower and
breakfast before leaving at 07:15.

From the project root, use Python 3 and Rust 1.85 or later with Cargo and
the `wasm32-unknown-unknown` target installed.

```sh
python3 play/build.py
```

Open **RustCity.html** in the **play** folder. The page runs offline.
To rebuild an existing page, run `python3 play/build.py --replace`.

1. Choose **Stay & talk**, then **Cook breakfast**. Follow Liv to 08:45
   and choose **See the queue**.
2. Close the queue. Press **S** for **Options** and choose **Save file**.
   To resume, use **Open file** and **Open week**. A week file records
   the starting town, seed, home and orders.
3. In **Options**, choose **New week** and the first challenge. Select
   **Bikes** and **Buy for 45 kr**. Keep the same breakfast plan. At
   08:45 choose **Visit 080** to see who lost a shift.

To replay a download in the terminal, put it in the project root as
**morning.json** and run

```sh
python3 play/replay.py morning.json --view 080
```

## Who gained a shift?

Run Monday twice from the same opening. These commands need only Rust
and Cargo.

```sh
cargo run --release --locked --offline --manifest-path play/Cargo.toml -- island 20261205 130 evening --view 080
cargo run --release --locked --offline --manifest-path play/Cargo.toml -- island 20261205 130 bikes evening --view 080
```

Home 130 makes the decisions. `bikes` buys one plan for both residents.
`evening` advances the whole town to 21:00. `--view 080` reads home
080's results. Omit it to see Liv's row or use `--view 155` for Jan's.

At site 010, the seed and clock tick set the 08:45 arrival order. The
rotation starts at resident **274** and wraps after 499. For a three-way
tie the order is **Jan (310)**, **Eli (160)**, then **Liv (260)**.

| Monday | Liv arrives | Places left at 08:45 | Home 080 at 21:00 |
| --- | --- | --- | --- |
| Walk | 08:45 | Two, taken by Jan and Eli | 177.01 kr |
| Bikes | 08:15 | One, taken by Jan | 114.01 kr |

Jan wins the tie both times. **Liv gains the shift and Eli loses 63 kr.**
Only a completed shift pays. The same capacity, travel and tie rules
apply to every resident. In the terminal, compare **Home kr** with
**Alone kr**, the same home's balance without player orders.

## Run the original town

```sh
cargo run --release --locked --offline -- play rustcity
```

This interactive terminal starts at midnight with a different seed.
Enter `routine full` before the first step, then `select 130`, `step 4`
and `show`. Four steps advance everyone by an hour. Try `select 080`
and `town`. Use `save 0` with an empty slot, `load 0` to restore it
and `help` for controls. These town saves are separate from week files.

## Replay Six minutes together

```sh
cargo run --release --locked --offline --example household -- six-minutes.html
```

Open **six-minutes.html** offline. Choose **Stay and talk**, **Next change**,
**After shift** and **Visit 080**. Toggle **Bike plan** or try **On time · 130**
to compare four recorded histories per town. Use a fresh filename for
each export.

## Check the controls

```sh
bash play/check.sh
```

Use the browser build tools above plus Bash, Node.js, Clippy and rustfmt.
The script checks both Rust packages and compares native and WebAssembly
views and full saves. See [the frozen checkpoint](docs/BUILD-PROGRESS.md)
for browser tests and the weekly survey. The [building example](BUILDINGS.md)
uses four invented buildings. Keep generated pages and saves out of version
control.

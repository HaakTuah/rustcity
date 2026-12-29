# RustCity

RustCity is an original open-world 3D community and life simulation in
development. Its first Rust and Bevy client is local and unpublished.

**The intended experience** begins above a settlement. Fly over it, pick
any building, choose a household and step inside. Help someone plan their
morning. Follow them to work. See who missed out on a wage and how a
hurried goodbye affected a relationship. Take over another home, return
to the first, then save and resume. Everyone lives on the same clock.
Every resident is simulated in full detail regardless of the camera,
the active household or which scenes are loaded.

This checkout preserves three playable controls in synthetic towns. Start
with the live week below. The [game brief](docs/GAME.md) describes the
scope of each.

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

Open `six-minutes.html` offline. Choose **Stay and talk**, **Next change**,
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

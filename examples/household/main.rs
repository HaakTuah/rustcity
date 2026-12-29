//! Record two choices made together in two synthetic towns.
//! Only bounded numeric rows enter the page. No file or network inputs.
#![forbid(unsafe_code)]
use rustcity::{
    Game, IndoorCache, Map, Mind, MorningRecord, Phase, Stage, World, BIKE_PRICE, MEAL_PRICE,
    TICKS_PER_DAY, WAGE,
};
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::Path;

mod survey;

const SEED: u64 = 20261205;
const FOCUS: usize = 130;
const START: u32 = 27;
const TOMORROW: u32 = 118;
const WEEK: u32 = TICKS_PER_DAY * 7;
const HOMES: usize = 250;
type Person = [u32; 22];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    minute: u16,
    cash: i64,
    race: u8,
    pair: [Person; 2],
    bike: bool,
}
type Town = Vec<Vec<Row>>;

fn person(w: &World, i: usize, m: Mind, hunger: u8, meals: u32) -> Person {
    let p = &w.residents[i];
    let (phase, left) = match p.phase {
        Phase::Home => (0, 0),
        Phase::Outbound(t) => (1, t),
        Phase::Working(t) => (2, t),
        Phase::Inbound(t) => (3, t),
    };
    let b = m.bond;
    [
        phase,
        u32::from(left),
        m.activity as u32,
        u32::from(m.position),
        u32::from(m.remaining),
        u32::from(hunger),
        u32::from(m.hygiene_need),
        u32::from(m.social_need),
        u32::from(b.warmth),
        u32::from(b.trust),
        u32::from(b.meetings),
        u32::from(m.breakfasts),
        u32::from(m.showers),
        u32::from(m.delays),
        w.departure(i) * 15,
        p.shifts,
        p.denials,
        p.job as u32,
        u32::from(m.priority),
        meals,
        u32::from(p.commute(w.households[p.household].bike)) * 15,
        p.travel_ticks * 15,
    ]
}

fn add(rows: &mut Vec<Row>, row: Row) {
    if let Some(&last) = rows.last() {
        assert!(last.minute < row.minute);
        if last
            == (Row {
                minute: last.minute,
                ..row
            })
        {
            return;
        }
    }
    rows.push(row);
}

fn boundary(town: &mut Town, w: &World, races: &[u8]) {
    let life = w.routines().unwrap();
    for (h, rows) in town.iter_mut().enumerate() {
        add(
            rows,
            Row {
                minute: (w.tick * 15) as u16,
                race: races[h],
                cash: w.households[h].cash,
                bike: w.households[h].bike,
                pair: std::array::from_fn(|k| {
                    let i = h * 2 + k;
                    let p = &w.residents[i];
                    person(w, i, life.people[i], p.hunger, p.meals)
                }),
            },
        );
    }
}

fn opening(map: Map, homes: usize, seed: u64) -> Result<Game, String> {
    let mut g = Game::town(map, homes, seed)?;
    g.enable_routines(Stage::Context)?;
    g.select(FOCUS)?;
    for _ in 0..START {
        g.tick()?;
    }
    Game::load(&g.save())
}

fn morning(town: &mut Town, races: &mut [u8], w: &World, frames: Vec<MorningRecord>) {
    for frame in frames {
        let h = frame.household;
        let race = frame.contested.map_or(0, |a| a as u8);
        if frame.minute % 15 == 0 {
            races[h] = race;
            continue;
        }
        // Departure/arrival/shift counters are constant between boundaries.
        add(
            &mut town[h],
            Row {
                minute: frame.minute,
                cash: frame.cash,
                bike: w.households[h].bike,
                race,
                pair: std::array::from_fn(|k| {
                    person(
                        w,
                        2 * h + k,
                        frame.minds[k],
                        frame.hunger[k],
                        frame.meals[k],
                    )
                }),
            },
        );
    }
}

fn history(g: &Game, priority: bool, bike: bool) -> Result<Town, String> {
    let mut game = g.clone();
    if bike {
        game.buy_bike()?;
    }
    if priority {
        game.on_time(0)?;
    }
    let mut control = game.clone();
    let mut cache = IndoorCache::default();
    let mut town = vec![vec![]; HOMES];
    boundary(&mut town, game.world(), &[0; HOMES]);
    for t in START..WEEK {
        // Observe other homes. After a full round every home has been selected.
        game.select(((t - START) as usize * 13 + 80) % HOMES)?;
        let mut races = [0; HOMES];
        if t < TOMORROW {
            morning(
                &mut town,
                &mut races,
                control.world(),
                game.tick_observed(&mut cache)?,
            );
        } else {
            game.tick_with_paths(&mut cache)?;
        }
        control.tick()?;
        if [30, 48, 84, TOMORROW, 438, WEEK].contains(&(t + 1)) {
            let saved = game.save();
            game = Game::load(&saved)?;
            assert_eq!(game.save(), saved);
            cache = IndoorCache::default();
        }
        assert_eq!(
            control.world(),
            game.world(),
            "different worlds at tick {}",
            t + 1
        );
        if t < TOMORROW || (t + 1) % TICKS_PER_DAY == 0 {
            boundary(&mut town, game.world(), &races);
        }
    }
    game.select(FOCUS)?;
    assert_eq!(control.save(), game.save());
    Ok(town)
}

fn append_rows(out: &mut String, rows: &[Row]) {
    out.push('[');
    for (index, r) in rows.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        write!(
            out,
            "[{},{},{},{:?},{:?},{}]",
            r.minute,
            r.cash,
            r.race,
            r.pair[0],
            r.pair[1],
            u8::from(r.bike)
        )
        .unwrap();
    }
    out.push(']');
}

// The first history is complete. Later histories only replace homes that differ.
fn append_town(out: &mut String, town: &Town, baseline: &[Vec<Row>]) {
    out.push('[');
    for (h, rows) in town.iter().enumerate() {
        if h != 0 {
            out.push(',');
        }
        if baseline.get(h) == Some(rows) {
            out.push_str("null");
        } else {
            append_rows(out, rows);
        }
    }
    out.push(']');
}

// The fifth control has no departure order. Only the two settlement snapshots
// needed to compare a whole town buying with one home buying enter the page.
fn all_buy(g: &Game) -> Result<Vec<[i64; 5]>, String> {
    let all = history(&survey::buy_for_all(g)?, false, false)?;
    Ok(all
        .iter()
        .map(|rows| {
            let first = rows.iter().rev().find(|r| r.minute <= 1440).unwrap();
            let last = rows.last().unwrap();
            let [a, b] = last.pair;
            [
                last.cash,
                i64::from(a[15] + b[15]),
                i64::from(a[19] + b[19]),
                i64::from(first.pair[0][5]),
                i64::from(first.pair[1][5]),
            ]
        })
        .collect())
}

fn data() -> Result<String, String> {
    let floor = MorningRecord::walkable();
    let mut out = format!("[{floor:?},[{BIKE_PRICE},{MEAL_PRICE},{WAGE}]");
    let mut controls = Vec::new();
    for map in [Map::RustCity, Map::LongyearCity] {
        let g = opening(map, HOMES, SEED)?;
        let walk = history(&g, false, false)?;
        out.push_str(",[");
        append_town(&mut out, &walk, &[]);
        for (priority, bike) in [(true, false), (false, true), (true, true)] {
            out.push(',');
            append_town(&mut out, &history(&g, priority, bike)?, &walk);
        }
        out.push(']');
        controls.push(all_buy(&g)?);
    }
    write!(out, ",{controls:?}]").unwrap();
    // Debug formatting inserts spaces between the numbers in fixed-size rows.
    out.retain(|c| c != ' ');
    Ok(out)
}

fn export(path: &Path) -> Result<(), String> {
    let html = include_str!("../../view/home.html")
        .replace("/*STYLE*/", include_str!("../../view/home.css"))
        .replace("/*SCRIPT*/", include_str!("../../view/home.js"))
        .replace("/*DATA*/", &data()?);
    let mut out = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|_| "Choose a new local HTML file in a writable directory.")?;
    out.write_all(html.as_bytes())
        .and_then(|()| out.sync_all())
        .map_err(|_| "Could not finish writing the new page.".to_owned())
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "--survey" {
        return survey::run();
    }
    if args.len() != 1
        || Path::new(&args[0])
            .extension()
            .is_none_or(|ext| ext != "html")
    {
        return Err("Supply a new HTML destination ending in .html.".into());
    }
    export(Path::new(&args[0]))
}

#[cfg(test)]
mod tests;

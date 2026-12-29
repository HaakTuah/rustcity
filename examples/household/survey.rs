//! Paired tests for the opening shown in the household viewer.
//! Each alternative runs the whole town, with the buyer unattended.
use super::{opening, Game, IndoorCache, Map, World, HOMES, SEED, WEEK};
use rustcity::{Activity, BIKE_PRICE};

struct Week {
    evening: Vec<i64>,
    end: Game,
}

fn finish(mut game: Game) -> Result<Week, String> {
    let mut cache = IndoorCache::default();
    while game.world().tick < 84 {
        game.tick_with_paths(&mut cache)?;
    }
    let evening = game.world().households.iter().map(|h| h.cash).collect();
    while game.world().tick < WEEK {
        game.tick_with_paths(&mut cache)?;
    }
    Ok(Week { evening, end: game })
}

fn solo(base: &Game, home: usize, protect: bool, bike: bool) -> Result<Week, String> {
    let mut game = base.clone();
    game.select(home)?;
    if bike {
        game.buy_bike()?;
    }
    if protect {
        game.on_time(0)?;
    }
    game.select((home + 1) % game.world().households.len())?;
    finish(game)
}

fn shifts(w: &World) -> i64 {
    w.residents.iter().map(|p| i64::from(p.shifts)).sum()
}

fn pair(w: &World, h: usize) -> (i64, u32) {
    let [a, b] = [&w.residents[2 * h], &w.residents[2 * h + 1]];
    (
        i64::from(a.shifts + b.shifts),
        a.travel_ticks + b.travel_ticks,
    )
}

// Measure the difference directly. A purchase may affect food as well as wages.
fn richer(h: usize, walk: &Week, ride: &Week) -> [bool; 2] {
    [
        ride.evening[h] > walk.evening[h],
        ride.end.world().households[h].cash > walk.end.world().households[h].cash,
    ]
}

#[derive(Default)]
struct Counts {
    first: usize,
    week: usize,
    faster: usize,
    paid_delta: i64,
    changed_meals: usize,
    cash_delta: i64,
    lost_shifts: usize,
}

impl Counts {
    fn record(&mut self, h: usize, walk: &Week, ride: &Week) {
        let a = walk.end.world();
        let b = ride.end.world();
        let (before, slow) = pair(a, h);
        let (after, fast) = pair(b, h);
        let cash = b.households[h].cash - a.households[h].cash;
        let meals = |w: &World| i64::from(w.residents[2 * h].meals + w.residents[2 * h + 1].meals);
        let food = meals(b) - meals(a);
        assert!(b.households[h].bike && !a.households[h].bike);
        assert_eq!(
            cash,
            (after - before) * rustcity::WAGE - BIKE_PRICE - food * rustcity::MEAL_PRICE
        );
        let [first, week] = richer(h, walk, ride);
        self.first += usize::from(first);
        self.week += usize::from(week);
        self.faster += usize::from(fast < slow);
        self.paid_delta += after - before;
        self.changed_meals += usize::from(food != 0);
        self.cash_delta += cash;
        self.lost_shifts += usize::from(after < before);
    }
}

#[derive(Default)]
struct Survey {
    solo: Counts,
    group: Counts,
    paid_none: i64,
    paid_all: i64,
    others: i64,
    talking: usize,
    flips: [usize; 2],
}

pub(super) fn buy_for_all(base: &Game) -> Result<Game, String> {
    let mut game = base.clone();
    for h in 0..base.world().households.len() {
        game.select(h)?;
        game.buy_bike()?;
    }
    game.select(base.active())?;
    Ok(game)
}

fn compare(map: Map, homes: usize, seed: u64) -> Result<Survey, String> {
    let base = opening(map, homes, seed)?;
    let none = finish(base.clone())?;
    let mut totals = Survey {
        paid_none: shifts(none.end.world()),
        ..Survey::default()
    };
    for h in 0..homes {
        let bike = solo(&base, h, false, true)?;
        totals.solo.record(h, &none, &bike);
        totals.others += shifts(bike.end.world()) - totals.paid_none;
        let members = &base.world().routines().unwrap().people[2 * h..2 * h + 2];
        if members.iter().all(|m| m.activity == Activity::Talk) {
            totals.talking += 1;
            let early = solo(&base, h, true, false)?;
            let both = solo(&base, h, true, true)?;
            let usual = richer(h, &none, &bike);
            let protected = richer(h, &early, &both);
            for i in 0..2 {
                totals.flips[i] += usize::from(usual[i] != protected[i]);
            }
        }
    }
    totals.others -= totals.solo.paid_delta;
    let all = finish(buy_for_all(&base)?)?;
    totals.paid_all = shifts(all.end.world());
    for h in 0..homes {
        totals.group.record(h, &none, &all);
    }
    let external = |w: &World| w.external.payroll + w.external.shop;
    assert_eq!(
        totals.group.cash_delta,
        external(none.end.world()) - external(all.end.world())
    );
    Ok(totals)
}

fn survey(map: Map, homes: usize, seed: u64) -> Result<String, String> {
    let result = compare(map, homes, seed)?;
    let solo = result.solo;
    let all = result.group;
    Ok(format!(
        concat!(
            "{:?} people={} seed={} paid_none={} paid_all={} ",
            "solo_richer_day1={} solo_richer_week={} solo_faster={} ",
            "solo_shift_delta={} other_shift_delta={} solo_changed_meals={} ",
            "all_richer_day1={} all_richer_week={} talking={} ",
            "protect_flips_day1={} protect_flips_week={} ",
            "solo_lost_shifts={} all_lost_shifts={} all_cash_delta_cents={}"
        ),
        map,
        2 * homes,
        seed,
        result.paid_none,
        result.paid_all,
        solo.first,
        solo.week,
        solo.faster,
        solo.paid_delta,
        result.others,
        solo.changed_meals,
        all.first,
        all.week,
        result.talking,
        result.flips[0],
        result.flips[1],
        solo.lost_shifts,
        all.lost_shifts,
        all.cash_delta
    ))
}

pub(super) fn run() -> Result<(), String> {
    for (homes, seed) in [(HOMES, SEED), (HOMES, 20261227), (1000, SEED)] {
        let other = std::thread::spawn(move || survey(Map::LongyearCity, homes, seed));
        let here = survey(Map::RustCity, homes, seed);
        let there = other
            .join()
            .map_err(|_| "Household survey worker stopped.")?;
        println!("{}\n{}", here?, there?);
    }
    Ok(())
}

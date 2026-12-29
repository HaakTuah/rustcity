//! Paired what-if trials. Vary one purchase at a time and re-run the entire population.
//! Each worker owns complete towns. There is no concurrency inside a simulated world.
use crate::experiment::{CHOICE_TICK, SEED};
use rustcity::*;
use std::thread;

const HOMES: usize = 250;
const END: u32 = 7 * TICKS_PER_DAY;
const SEEDS: usize = 32;

#[derive(Clone, Copy, Default, Debug)]
struct Stats {
    trials: usize,
    faster: usize,
    gains: usize,
    losses: usize,
    richer: usize,
    extra_shifts: i64,
    other_shifts: i64,
    missed: usize,
    ties: usize,
    changed_jobs: usize,
    different_sign: usize,
}

impl Stats {
    fn merge(&mut self, more: Self) {
        self.trials += more.trials;
        self.faster += more.faster;
        self.gains += more.gains;
        self.losses += more.losses;
        self.richer += more.richer;
        self.extra_shifts += more.extra_shifts;
        self.other_shifts += more.other_shifts;
        self.missed += more.missed;
        self.ties += more.ties;
        self.changed_jobs += more.changed_jobs;
        self.different_sign += more.different_sign;
    }

    fn report(self, map: Map, seeds: &str) {
        println!("{map:?} seeds={seeds} trials={} faster={} more_shifts={} fewer_shifts={} higher_cash={} buyer_shift_delta={} others_shift_delta={} runs_with_missed_departures={} baseline_tied_cutoffs={} changed_town_shift_totals={} cash_and_shift_gains_disagree={}",
            self.trials,self.faster,self.gains,self.losses,self.richer,self.extra_shifts,self.other_shifts,self.missed,self.ties,self.changed_jobs,self.different_sign);
    }
}

fn household(w: &World, id: usize) -> (i64, u32) {
    let pair = &w.residents[2 * id..2 * id + 2];
    (
        i64::from(pair[0].shifts + pair[1].shifts),
        pair[0].travel_ticks + pair[1].travel_ticks,
    )
}

fn shifts(w: &World) -> i64 {
    w.residents.iter().map(|r| i64::from(r.shifts)).sum()
}

// A split decision means at least one arrival won and one lost at that site on the same tick.
// In this seven-day model every arrival precedes the first possible shift completion.
fn run_baseline(game: &mut Game) -> Result<usize, String> {
    let mut ties = 0;
    let mut outcomes = vec![0u8; game.world().workplaces.len()];
    while game.world().tick < END {
        let arrivals: Vec<_> = game
            .world()
            .residents
            .iter()
            .enumerate()
            .filter_map(|(id, r)| (r.phase == Phase::Outbound(1)).then_some(id))
            .collect();
        game.tick()?;
        if arrivals.is_empty() {
            continue;
        }
        outcomes.fill(0);
        for id in arrivals {
            let r = &game.world().residents[id];
            outcomes[r.job] |= match r.phase {
                Phase::Working(SHIFT_TICKS) => 1,
                Phase::Inbound(_) => 2,
                _ => return Err("Arrival received no workplace decision.".into()),
            };
        }
        ties += outcomes.iter().filter(|&&bits| bits == 3).count();
    }
    Ok(ties)
}

fn paired(map: Map, seed: u64) -> Result<Stats, String> {
    let mut start = Game::town(map, HOMES, seed)?;
    for _ in 0..CHOICE_TICK {
        start.tick()?;
    }
    let mut baseline = start.clone();
    let mut s = Stats {
        ties: run_baseline(&mut baseline)?,
        ..Stats::default()
    };
    let control = baseline.world();
    let paid = shifts(control);
    for buyer in 0..HOMES {
        let mut played = start.clone();
        played.select(buyer)?;
        played.buy_bike()?;
        played.select((buyer + 1) % HOMES)?;
        while played.world().tick < END {
            played.tick()?;
        }
        let result = played.world();
        if result.total_money() != control.total_money() || !result.households[buyer].bike {
            return Err(format!(
                "Invalid comparison at seed {seed} household {buyer}."
            ));
        }
        let (before, walk) = household(control, buyer);
        let (after, ride) = household(result, buyer);
        s.trials += 1;
        s.faster += usize::from(ride < walk);
        s.gains += usize::from(after > before);
        s.losses += usize::from(after < before);
        let richer = result.households[buyer].cash > control.households[buyer].cash;
        let town_shifts = shifts(result);
        s.richer += usize::from(richer);
        s.different_sign += usize::from(richer != (after > before));
        s.changed_jobs += usize::from(town_shifts != paid);
        s.extra_shifts += after - before;
        s.other_shifts += (town_shifts - after) - (paid - before);
        s.missed += usize::from(result.residents.iter().any(|r| r.missed > 0));
    }
    Ok(s)
}

pub fn run() -> Result<(), String> {
    let maps = [Map::RustCity, Map::LongyearCity];
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    // Use a fixed task order and integer reductions, independent of scheduling.
    let mut handles = Vec::new();
    for worker in 0..workers {
        handles.push(thread::spawn(move || -> Result<[Stats; 4], String> {
            let mut partial = [Stats::default(); 4];
            for i in (worker..2 * (SEEDS + 1)).step_by(workers) {
                let map = i % 2;
                let n = i / 2;
                let seed = if n == 0 { SEED } else { n as u64 };
                let group = if n == 0 { map } else { 2 + map };
                partial[group].merge(paired(maps[map], seed)?);
            }
            Ok(partial)
        }));
    }
    let mut totals = [Stats::default(); 4];
    let results: Vec<_> = handles.into_iter().map(|h| h.join()).collect();
    for result in results {
        for (total, part) in totals
            .iter_mut()
            .zip(result.map_err(|_| "Survey worker stopped.")??)
        {
            total.merge(part);
        }
    }
    for (i, s) in totals.into_iter().enumerate() {
        let seeds = if i < 2 {
            SEED.to_string()
        } else {
            format!("1..={SEEDS}")
        };
        s.report(maps[i % 2], &seeds);
    }
    Ok(())
}

//! Full-state differential trials. No timing or camera information feeds the model.
use rustcity::*;

pub const SEED: u64 = 20261227;
pub const CHOICE_TICK: u32 = 12;

fn same(expected: &World, observed: &World, label: &str) -> Result<(), String> {
    if expected != observed {
        return Err(format!("{label} differs at tick {}.", expected.tick));
    }
    Ok(())
}

fn match_game(expected: &Game, observed: &Game, label: &str) -> Result<(), String> {
    same(expected.world(), observed.world(), label)?;
    if expected != observed {
        return Err(format!(
            "{label} has a different view at tick {}.",
            expected.world().tick
        ));
    }
    Ok(())
}

fn snapshot(source: &Game, label: &str) -> Result<Game, String> {
    let bytes = source.save();
    let loaded = Game::load(&bytes)?;
    match_game(source, &loaded, label)?;
    if loaded.save() != bytes {
        return Err("The restored bytes differ.".into());
    }
    println!(
        "{label} tick={} bytes={} full_state=equal",
        source.world().tick,
        bytes.len()
    );
    Ok(loaded)
}

fn choice(game: &mut Game, buyer: usize) -> Result<(), String> {
    game.select(buyer)?;
    game.buy_bike()?;
    game.select(usize::from(buyer == 0))
}

fn sum(w: &World, field: impl Fn(&Resident) -> u32) -> u32 {
    w.residents.iter().map(field).sum()
}

fn compare_buyer(a: &World, played: &Game, buyer: usize) -> Result<(), String> {
    let b = played.world();
    let away = played.active();
    let before = &a.households[buyer];
    let after = &b.households[buyer];
    let travel = |w: &World| {
        sum(w, |r| {
            if r.household == buyer {
                r.travel_ticks
            } else {
                0
            }
        })
    };
    let shifts = |w: &World| sum(w, |r| if r.household == buyer { r.shifts } else { 0 });
    let can_shorten = a.map.mapped_name().is_none()
        || a.residents
            .iter()
            .any(|r| r.household == buyer && r.walk_ticks > 1);
    if before.bike
        || !after.bike
        || before.cash == after.cash
        || (can_shorten && travel(b) >= travel(a))
        || (!can_shorten && travel(b) != travel(a))
    {
        return Err("Expected a lasting purchase, budget and travel difference.".into());
    }
    println!("choice tick={CHOICE_TICK} buyer={buyer} switched_to={away} bike_price={BIKE_PRICE} travel_ticks={}->{} shifts={}->{} cash={}->{}",
        travel(a),travel(b),shifts(a),shifts(b),before.cash,after.cash);
    Ok(())
}

fn totals(w: &World, label: &str) {
    let home_cash: i64 = w.households.iter().map(|h| h.cash).sum();
    println!("{label} shifts={} denials={} missed={} meals={} travel_ticks={} household_cash={} payroll={} shop={} total={}",
        sum(w,|r|r.shifts),sum(w,|r|r.denials),sum(w,|r|r.missed),sum(w,|r|r.meals),
        sum(w,|r|r.travel_ticks),home_cash,w.external.payroll,w.external.shop,w.total_money());
}

pub fn verify(map: Map, count: usize, days: u32, seed: u64) -> Result<(), String> {
    trial(|| Game::town(map, count, seed), days)
}

pub fn verify_mapped(text: &str) -> Result<(), String> {
    trial(|| Game::mapped(text, SEED), 7)
}

pub fn verify_roads(start: Game) -> Result<(), String> {
    let w = start.world();
    let mut changed = 0;
    let mut longest = 0;
    for (id, r) in w.residents.iter().enumerate() {
        let trip = w.road_trip(id).ok_or("Missing street path.")?;
        let grid = w.households[r.household]
            .home
            .distance_100um(&w.workplaces[r.job]);
        longest = longest.max(trip.distance_100um);
        changed +=
            usize::from(grid.div_ceil(500 * PER_METRE as u64).max(1) != u64::from(r.walk_ticks));
    }
    println!(
        "road_routes={} changed_walk_times={changed} longest_m={:.2}",
        w.residents.len(),
        longest as f64 / f64::from(PER_METRE)
    );
    // The immutable routes are shared by all branches. Snapshot recovery
    // independently reconstructs them from the saved graph.
    trial(|| Ok(start.clone()), 7)
}

fn trial(start: impl Fn() -> Result<Game, String>, days: u32) -> Result<(), String> {
    let mut baseline = start()?;
    let map = baseline.world().map;
    let seed = baseline.world().seed;
    let count = baseline.world().households.len();
    let buyer = if map.mapped_name().is_some() {
        baseline
            .world()
            .residents
            .iter()
            .filter(|r| r.walk_ticks > 1)
            // Prefer the original switch back to 0, but exercise a saving even if only 0 can.
            .min_by_key(|r| r.household == 0)
            .map_or(1, |r| r.household)
    } else {
        1
    };
    let mut trace = None;
    let mut passive = start()?;
    let mut replay = start()?;
    let mut player = start()?;
    let mut played_again = start()?;
    let mut travel: Option<Game> = None;
    let mut shift: Option<Game> = None;
    let mut visited = vec![false; count];
    let mut peak = 0;
    let total = baseline.world().total_money();
    let slots: usize = baseline.world().workplaces.iter().map(|p| p.capacity).sum();
    let mut demand = vec![0; baseline.world().workplaces.len()];
    for resident in &baseline.world().residents {
        demand[resident.job] += 1;
    }
    let available: usize = baseline
        .world()
        .workplaces
        .iter()
        .zip(demand)
        .map(|(w, d)| w.capacity.min(d))
        .sum();
    // Imported overlays can deliberately offer more jobs than there are people.
    // The original synthetic experiments always require the full site capacities.
    let expected = if map.mapped_name().is_some() {
        available
    } else {
        slots
    };
    println!("{map:?} seed={seed} residents={} households={count} days={days} slots={slots} initial_money={total}",count*2);
    for tick in 0..days * TICKS_PER_DAY {
        passive.select(tick as usize % count)?;
        visited[passive.active()] = true;
        same(baseline.world(), passive.world(), "immediate selection")?;
        if tick == CHOICE_TICK {
            choice(&mut player, buyer)?;
            choice(&mut played_again, buyer)?;
        }
        for game in [
            &mut baseline,
            &mut passive,
            &mut replay,
            &mut player,
            &mut played_again,
        ] {
            game.tick()?;
        }
        let w = baseline.world();
        if let Some(world_name) = map.mapped_name() {
            if w.tick <= TICKS_PER_DAY {
                trace_day(w, world_name, &mut trace);
            }
        }
        same(w, passive.world(), "passive switching")?;
        match_game(&baseline, &replay, "same-seed replay")?;
        match_game(&player, &played_again, "choice replay")?;
        let occupied = w
            .residents
            .iter()
            .filter(|r| matches!(r.phase, Phase::Working(_)))
            .count();
        peak = peak.max(occupied);
        for restored in [&mut travel, &mut shift].into_iter().flatten() {
            restored.tick()?;
            match_game(&player, restored, "resume")?;
        }
        if travel.is_none()
            && player.world().residents.iter().any(|r| {
                matches!(r.phase, Phase::Outbound(2..))
                    || (map.mapped_name().is_some() && r.phase == Phase::Outbound(1))
            })
        {
            travel = Some(snapshot(&player, "outbound")?);
        }
        if shift.is_none()
            && player
                .world()
                .residents
                .iter()
                .any(|r| r.phase == Phase::Working(SHIFT_TICKS / 2))
        {
            shift = Some(snapshot(&player, "mid_shift")?);
        }
    }
    let w = baseline.world();
    let choice_world = player.world();
    let travel = travel.ok_or("No travel checkpoint.")?;
    let shift = shift.ok_or("No shift checkpoint.")?;
    let all = visited.iter().filter(|&&v| v).count();
    if all != count
        || w.total_money() != total
        || choice_world.total_money() != total
        || peak != expected
        || sum(w, |r| r.shifts) != expected as u32 * days
        || sum(choice_world, |r| r.shifts) != expected as u32 * days
        || (sum(w, |r| r.denials) == 0 && (map.mapped_name().is_none() || expected < 2 * count))
        || (map.mapped_name().is_some() && trace.is_none())
        || sum(w, |r| r.shifts) == 0
        || sum(w, |r| r.meals) == 0
        || w.residents
            .iter()
            .any(|r| r.phase != Phase::Home || r.shifts + r.denials + r.missed != days)
        || player.active() == buyer
        || player.save() != travel.save()
        || player.save() != shift.save()
    {
        return Err("Missing coverage or end-state mismatch.".into());
    }
    totals(w, "baseline");
    totals(choice_world, "played");
    compare_buyer(w, &player, buyer)?;
    let mut damaged = w.clone();
    damaged.external.shop += 1;
    if damaged.audit().is_ok() {
        return Err("Unbalanced transfer escaped the audit.".into());
    }
    let mut altered = w.clone();
    altered.residents.last_mut().unwrap().hunger ^= 1;
    if same(w, &altered, "injected drift").is_ok() {
        return Err("Off-screen drift escaped comparison.".into());
    }
    println!("PASS ticks={} households_visited={all} peak_workers={peak} passive=replay=resume=equal money_drift=0 caught=shop+1,hidden_hunger",w.tick);
    Ok(())
}

/// Intentionally mint one cent in an off-screen household. The actual audit must exit nonzero.
pub fn broken() -> Result<(), String> {
    let mut game = Game::town(Map::Fixture, 2, SEED)?;
    for _ in 0..40 {
        game.tick()?;
    }
    let mut damaged = game.world().clone();
    damaged.households[1].cash += 1;
    damaged.audit()
}

// First admission with a multi-tick walk, then all subsequent state changes for this person.
fn trace_day(w: &World, name: &str, tracked: &mut Option<(usize, Phase)>) {
    if tracked.is_none() {
        let Some((i, r)) = w.residents.iter().enumerate().find(|(_, r)| {
            (r.walk_ticks > 1 && r.phase == Phase::Working(SHIFT_TICKS))
                || (w.tick == TICKS_PER_DAY / 2 && matches!(r.phase, Phase::Working(_)))
        }) else {
            return;
        };
        let home = &w.households[r.household].home;
        let job = &w.workplaces[r.job];
        let (metric, distance) = match w.road_trip(i) {
            Some(trip) => ("road", trip.distance_100um),
            None => ("grid", home.distance_100um(job)),
        };
        let admitted = w.departure(i) + u32::from(r.walk_ticks);
        println!("trace world={name} fictional_household={} person={i} home={} work={} {metric}_m={}.{:04} departure={} admitted={} walk_steps={}",
            r.household, home.id,job.id, distance/10_000,distance%10_000,w.departure(i),admitted,r.walk_ticks);
        *tracked = Some((i, r.phase));
        return;
    }
    if let Some((id, prior)) = tracked {
        let r = &w.residents[*id];
        if matches!(
            (*prior, r.phase),
            (Phase::Working(1), Phase::Inbound(_)) | (Phase::Inbound(1), Phase::Home)
        ) {
            println!(
                "trace world={name} person={id} tick={} phase={:?} paid_shifts={}",
                w.tick, r.phase, r.shifts
            );
        }
        *prior = r.phase;
    }
}

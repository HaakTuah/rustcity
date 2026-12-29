//! Read the actual order on the receipt. Never run an admission rule in the UI.
use super::{Day, clock, person};
use rustcity::World;

/// A decision at the door, independent of any comparison. Show the people
/// either side of a cutoff only when one belongs to this household.
pub(in crate::hud) fn at_work(world: &World, day: &Day, selected: usize) -> Option<String> {
    headline(world, day, selected).map(|(_, text)| text)
}

pub(super) fn headline(world: &World, day: &Day, selected: usize) -> Option<(usize, String)> {
    let family = [selected, selected ^ 1];
    for id in family {
        if let Some((won, lost)) = tied_at_cutoff(world, day, id)
            && (id == won || id == lost)
        {
            let other = if id == won { lost } else { won };
            return Some((
                other,
                format!(
                    "Job {}, {} tie · {} in, {} out",
                    world.residents[id].job,
                    clock(day.trips[id].arrived?),
                    person(won),
                    person(lost)
                ),
            ));
        }
    }
    for id in family {
        if day.trips[id].places == 0
            && let Some((_, who)) = earlier(world, day, id)
        {
            return Some((
                who,
                format!(
                    "Job {} full · {} in before {}",
                    world.residents[id].job,
                    person(who),
                    person(id)
                ),
            ));
        }
    }
    None
}

pub(super) fn earlier(world: &World, day: &Day, id: usize) -> Option<(u16, usize)> {
    let job = world.residents[id].job;
    let at = day.trips[id].arrived?;
    day.trips
        .iter()
        .enumerate()
        .filter_map(|(who, t)| {
            let start = t.arrived?;
            (world.residents[who].job == job
                && t.won()
                && start < at
                && t.paid.is_none_or(|end| end > at))
            .then_some((start, t.rank, who))
        })
        .max()
        .map(|(time, _, who)| (time, who))
}

pub(super) fn cutoff(world: &World, day: &Day, id: usize) -> Option<String> {
    let t = day.trips[id];
    let arrival = t.arrived?;
    if t.places == 0 {
        let (time, who) = earlier(world, day, id)?;
        return Some(format!(
            "{} took the last place at {}. {} arrived at {} to a full shift.",
            person(who),
            clock(time),
            person(id),
            clock(arrival)
        ));
    }
    let (winner, refused) = tied_at_cutoff(world, day, id)?;
    Some(format!(
        "{} tie · {} took the last place ahead of {}. Rotation started at ID {}.",
        clock(arrival),
        person(winner),
        person(refused),
        t.start
    ))
}

fn tied_at_cutoff(world: &World, day: &Day, id: usize) -> Option<(usize, usize)> {
    let t = day.trips[id];
    let arrival = t.arrived?;
    if t.places == 0 {
        return None;
    }
    let job = world.residents[id].job;
    let group = |rank| {
        day.trips.iter().enumerate().position(|(who, p)| {
            world.residents[who].job == job && p.arrived == Some(arrival) && p.rank == rank
        })
    };
    let winner = group(t.places)?;
    let refused = group(t.places + 1)?;
    if !day.trips[winner].won() || day.trips[refused].won() {
        return None;
    }
    Some((winner, refused))
}

pub(super) fn changed(world: &World, day: &Day, base: &Day, id: usize) -> Option<String> {
    let (t, b) = (day.trips[id], base.trips[id]);
    if t.won() == b.won() || t.arrived.is_none() || b.arrived.is_none() {
        return None;
    }
    let job = world.residents[id].job;
    let mut others = day.trips.iter().enumerate().filter_map(|(other, p)| {
        let q = base.trips[other];
        (world.residents[other].job == job
            && p.won() == b.won()
            && q.won() == t.won()
            && p.arrived.is_some()
            && q.arrived.is_some())
        .then_some(other)
    });
    let opposite = others.next()?;
    // A net change is not evidence of a one-to-one swap.
    if others.next().is_some() {
        return None;
    }
    let (hired, lost) = if t.won() {
        (id, opposite)
    } else {
        (opposite, id)
    };
    let a = day.trips[hired].arrived?;
    let z = day.trips[lost].arrived?;
    let rejected = day.trips[lost];
    let why = if rejected.places == 0 {
        let (time, who) = earlier(world, day, lost)?;
        format!("Last in · {} at {}", person(who), clock(time))
    } else if rejected.rank > rejected.places {
        // The new earner may have arrived before this tie. Report the
        // resident who filled the final place in the rejected worker's group.
        let (winner, _) = tied_at_cutoff(world, day, lost)?;
        format!(
            "Last in · {} by tie from ID {}",
            person(winner),
            rejected.start
        )
    } else {
        return None;
    };
    Some(format!(
        "{} hired {}. {} turned away {}. {why}.",
        person(hired),
        clock(a),
        person(lost),
        clock(z)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use rustcity::{
        Map,
        play::{Action, Session},
    };

    #[test]
    fn last_place_can_be_a_later_tie_between_two_other_workers() -> Result<(), String> {
        let (plan, streets) = sample::track(Map::MappedRustCity);
        let mut game = Session::new(&plan, &streets, 41)?;
        for order in [Action::Select(5), Action::Bike] {
            game.order(game.request(order))?;
        }
        for _ in 0..53 {
            game.tick()?;
        }
        let w = game.world();
        let day = game.day(0).unwrap();
        let base = game.comparison(0)?;
        assert!(!base.trips[10].won() && day.trips[10].won());
        assert!(base.trips[277].won() && !day.trips[277].won());
        assert!(base.trips[210].won() && day.trips[210].won());
        assert_eq!(tied_at_cutoff(w, day, 277), Some((210, 277)));
        let at_door = at_work(w, day, 277).unwrap();
        assert!(at_door.contains("08:30 tie"));
        assert!(at_door.contains("210 in"));
        assert!(at_door.contains("277 out"));
        assert_eq!(at_work(w, day, 276), Some(at_door));
        let receipt = changed(w, day, &base, 277).unwrap();
        assert!(receipt.contains("10 hired 08:15"));
        assert!(receipt.contains("277 turned away 08:30"));
        assert!(receipt.contains("210 by tie from ID 150"));
        assert_eq!(changed(w, day, &base, 10), Some(receipt));
        Ok(())
    }

    #[test]
    fn earlier_hire_and_new_earner_can_be_different_people() -> Result<(), String> {
        let (plan, streets) = sample::track(Map::MappedRustCity);
        let mut game = Session::new(&plan, &streets, sample::SEED)?;
        for order in [Action::Select(sample::BUYER), Action::Bike] {
            game.order(game.request(order))?;
        }
        for _ in 0..34 {
            game.tick()?;
        }
        let now = game.day(0).unwrap();
        assert_eq!(changed(game.world(), now, &game.comparison(0)?, 32), None);
        for _ in 34..90 {
            game.tick()?;
        }
        let w = game.world();
        let now = game.day(0).unwrap();
        let reference = game.comparison(0)?;
        let after = changed(w, now, &reference, 32).unwrap();
        assert!(after.contains("199 hired 08:15"));
        assert!(after.contains("32 turned away 08:45"));
        assert!(after.contains("332 at 08:30"));
        assert_eq!(changed(w, now, &reference, 199), Some(after));
        let before = cutoff(w, &reference, 32).unwrap();
        assert!(before.contains("32 took the last place ahead of"));
        assert!(before.contains("199."));
        assert!(before.contains("ID 314."));
        assert!(cutoff(w, now, 32).unwrap().contains("full shift"));
        Ok(())
    }
}

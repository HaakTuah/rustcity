//! Read the actual order on the receipt. Never run an admission rule in the UI.
use super::{Day, clock, person};
use rustcity::World;

/// The first group that used the last opening yesterday. Read a past
/// admission only. A later departure can free a place again.
pub(in crate::hud) fn yesterday_full(s: &rustcity::play::Session, job: usize) -> Option<u16> {
    let day = s.day(s.today().checked_sub(1)?)?;
    s.world()
        .residents
        .iter()
        .zip(&day.trips)
        .filter(|(p, t)| p.job == job && t.won() && t.rank == t.places)
        .filter_map(|(_, t)| t.arrived)
        .min()
}

/// The line under the selected worker's result explains their own arrival.
/// Their partner can reach a different job at exactly the same minute.
pub(in crate::hud) fn at_work(world: &World, day: &Day, selected: usize) -> Option<String> {
    headline(world, day, selected).map(|(_, text)| text)
}

/// Two views of the actual last opening. Never suggest that removing an
/// order would change the result without a separate replay.
pub(in crate::hud) fn counterpart(world: &World, day: &Day, id: usize) -> Option<usize> {
    if let Some((other, _)) = headline(world, day, id) {
        return Some(other);
    }
    let t = day.trips[id];
    if !t.won() || t.rank != t.places {
        return None;
    }
    // When a later arrival found this group still working, the last
    // admitted resident can also visit the person who missed the opening.
    day.trips
        .iter()
        .enumerate()
        .filter(|(who, p)| {
            world.residents[*who].job == world.residents[id].job
                && p.places == 0
                && p.arrived.is_some()
                && earlier(world, day, *who).is_some_and(|(_, last)| last == id)
        })
        .min_by_key(|(_, p)| (p.arrived, p.rank))
        .map(|(who, _)| who)
}

pub(super) fn headline(world: &World, day: &Day, id: usize) -> Option<(usize, String)> {
    let job = world.residents[id].job;
    let t = day.trips[id];
    let arrival = clock(t.arrived?);
    if t.places == 0 {
        let (time, who) = earlier(world, day, id)?;
        return Some((
            who,
            format!(
                "Job {job} full · {} last in at {}",
                person(who),
                clock(time)
            ),
        ));
    }
    let (won, lost) = tied_at_cutoff(world, day, id)?;
    if id == won || id == lost {
        return Some((
            if id == won { lost } else { won },
            format!(
                "Job {job}, {arrival} tie · {} in, {} out",
                person(won),
                person(lost)
            ),
        ));
    }
    (!t.won()).then(|| {
        (
            won,
            format!("Job {job} tie · rank {} · {} last in", t.rank, person(won)),
        )
    })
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
            "Ties count up from ID {} and wrap to 0. {} took the last place",
            rejected.start,
            person(winner)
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
    fn every_refusal_names_the_last_hire_at_that_job() -> Result<(), String> {
        let (plan, streets) = sample::track(Map::MappedRustCity);
        let mut game = Session::new(&plan, &streets, sample::SEED)?;
        for _ in 0..80 {
            game.tick()?;
        }
        let day = game.day(0).unwrap();
        let w = game.world();
        let mut earlier_full = false;
        let mut first_out = false;
        let mut further_back = false;
        for (id, t) in day.trips.iter().enumerate() {
            if t.arrived.is_none() || t.won() {
                continue;
            }
            let (who, text) = headline(w, day, id).expect("refusal without its last hire");
            assert_eq!(counterpart(w, day, id), Some(who));
            let missed = counterpart(w, day, who).expect("last hire can find a refused worker");
            assert_eq!(w.residents[missed].job, w.residents[id].job);
            assert!(!day.trips[missed].won());
            assert_eq!(counterpart(w, day, missed), Some(who));
            let last = day.trips[who];
            assert_eq!(w.residents[id].job, w.residents[who].job);
            assert!(text.contains(&person(who)));
            assert!(last.won() && last.arrived <= t.arrived);
            assert_eq!(last.rank, last.places);
            if t.places == 0 {
                assert!(last.arrived < t.arrived);
                assert!(text.contains(&clock(last.arrived.unwrap())));
                earlier_full = true;
            } else if t.rank == t.places + 1 {
                assert!(text.contains(&format!("{} out", person(id))));
                first_out = true;
            } else {
                assert!(text.contains(&format!("rank {} ", t.rank)));
                further_back = true;
            }
        }
        assert!(earlier_full && first_out && further_back);
        Ok(())
    }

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
        assert!(day.trips[276].won());
        assert_eq!(at_work(w, day, 276), None);
        let receipt = changed(w, day, &base, 277).unwrap();
        assert!(receipt.contains("10 hired 08:15"));
        assert!(receipt.contains("277 turned away 08:30"));
        assert!(receipt.contains("count up from ID 150 and wrap to 0"));
        assert!(receipt.contains("210 took the last place"));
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

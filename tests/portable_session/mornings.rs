//! Exercise the same cases on the small, invented road network.
use super::*;
use rustcity::{
    play::{Absence, Event, Moment},
    Priority::{Breakfast, Personal, Together},
};

#[test]
fn a_visit_does_not_cause_a_conversation_or_erase_a_refusal() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    advance(&mut s, 42)?;
    let baseline = s.day(0).unwrap();
    let h = (0..250)
        .find(|&h| {
            let mut declined = false;
            baseline.morning(h).iter().any(|m| match m.event {
                Event::Declined(_) => {
                    declined = true;
                    false
                }
                Event::Talked { .. } => declined,
                _ => false,
            })
        })
        .expect("a pair who reconsider after an initial refusal");
    let mut visited = Session::new(&plan, &streets, SEED)?;
    visited.order(visited.request(Select(h)))?;
    visited.order(visited.request(Select((h + 1) % 250)))?;
    advance(&mut visited, 42)?;
    visited.order(visited.request(Select(h)))?;
    let gap = visited.last_absence(h).unwrap();
    assert_eq!(
        gap,
        Absence {
            left: 0,
            returned: 42
        }
    );
    assert!(visited.last_decision(0).is_none());
    let day = visited.day(0).unwrap();
    assert_eq!(baseline, day);
    assert!(day.morning(h).iter().all(|m| m.during(gap)));
    assert!(day
        .morning(h)
        .windows(2)
        .all(|w| w[0].minute <= w[1].minute));
    assert!(day.morning(h).iter().any(|m| matches!(
        m.event,
        Event::Started {
            task: Activity::Talk,
            requested: false,
            ..
        }
    )));
    for m in day.morning(h) {
        if let Event::Talked { warmth, trust } = m.event {
            assert_eq!(day.homes[h].talked, Some(m.minute));
            for k in 0..2 {
                let bond = day.trips[h * 2 + k].mind.bond;
                assert_eq!((bond.warmth, bond.trust), (warmth[k], trust[k]));
            }
        }
    }
    Ok(())
}

#[test]
fn standing_goals_tilt_real_proposals_and_leave_both_people_free_to_disagree() -> Check {
    let (plan, streets) = track(Map::MappedLongyearCity);
    for (aim, favoured) in [(Together, Activity::Talk), (Breakfast, Activity::Breakfast)] {
        let mut s = Session::new(&plan, &streets, SEED)?;
        let mut g = Game::routed(&plan, &streets, SEED)?;
        g.enable_routines(Stage::Context)?;
        let mut c = IndoorCache::default();
        for h in 0..250 {
            s.order(s.request(Select(h)))?;
            s.order(s.request(Priority(aim)))?;
            g.select(h)?;
            g.set_priority(aim)?;
        }
        for tick in 1..=TICKS_PER_DAY + 40 {
            s.tick()?;
            g.tick_with_paths(&mut c)?;
            assert!(s.world() == g.world(), "tick {tick}");
            if [26, 28, 29, 31, 40, TICKS_PER_DAY].contains(&tick) {
                let saved = s.save();
                assert_eq!(s.game_bytes(), g.save());
                let loaded = Session::load(&plan, &streets, &saved)?;
                assert_eq!(s.day(0), loaded.day(0));
                assert_eq!(s.day(s.today()), loaded.day(loaded.today()));
                g = Game::load(&g.save())?;
                s = loaded;
            }
        }
        let day = s.day(0).unwrap();
        let baseline = s.comparison(0)?;
        let events = || (0..250).flat_map(|h| day.morning(h));
        assert!(events().all(|m| m.priority == aim));
        assert!(events().any(
            |m| matches!(m.event,Event::Preferred{task,over} if task==favoured && over!=task)
        ));
        assert!(events().any(|m| matches!(m.event, Event::Declined(_))));
        assert!(events().any(|m| matches!(m.event, Event::Talked { .. })));
        assert!((0..250).any(|h| day.homes[h].talked != baseline.homes[h].talked));
        for h in 0..250 {
            assert_eq!(s.day(1).unwrap().homes[h].priority, aim);
            let mut breakfasts = 0;
            let mut cost = 0;
            let mut earnings = 0;
            for k in 0..2 {
                let id = 2 * h + k;
                let t = day.trips[id];
                earnings += t.wage;
                breakfasts += i64::from(t.mind.breakfasts) * MEAL_PRICE;
                cost += i64::from(t.meals) * MEAL_PRICE;
                let delays = day
                    .morning(h)
                    .iter()
                    .filter(|m| m.resident == id && matches!(m.event, Event::Delayed(_)))
                    .count();
                assert_eq!(delays, usize::from(t.mind.delay));
                if delays > 0 {
                    assert!(t.departed == Some(t.due + 15) || t.missed.is_some());
                }
            }
            assert_eq!(day.breakfast_cost(h), breakfasts);
            assert_eq!(day.homes[h].meal_cost, cost);
            assert!(cost >= breakfasts);
            assert_eq!(day.homes[h].cash, day.homes[h].opening + earnings - cost);
        }
    }
    Ok(())
}

#[test]
fn changing_a_goal_never_cancels_a_promise_or_rewrites_the_morning() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    s.order(s.request(Select(15)))?;
    s.order(s.request(OnTime(0)))?;
    s.order(s.request(Plan(1, Activity::Shower)))?;
    let pending = s.pending(15).cloned();
    let before = s.game_bytes();
    assert_eq!(before[4], 4);
    let stale = s.request(Priority(Breakfast));
    s.order(s.request(Priority(Together)))?;
    let bytes = s.game_bytes();
    assert_eq!(bytes[4], 5);
    assert_eq!(bytes.len(), before.len() + 250);
    assert!(s.order(stale).is_err());
    assert!(s.order(s.request(Priority(Together))).is_err());
    assert_eq!(s.pending(15), pending.as_ref());
    assert_eq!(s.game_bytes(), bytes);
    s.order(s.request(Priority(Personal)))?;
    assert_eq!(before, s.game_bytes());
    s.order(s.request(Priority(Together)))?;
    s.order(s.request(Select(1)))?;
    advance(&mut s, 42)?;
    let past = s.day(0).unwrap().morning(15).to_owned();
    assert!(past
        .iter()
        .all(|m| m.priority == Together && !matches!(m.event, Event::Talked { .. })));
    assert!(past.iter().any(|m| matches!(
        m.event,
        Event::Started {
            task: Activity::Shower,
            requested: true,
            ..
        }
    )));
    let only = s.day(0).unwrap().clone();
    s.order(s.request(Select(15)))?;
    s.order(s.request(Priority(Breakfast)))?;
    assert_eq!(s.day(0).unwrap().morning(15), past);
    assert_eq!(s.without_last_decision(0)?, only);
    advance(&mut s, TICKS_PER_DAY)?;
    let loaded = Session::load(&plan, &streets, &s.save())?;
    assert_eq!(loaded.day(1).unwrap().homes[15].priority, Breakfast);
    assert_eq!(loaded.day(0).unwrap().morning(15), past);
    assert_eq!(loaded.last_absence(15), s.last_absence(15));
    Ok(())
}

#[test]
fn a_start_and_a_completion_on_the_same_boundary_belong_to_different_visits() {
    let gap = Absence {
        left: 27,
        returned: 28,
    };
    let start = Moment {
        resident: 1,
        minute: 405,
        priority: Personal,
        event: Event::Declined(Activity::Pack),
    };
    let end = Moment {
        event: Event::Finished(Activity::Pack),
        ..start
    };
    assert!(start.during(gap));
    assert!(!end.during(gap));
    assert!(!Moment {
        minute: 420,
        ..start
    }
    .during(gap));
    assert!(Moment { minute: 420, ..end }.during(gap));
}

#[test]
fn past_days_keep_their_own_away_marks_after_later_visits_and_a_reload() -> Check {
    let (plan, streets) = track(Map::MappedLongyearCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let day = TICKS_PER_DAY;
    for (tick, home) in [
        (23, 1),
        (24, 2),
        (26, 1),
        (27, 2),
        (28, 2),
        (33, 1),
        (42, 2),
        (day, 1),
        (day + 30, 2),
        (2 * day + 27, 1),
        (3 * day + 27, 2),
        (3 * day + 80, 1),
    ] {
        advance(&mut s, tick)?;
        s.order(s.request(Select(home)))?;
    }
    for s in [&s, &Session::load(&plan, &streets, &s.save())?] {
        let visits = |d| {
            s.absences_on(1, d)
                .into_iter()
                .map(|a| (a.left, a.returned))
                .collect::<Vec<_>>()
        };
        assert_eq!(visits(0), [(24, 26), (27, 33), (42, day)]);
        assert_eq!(visits(1), [(day + 30, 2 * day + 27)]);
        assert_eq!(visits(2), visits(1));
        assert_eq!(visits(3), [(3 * day + 27, 3 * day + 80)]);
        assert!(visits(usize::MAX).is_empty());
        assert!(s.absences(0).next().is_none());
        assert_eq!(s.absences(1).count(), 5);
        assert!(s
            .day(0)
            .unwrap()
            .morning(1)
            .iter()
            .any(|m| s.absences_on(1, 0).iter().any(|&a| m.during(a))));
    }
    Ok(())
}

#[test]
fn priorities_require_full_routines_and_a_valid_canonical_snapshot() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut g = Game::routed(&plan, &streets, SEED)?;
    assert!(g.set_priority(Together).is_err());
    g.enable_routines(Stage::Context)?;
    g.set_priority(Together)?;
    let bytes = g.save();
    let index = bytes.len() - 8 - 250;
    assert_eq!(bytes[index], Together as u8);
    for value in [Personal as u8, 3, 255] {
        let mut corrupt = bytes[..bytes.len() - 8].to_vec();
        corrupt[index] = value;
        let seal = corrupt.iter().fold(14695981039346656037u64, |n, &b| {
            (n ^ u64::from(b)).wrapping_mul(1099511628211)
        });
        corrupt.extend(seal.to_le_bytes());
        assert!(Game::load(&corrupt).is_err());
    }
    let mut grid = Game::new(2, SEED)?;
    grid.enable_routines(Stage::Context)?;
    assert!(grid.set_priority(Breakfast).is_err());
    Ok(())
}

use rustcity::{Activity, Game, IndoorCache, Map, Stage, BIKE_PRICE, MEAL_PRICE, WAGE};
use rustcity_live::{Week, DEFAULT_SEED, HOMES, WEEK};

type Check = Result<(), String>;
fn island() -> Result<Week, String> {
    Week::new(Map::RustCity, DEFAULT_SEED, 130)
}
fn evening(w: &mut Week) -> Check {
    w.apply(1, 84)?;
    assert!(w.at_night());
    w.apply(2, 0)
}

#[test]
fn one_minute_can_cost_a_quarter_and_a_wage() -> Check {
    let mut w = island()?;
    let mut m = w.game.world().routines().unwrap().people[260];
    assert_eq!((w.now(), m.activity, m.remaining), (27, Activity::Talk, 6));
    w.advance(1)?;
    assert_eq!(w.days[0].talked[130], 411);
    assert_eq!(w.frames.len(), 15);
    w.advance(1)?;
    m = w.game.world().routines().unwrap().people[260];
    assert_eq!(
        (m.activity, m.since, m.remaining, m.delay),
        (Activity::Breakfast, 424, 1, 1)
    );
    let breakfast = w.days[0].minutes.iter().find(|x| x[0] == 425).unwrap();
    assert_eq!(&breakfast[1..3], &[3, 11]);
    w.advance(1)?;
    let end = w.days[0].minutes.iter().find(|x| x[0] == 436).unwrap();
    assert_eq!(end[8], 1);
    w.advance(5)?;
    let d = &w.days[0];
    assert_eq!(d.trips[260].row(), [435, 450, 525, 3, 0, 274, 2, 75]);
    assert!(d.trips[310].won() && d.trips[160].won());
    assert_eq!(d.trips, d.base);
    let mut order = [160, 260, 310];
    order.sort_by_key(|&id| (id + 500 - d.trips[id].start) % 500);
    assert_eq!(order, [310, 160, 260]);
    assert_eq!(w.game.save(), w.control.save());
    Ok(())
}
#[test]
fn earlier_is_not_the_same_as_winning_the_tie() -> Check {
    for (bike, priority, arrival, amount) in [
        (false, true, 510, 27643),
        (true, false, 495, 23143),
        (true, true, 480, 23143),
    ] {
        let mut w = island()?;
        if bike {
            w.apply(3, 0)?;
        }
        if priority {
            w.apply(4, 0)?;
        }
        w.advance(8)?;
        let d = &w.days[0];
        assert_eq!(d.trips[260].arrived, arrival);
        assert_eq!(d.trips[160].arrived, 525);
        assert_eq!((d.trips[160].places, d.trips[160].start), (1, 274));
        assert!(d.trips[310].won() && d.base[310].won());
        let delta: Vec<_> = (0..500)
            .filter(|&i| d.trips[i].won() != d.base[i].won())
            .collect();
        assert_eq!(delta, vec![160, 260]);
        assert_eq!(w.game.world().residents[260].shifts, 0);
        assert!(w.snapshot().contains(r#""changes":[[0, 10, 160, 260]]"#));
        w.advance(84)?;
        assert_eq!(w.progress().0, amount);
        assert_eq!(w.days[0].closing[80], 11401);
        assert_eq!(w.days[0].base_cash[80] - w.days[0].closing[80], WAGE);
        assert!(w.days[0].trips[260].paid > 0);
    }
    Ok(())
}
#[test]
fn visiting_freezes_the_clock_and_preserves_a_pending_request() -> Check {
    let mut w = island()?;
    w.apply(7, 0)?;
    let save = w.game.save();
    let state = w.snapshot();
    for h in [0, 80, 155, 249] {
        w.apply(9, h)?;
        assert_eq!(w.view, h as usize);
        assert_eq!(w.game.active(), 130);
        for (op, n) in [(1, 1), (3, 0), (4, 1), (5, 0), (7, 1), (8, 0)] {
            assert!(w.apply(op, n).is_err(), "visiting allowed {op}");
        }
        assert_eq!(w.game.save(), save);
    }
    w.apply(9, 130)?;
    assert_eq!(w.snapshot(), state);
    w.advance(1)?;
    assert_eq!(w.notices.last(), Some(&[0, 405, 5, 0, 1]));
    Ok(())
}
#[test]
fn rejected_orders_leave_the_week_unchanged() -> Check {
    let mut w = island()?;
    w.apply(4, 0)?;
    for (op, arg) in [
        (0, 0),
        (1, 0),
        (1, 85),
        (2, 0),
        (3, 1),
        (4, 0),
        (4, 2),
        (5, 0),
        (6, 0),
        (7, 0),
        (8, 0),
        (9, 250),
        (10, 1),
    ] {
        let before = w.snapshot();
        assert!(
            w.apply(op, arg).is_err(),
            "unexpectedly accepted {op} {arg}"
        );
        assert_eq!(w.snapshot(), before);
    }
    assert!(Week::new(Map::Fixture, 0, 0).is_err());
    assert!(Week::new(Map::RustCity, 0, 250).is_err());
    assert!(w.jobs(0, 250).is_err());
    assert!(w.jobs(1, 20).is_err());
    Ok(())
}
#[test]
fn buying_during_a_walk_keeps_that_leg() -> Check {
    let mut w = island()?;
    w.advance(3)?;
    let cash = w.progress().0;
    w.apply(3, 0)?;
    assert_eq!(w.progress().0, cash - BIKE_PRICE);
    assert!(w.apply(3, 0).is_err());
    w.advance(5)?;
    assert_eq!(w.days[0].trips[260].arrived, 525);
    assert_eq!(w.days[0].trips[260].duration, 75);
    assert_eq!(w.days[0].trips[260].phase, 3);
    w.game.world().audit()?;
    Ok(())
}
#[test]
fn actual_rank_and_pay_match_every_individual() -> Check {
    for map in [Map::RustCity, Map::LongyearCity] {
        for (seed, home) in [(DEFAULT_SEED, 130), (0, 80), (u32::MAX, 249)] {
            let mut w = Week::new(map, seed, home)?;
            w.apply(3, 0)?;
            let total = w.game.world().total_money();
            for d in 0..7 {
                if w.game.plan(0, Activity::Talk).is_ok() {
                    w.apply(5, 0)?;
                }
                evening(&mut w)?;
                let day = &w.days[d];
                for trips in [&day.trips, &day.base] {
                    for (id, t) in trips.iter().enumerate() {
                        if t.phase == 5 {
                            continue;
                        }
                        let before = trips
                            .iter()
                            .enumerate()
                            .filter(|(i, o)| {
                                i % 50 == id % 50
                                    && o.arrived > 0
                                    && (o.arrived < t.arrived
                                        || (o.arrived == t.arrived
                                            && (i + 500 - t.start) % 500
                                                < (id + 500 - t.start) % 500))
                            })
                            .count();
                        assert_eq!(t.won(), before < 6, "{map:?} {seed} day {d} resident {id}");
                        assert_eq!(t.paid, if t.won() { t.arrived + 480 } else { 0 });
                        assert_eq!(t.arrived, t.departed + t.duration);
                    }
                }
                for h in 0..HOMES {
                    let wages = day.trips[h * 2..=h * 2 + 1]
                        .iter()
                        .filter(|t| t.won())
                        .count() as i64
                        * WAGE;
                    let fees = if d == 0 && home == h { BIKE_PRICE } else { 0 };
                    let food = i64::from(day.meals[h]) * MEAL_PRICE;
                    assert_eq!(day.morning[h] + wages - fees - food, day.closing[h]);
                }
                assert_eq!(w.game.world().total_money(), total);
                assert!(w.game == Game::load(&w.game.save())?);
            }
            assert!(w.done());
            assert_eq!(w.now(), WEEK);
            assert!(!w.at_night());
            assert!(w.apply(1, 1).is_err() && w.apply(3, 0).is_err() && w.apply(2, 0).is_err());
            if home != 130 {
                assert!(w.goal().is_none() && !w.won());
            }
        }
    }
    Ok(())
}
#[test]
fn choices_resolve_in_the_direct_headless_town() -> Check {
    for map in [Map::RustCity, Map::LongyearCity] {
        for (bike, priority, expected) in [
            (false, false, [31793, 63293]),
            (false, true, [38093, 63293]),
            (true, false, [46193, 65093]),
            (true, true, [46193, 65093]),
        ] {
            let mut w = Week::new(map, DEFAULT_SEED, 130)?;
            let mut original = Game::town(map, HOMES, u64::from(DEFAULT_SEED))?;
            original.enable_routines(Stage::Context)?;
            original.select(130)?;
            let mut paths = IndoorCache::default();
            for _ in 0..27 {
                original.tick_with_paths(&mut paths)?;
            }
            if bike {
                original.buy_bike()?;
                w.apply(3, 0)?;
            }
            if priority {
                original.on_time(0)?;
                w.apply(4, 0)?;
            }
            for _ in 0..7 {
                evening(&mut w)?;
            }
            for _ in 27..WEEK {
                original.tick_with_paths(&mut paths)?;
            }
            assert_eq!(
                w.progress().0,
                expected[usize::from(map == Map::LongyearCity)]
            );
            assert_eq!(w.game.save(), original.save());
            assert_eq!(w.days[0].evening[130] - w.days[0].closing[130], 650);
        }
    }
    Ok(())
}
#[test]
fn the_two_island_solutions_and_the_valley_have_different_costs() -> Check {
    for (town, bike, expected, talks) in [
        (Map::RustCity, false, 38093, 2),
        (Map::RustCity, true, 46193, 4),
        (Map::LongyearCity, false, 63293, 4),
    ] {
        let mut w = Week::new(town, DEFAULT_SEED, 130)?;
        if bike {
            w.apply(3, 0)?;
        } else if town == Map::RustCity {
            w.apply(4, 0)?;
        }
        for d in 0..7 {
            if (d == 2 || d == 5 || d == 3 && (bike || town == Map::LongyearCity))
                && w.game.plan(0, Activity::Talk).is_ok()
            {
                w.apply(5, 0)?;
            }
            evening(&mut w)?;
        }
        assert!(w.won());
        assert_eq!(w.progress(), (expected, talks));
    }
    Ok(())
}
#[test]
fn morning_plans_survive_stepping_and_are_cancellable() -> Check {
    let mut a = island()?;
    let mut b = island()?;
    a.apply(6, 0)?;
    a.apply(8, 0)?;
    for _ in 0..2 {
        evening(&mut a)?;
        evening(&mut b)?;
    }
    assert_eq!(a.game.save(), b.game.save());
    a.apply(5, 0)?;
    b.apply(5, 0)?;
    for _ in 0..4 {
        a.advance(1)?;
        a.game.world().audit()?;
    }
    b.advance(4)?;
    assert_eq!(a.game.save(), b.game.save());
    assert_eq!(a.days[2].minutes, b.days[2].minutes);
    assert_eq!(a.days[2].talked[130], 506);
    assert_eq!(a.notices.last(), Some(&[2, 499, 3, 0, 1]));
    Ok(())
}

#[test]
fn purchase_updates_today_and_next_leg_only() -> Check {
    let mut w = island()?;
    let c = w.days[0].closing[130];
    w.apply(3, 0)?;
    assert_eq!(w.days[0].closing[130], c - BIKE_PRICE);
    let mut walking = island()?;
    walking.advance(10)?;
    let before = walking.days[0].closing[130];
    walking.apply(3, 0)?;
    assert_eq!(walking.days[0].closing[130], before - BIKE_PRICE);
    assert!(walking
        .snapshot()
        .contains(r#""travel":75,"cycling":false"#));
    walking.advance(3)?;
    assert!(walking.snapshot().contains(r#""travel":45,"cycling":true"#));
    Ok(())
}
#[test]
fn pending_orders_run_only_in_the_chosen_home_and_day() -> Check {
    let mut game = Game::town(Map::RustCity, HOMES, u64::from(DEFAULT_SEED))?;
    game.enable_routines(Stage::Context)?;
    let mut cache = IndoorCache::default();
    game.select(130)?;
    for _ in 0..27 {
        game.tick_with_paths(&mut cache)?;
    }
    let mut request = game.plan(0, Activity::Shower)?;
    let mut pristine = game.clone();
    pristine.tick_with_paths(&mut cache)?;
    game.select(80)?;
    game.tick_planned(&mut cache, Some(&mut request), None)?;
    let w = game.world();
    assert_eq!(request.started(), Some(405));
    assert_eq!(
        w.routines().unwrap().people[160],
        pristine.world().routines().unwrap().people[160]
    );
    assert_ne!(
        w.routines().unwrap().people[260],
        pristine.world().routines().unwrap().people[260]
    );
    game.world().audit()?;
    Ok(())
}

#[test]
fn return_to_the_same_home_with_a_different_morning() -> Check {
    for hurry in [false, true] {
        let mut w = Week::new(Map::RustCity, 20261227, 189)?;
        assert_eq!(w.now(), 27);
        if hurry {
            w.apply(4, 0)?;
        }
        w.apply(9, 106)?;
        assert_eq!(w.now(), 27);
        w.apply(9, 189)?;
        evening(&mut w)?;
        w.advance(124 - w.now())?;
        let a = w.game.world().routines().unwrap().people[378];
        let b = w.game.world().routines().unwrap().people[379];
        assert_eq!(w.days[0].talked[189], if hurry { 0 } else { 411 });
        assert_eq!(w.days[0].plain_talked[189], 411);
        if hurry {
            assert_eq!(
                (a.activity, b.activity, b.remaining),
                (Activity::Talk, Activity::Talk, 5)
            );
            assert_eq!((a.social_need, b.social_need), (95, 83));
        } else {
            assert_eq!(
                (a.activity, b.activity, b.remaining),
                (Activity::Free, Activity::Breakfast, 10)
            );
            assert_eq!((a.social_need, b.social_need), (36, 36));
        }
        w.advance(2)?;
        assert_eq!(w.days[1].trips[379].departed, if hurry { 0 } else { 450 });
        w.advance(1)?;
        assert_eq!(w.days[1].trips[379].departed, if hurry { 465 } else { 450 });
        w.advance(84)?;
        for id in [378, 379] {
            assert_eq!(w.days[1].trips[id].phase, 4);
            assert_eq!(w.days[1].base[id].phase, 4);
        }
    }
    Ok(())
}
#[test]
fn no_breakfast_order_when_hunger_cannot_reach_twenty() -> Check {
    let w = Week::new(Map::RustCity, DEFAULT_SEED, 21)?;
    let people = &w.game.world().residents;
    let k = if people[42].hunger == 12 { 0 } else { 1 };
    assert!(w.game.plan(k, Activity::Breakfast).is_err());
    Ok(())
}

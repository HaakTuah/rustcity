//! Control switching, all-household routines, road travel and exact replay
//! must work without a graphics client, local data files or a network.
#[path = "portable_session/mornings.rs"]
mod mornings;
#[path = "../examples/replay_session/sample.rs"]
mod sample;
use rustcity::{
    play::{Action::*, PlanOutcome, Session},
    Activity, Game, IndoorCache, Map, Phase, Stage, BIKE_PRICE, MEAL_PRICE, PER_METRE,
    TICKS_PER_DAY, WAGE,
};
use sample::{track, BLOCKS, JOBS, SEED};
type Check = Result<(), String>;

#[test]
fn every_trip_uses_the_track_and_both_access_links() -> Check {
    for map in [Map::MappedRustCity, Map::MappedLongyearCity] {
        let (plan, streets) = track(map);
        let s = Session::new(&plan, &streets, SEED)?;
        let w = s.world();
        assert_eq!(w.map, map);
        assert_eq!(
            (w.households.len(), w.residents.len(), w.workplaces.len()),
            (250, 500, JOBS)
        );
        assert_eq!(w.routines().unwrap().stage, Stage::Context);
        for (id, r) in w.residents.iter().enumerate() {
            let home = &w.households[id / 2].home;
            let job = &w.workplaces[r.job];
            assert_eq!(r.household, id / 2);
            assert_eq!(home, &w.households[r.household ^ 1].home);
            let trip = w.road_trip(id).unwrap();
            let expected = home.east_100um + job.east_100um + 600 * PER_METRE;
            assert_eq!(trip.street_100um, expected as u64);
            assert_eq!(trip.distance_100um, (expected + 24 * PER_METRE) as u64);
            assert_eq!(
                trip.point_at_100um(home.east_100um as u64 + 312 * PER_METRE as u64),
                Some([0, 300 * PER_METRE])
            );
            for (point, distance) in trip.measured_points() {
                assert_eq!(trip.point_at_100um(distance), Some(point));
            }
            assert_eq!(trip.point_at_100um(trip.distance_100um + 1), None);
            assert_eq!(trip.point_at_100um(u64::MAX), None);
        }
    }
    Ok(())
}

fn advance(s: &mut Session, tick: u32) -> Check {
    while s.world().tick < tick {
        s.tick()?;
    }
    Ok(())
}

#[test]
fn last_decision_keeps_same_tick_orders_and_uses_the_receipt_date() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut played = Session::new(&plan, &streets, SEED)?;
    assert!(played.last_decision(0).is_none());
    assert!(played.without_last_decision(0).is_err());
    advance(&mut played, 27)?;
    played.order(played.request(Select(sample::BUYER)))?;
    assert!(played.last_decision(0).is_none());
    played.order(played.request(Bike))?;
    played.order(played.request(Select(16)))?;
    let mut one = Session::load(&plan, &streets, &played.save())?;
    played.order(played.request(Bike))?;
    played.order(played.request(Select(7)))?;
    assert_eq!(played.last_decision(0).unwrap().household(), 16);
    assert_eq!(played.without_last_decision(0)?, *one.day(0).unwrap());
    for s in [&mut played, &mut one] {
        advance(s, TICKS_PER_DAY)?;
    }
    let mut previous = Session::load(&plan, &streets, &played.save())?;
    played.order(played.request(Bike))?;
    for s in [&mut played, &mut one, &mut previous] {
        advance(s, TICKS_PER_DAY + 80)?;
    }
    let new = played.save();
    let restored = Session::load(&plan, &streets, &new)?;
    for s in [&played, &restored] {
        assert_eq!(s.last_decision(1).unwrap().household(), 7);
        assert_eq!(s.without_last_decision(1)?, *previous.day(1).unwrap());
        assert_eq!(s.last_decision(0).unwrap().household(), 16);
        let without = s.without_last_decision(0)?;
        assert_eq!(without, *one.day(0).unwrap());
        assert_ne!(without, s.comparison(0)?);
        assert!(s.without_last_decision(2).is_err());
        assert_eq!(s.save(), new);
    }
    Ok(())
}

#[test]
fn leaving_out_a_cancellation_resumes_the_original_request() -> Check {
    let (plan, streets) = track(Map::MappedLongyearCity);
    let mut played = Session::new(&plan, &streets, SEED)?;
    let (home, member) = (5, 1);
    played.order(played.request(Select(home)))?;
    played.order(played.request(Plan(member, Activity::Shower)))?;
    let mut original = Session::load(&plan, &streets, &played.save())?;
    played.order(played.request(Cancel))?;
    played.order(played.request(Select(home + 1)))?;
    assert!(played.pending(home).is_none());
    assert_eq!(original.pending(home).unwrap().member(), member);
    advance(&mut original, 43)?;
    advance(&mut played, 43)?;
    assert_eq!(played.last_decision(0).unwrap().action(), Cancel);
    assert_eq!(played.without_last_decision(0)?, *original.day(0).unwrap());
    Ok(())
}

#[test]
fn reading_the_time_of_a_save_never_moves_the_clock() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut play = Session::new(&plan, &streets, SEED)?;
    advance(&mut play, 33)?;
    let saved = play.save();
    advance(&mut play, 34)?;
    let before = play.save();
    assert_eq!(play.checkpoint_tick(&saved)?, 33);
    assert_eq!(play.checkpoint(&saved)?, (33, None));
    assert!(play.checkpoint_tick(&saved[..saved.len() - 1]).is_err());
    let (other, graph) = track(Map::MappedLongyearCity);
    assert!(play
        .checkpoint_tick(&Session::new(&other, &graph, SEED)?.save())
        .is_err());
    assert_eq!(play.save(), before);
    for home in [0, 249, 8, 0] {
        play.order(play.request(Select(home)))?;
        assert_eq!(play.checkpoint(&play.save())?, (34, Some(home)));
    }
    Ok(())
}

#[test]
fn no_grid_fallback_and_a_save_is_bound_to_both_exact_inputs() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let (other, other_streets) = track(Map::MappedLongyearCity);
    let broken = streets.replace(&format!("E\t0\t{BLOCKS}\n"), "");
    assert!(Game::mapped(&plan, SEED).is_ok());
    assert!(Session::new(&plan, &broken, SEED).is_err());
    assert!(Session::new(&plan, "", SEED).is_err());
    assert!(Session::new(&plan, &other_streets, SEED).is_err());
    assert!(Session::new(&other, &streets, SEED).is_err());
    let text = Session::new(&plan, &streets, SEED)?.save();
    assert!(Session::load(&other, &other_streets, &text).is_err());
    // Both parsers accept a missing final newline. A replay still requires
    // the same supplied bytes, even if all distances would be unchanged.
    assert!(Session::new(plan.trim_end(), streets.trim_end(), SEED).is_ok());
    assert!(Session::load(plan.trim_end(), &streets, &text).is_err());
    assert!(Session::load(&plan, streets.trim_end(), &text).is_err());
    Ok(())
}

#[test]
fn all_households_retain_their_individual_requests_across_reselection() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let homes = s.world().households.len();
    for h in (0..homes).rev() {
        s.order(s.request(Select(h)))?;
        s.order(s.request(Plan(h % 2, Activity::Shower)))?;
    }
    for h in 0..homes {
        s.order(s.request(Select(h)))?;
        let p = s.pending(h).unwrap();
        assert_eq!(
            (p.household(), p.member(), p.action()),
            (h, h % 2, Activity::Shower)
        );
        assert_eq!(p.opens(), s.world().waking_at(2 * h + h % 2));
    }
    let mut replay = Session::load(&plan, &streets, &s.save())?;
    assert_eq!(s.world().tick, 0);
    let mut observed = vec![None; homes];
    for _ in 0..36 {
        s.tick()?;
        replay.tick()?;
        assert!(s.world() == replay.world());
        for (h, started) in observed.iter_mut().enumerate() {
            assert_eq!(s.pending(h), replay.pending(h));
            assert_eq!(s.minutes(h), replay.minutes(h));
            if let Some(record) = s
                .minutes(h)
                .iter()
                .find(|r| r.minds[h % 2].activity == Activity::Shower)
            {
                started.get_or_insert(record.minute - 1);
            }
        }
    }
    let people = &s.world().routines().unwrap().people;
    let plans = s
        .orders()
        .iter()
        .filter(|r| matches!(r.action(), Plan(..)))
        .collect::<Vec<_>>();
    assert_eq!(plans.len(), homes);
    let mut finished = 0;
    for request in plans {
        let h = request.household();
        assert_eq!(
            request.outcome(),
            Some(PlanOutcome::Started(observed[h].unwrap()))
        );
        finished += people[2 * h + h % 2].showers;
        assert!(s.pending(h).is_none());
    }
    // The request starts the routine. The deadline can still cut it short.
    assert!(finished > 0 && (finished as usize) < homes);
    assert!(s.orders() == replay.orders());
    assert_eq!(s.save(), replay.save());
    Ok(())
}

#[test]
fn a_paused_command_cannot_leak_across_ticks_homes_or_sessions() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let old = s.request(Bike);
    s.tick()?;
    assert!(s.order(old).is_err());
    let old = s.request(Bike);
    s.order(s.request(Select(1)))?;
    s.order(s.request(Select(0)))?;
    let same = Session::load(&plan, &streets, &s.save())?;
    let saved = s.save();
    assert!(s.order(old).is_err());
    assert!(s.order(same.request(Bike)).is_err());
    for invalid in [
        Cancel,
        Select(250),
        Select(usize::MAX),
        OnTime(2),
        Plan(0, Activity::Free),
        Plan(9, Activity::Talk),
    ] {
        assert!(s.order(s.request(invalid)).is_err());
    }
    assert!(s.day(1).is_none() && s.comparison(1).is_err());
    assert_eq!(s.save(), saved);
    let stale = s.request(Bike);
    s.order(s.request(Plan(0, Activity::Breakfast)))?;
    assert!(s.order(stale).is_err());
    s.order(s.request(Plan(0, Activity::Shower)))?;
    assert_eq!(s.orders()[2].outcome(), Some(PlanOutcome::Replaced(15)));
    s.order(s.request(OnTime(1)))?;
    assert_eq!(s.pending(0).unwrap().member(), 0);
    s.order(s.request(Select(1)))?;
    assert!(s.order(s.request(Cancel)).is_err());
    s.order(s.request(Select(0)))?;
    s.order(s.request(Cancel))?;
    assert_eq!(s.orders()[3].outcome(), Some(PlanOutcome::Cancelled(15)));
    s.order(s.request(Bike))?;
    assert!(s.order(s.request(Bike)).is_err());
    assert!(!s.world().households[1].bike);
    assert_eq!(s.world().tick, 1);
    Ok(())
}

#[test]
fn direct_game_and_session_match_for_a_week_even_after_reloads() -> Check {
    let (plan, streets) = track(Map::MappedLongyearCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let mut g = Game::routed(&plan, &streets, SEED)?;
    g.enable_routines(Stage::Context)?;
    let mut cache = IndoorCache::default();
    let mut request = None;
    for tick in 0..7 * TICKS_PER_DAY {
        let h = (tick as usize * 17 + 3) % 250;
        s.order(s.request(Select(h)))?;
        g.select(h)?;
        if tick % TICKS_PER_DAY == 0 {
            s.order(s.request(Plan(1, Activity::Shower)))?;
            request = Some(g.plan(1, Activity::Shower)?);
        }
        if tick == 7 {
            s.order(s.request(Bike))?;
            g.buy_bike()?;
        }
        if tick == 12 {
            s.order(s.request(OnTime(0)))?;
            g.on_time(0)?;
        }
        if [9, 25, 34, 68, 169].contains(&tick) {
            let text = s.save();
            s = Session::load(&plan, &streets, &text)?;
            g = Game::load(&g.save())?;
            assert_eq!(s.save(), text);
        }
        s.tick()?;
        g.tick_planned(&mut cache, request.as_mut(), None)?;
        if request.as_ref().is_some_and(|p| p.expired(tick + 1)) {
            request = None;
        }
        assert_eq!(s.active(), g.active());
        assert!(s.world() == g.world(), "divergence after tick {tick}");
        if (tick + 1) % TICKS_PER_DAY == 0 {
            assert!(s.game_bytes() == g.save());
            s.world().audit()?;
        }
    }
    Ok(())
}

#[test]
fn interruption_changes_both_memories_even_when_the_player_leaves() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    advance(&mut s, 25)?;
    let home = s
        .world()
        .routines()
        .unwrap()
        .people
        .chunks_exact(2)
        .position(|pair| pair[0].activity == Activity::Talk)
        .expect("the fixture needs a conversation in progress");
    s.order(s.request(Select(home)))?;
    let mut cut = Session::load(&plan, &streets, &s.save())?;
    assert_eq!(s.minutes(home), cut.minutes(home));
    assert_eq!(s.minutes(home).len(), 15);
    cut.order(cut.request(OnTime(0)))?;
    cut.order(cut.request(Select(home ^ 1)))?;
    for id in [2 * home, 2 * home + 1] {
        assert_eq!(cut.day(0).unwrap().trips[id].mind.activity, Activity::Free);
    }
    advance(&mut s, TICKS_PER_DAY)?;
    advance(&mut cut, TICKS_PER_DAY)?;
    assert_eq!(s.today(), 1);
    let completed = s.day(0).unwrap();
    assert!(completed == &cut.comparison(0)?);
    assert!(completed.homes[home].talked.is_some());
    assert_eq!(cut.day(0).unwrap().homes[home].talked, None);
    cut.order(cut.request(Select(home)))?;
    let gap = cut.last_absence(home).unwrap();
    let interrupted = cut
        .day(0)
        .unwrap()
        .morning(home)
        .iter()
        .find(|m| {
            matches!(
                m.event,
                rustcity::play::Event::Interrupted {
                    task: Activity::Talk,
                    leaving: true,
                    by_order: true
                }
            )
        })
        .unwrap();
    assert!(!interrupted.during(gap));
    for id in [2 * home, 2 * home + 1] {
        let m = completed.trips[id].mind;
        assert_eq!(m.bond.meetings, 1);
        assert_eq!(m.bond.warmth, 2 + m.sociability / 15);
        assert_eq!(
            m.bond.trust,
            1 + completed.trips[id ^ 1].mind.punctuality / 24
        );
        assert_eq!(s.day(1).unwrap().trips[id].mind.bond, m.bond);
        assert_eq!(cut.day(1).unwrap().trips[id].mind.bond.meetings, 0);
    }
    Ok(())
}

#[test]
fn an_outbound_purchase_only_shortens_the_return() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let h = sample::BUYER;
    let id = 2 * h;
    s.order(s.request(Select(h)))?;
    advance(&mut s, 32)?;
    let before = s.world().road_position_100um(id);
    assert_eq!(s.world().residents[id].phase, Phase::Outbound(2));
    s.order(s.request(Bike))?;
    assert_eq!(s.day(0).unwrap().trips[id].cycling(), Some(false));
    assert_eq!(s.day(0).unwrap().trips[id].elapsed(), Some(30));
    s.order(s.request(Select(h ^ 1)))?;
    let mut replay = Session::load(&plan, &streets, &s.save())?;
    assert_eq!(replay.world().road_position_100um(id), before);
    for tick in 33..=68 {
        s.tick()?;
        replay.tick()?;
        assert!(s.world() == replay.world());
        assert!(s.day(0) == replay.day(0));
        let t = s.day(0).unwrap().trips[id];
        let w = s.world();
        assert_eq!(
            w.road_position_100um(id),
            w.road_trip(id)
                .unwrap()
                .point_at_100um(w.road_offset_100um(id).unwrap())
        );
        if tick == 34 {
            assert!(t.won());
            assert_eq!((t.paid, t.wage), (None, 0));
        }
        if tick == 67 {
            assert_eq!(
                (t.duration, t.return_duration, t.elapsed()),
                (60, 30, Some(15))
            );
            assert_eq!(t.cycling(), Some(true));
            replay = Session::load(&plan, &streets, &s.save())?;
        }
    }
    assert_eq!(s.day(0).unwrap().trips[id].returned, Some(68 * 15));
    assert_eq!(s.save(), replay.save());
    Ok(())
}

#[test]
fn competing_arrivals_and_accounts_are_explained_by_individual_receipts() -> Check {
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    let buyer = sample::BUYER;
    s.order(s.request(Select(buyer)))?;
    s.order(s.request(Bike))?;
    let total = s.world().total_money();
    let mut priority = Vec::new();
    while s.world().tick < 90 {
        priority.push(s.world().arrival_priority());
        s.tick()?;
        if s.world().tick == 33 {
            let recruited = s.day(0).unwrap().trips[2 * buyer + 1];
            assert!(recruited.won());
            assert_eq!(recruited.paid, None);
            assert_eq!(s.comparison(0)?.trips[2 * buyer + 1].arrived, None);
        }
    }
    let text = s.save();
    let baseline = s.comparison(0)?;
    assert_eq!(s.save(), text);
    let day = s.day(0).unwrap();
    let w = s.world();
    let changed: Vec<_> = (0..500)
        .filter(|&i| day.trips[i].won() != baseline.trips[i].won())
        .collect();
    assert_eq!(changed, [32, 2 * buyer + 1]);
    assert_eq!(day.trips[32].wage - baseline.trips[32].wage, -WAGE);
    assert_eq!(
        day.trips[2 * buyer + 1].wage - baseline.trips[2 * buyer + 1].wage,
        WAGE
    );
    let mut ties = 0;
    for (id, t) in day.trips.iter().enumerate() {
        let r = &w.residents[id];
        assert_eq!(t.wage, i64::from(r.shifts) * WAGE);
        assert_eq!(t.missed.is_some(), r.missed == 1);
        assert_eq!(t.arrived.is_some() && !t.won(), r.denials == 1);
        assert_eq!(
            (t.meals, t.hunger, t.fatigue),
            (r.meals, r.hunger, r.fatigue)
        );
        let Some(arrival) = t.arrived else { continue };
        let start = priority[usize::from(arrival / 15) - 1];
        assert_eq!(t.start, start);
        let mut group = Vec::new();
        let mut earlier = 0;
        for (other, trip) in day.trips.iter().enumerate() {
            if w.residents[other].job != r.job {
                continue;
            }
            if trip.arrived == Some(arrival) {
                group.push(other);
            }
            if trip.arrived.is_some_and(|a| a < arrival) && trip.won() {
                earlier += 1;
            }
        }
        group.sort_by_key(|i| (i + 500 - start) % 500);
        assert_eq!(group[t.rank - 1], id);
        assert_eq!(t.places, w.workplaces[r.job].capacity - earlier);
        assert_eq!(t.won(), t.rank <= t.places);
        if t.places > 0 && t.places < group.len() {
            ties += 1;
        }
    }
    assert!(ties > 0);
    for (h, home) in day.homes.iter().enumerate() {
        let a = day.trips[2 * h];
        let b = day.trips[2 * h + 1];
        assert_eq!(home.meal_cost, i64::from(a.meals + b.meals) * MEAL_PRICE);
        assert_eq!(home.bike_cost, if h == buyer { BIKE_PRICE } else { 0 });
        assert_eq!(
            home.opening + a.wage + b.wage - home.meal_cost - home.bike_cost,
            home.cash
        );
        assert_eq!(home.cash, w.households[h].cash);
    }
    assert_eq!(w.total_money(), total);
    w.audit()
}

#[test]
fn malformed_and_rechecksummed_logs_still_have_to_replay_exactly() -> Check {
    use rustcity::play::MAX_SESSION_BYTES;
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    s.order(s.request(Select(5)))?;
    s.tick()?;
    s.order(s.request(Plan(1, Activity::Shower)))?;
    let text = s.save();
    let refuses = |input: &str| assert!(Session::load(&plan, &streets, input).is_err());
    for invalid in [
        "",
        "null",
        "<script>",
        "../test",
        "18446744073709551616",
        &"x".repeat(MAX_SESSION_BYTES + 1),
        &text[..text.len() - 1],
        &text.replace("shower", "talk"),
    ] {
        refuses(invalid);
    }
    let (body, _) = text.rsplit_once("check ").unwrap();
    // Independent recomputation exercises the loader beyond its corruption marker.
    let seal = |s: &str| {
        let sum = s.bytes().fold(14695981039346656037u64, |x, b| {
            (x ^ u64::from(b)).wrapping_mul(1099511628211)
        });
        format!("{s}check {sum}")
    };
    assert_eq!(seal(body), text);
    // Keep the last selection consistent with the header. The preview must
    // still reject an impossible household earlier in the same history.
    let mut history = Session::new(&plan, &streets, SEED)?;
    for home in [19, 5] {
        history.order(history.request(Select(home)))?;
    }
    let two = history.save();
    assert_eq!(s.checkpoint(&two)?, (0, Some(5)));
    let (two, _) = two.rsplit_once("check ").unwrap();
    let out_of_town = seal(&two.replacen("select 19", "select 250", 1));
    assert!(s.checkpoint(&out_of_town).is_err());
    refuses(&out_of_town);
    for target in ["6", "250", "18446744073709551615"] {
        let changed = body.replacen("select 5", &format!("select {target}"), 1);
        assert_ne!(changed, body);
        assert!(s.checkpoint(&seal(&changed)).is_err());
        refuses(&seal(&changed));
    }
    for (initial, substitute) in [
        ("-play 1\n", "-play 2\n"),
        (" 41 ", " 42 "),
        (" 1 5 2 ", " 2 5 2 "),
        (" 1 5 2 ", " 1 6 2 "),
        (" 1 5 2 ", " 1 5 32769 "),
        (" 1 5 2 ", " 99999 5 2 "),
        ("0 0 0 select", "0 2 0 select"),
        ("0 0 0 select", "0 0 0 <foo>"),
        ("0 0 0 select", "0 0 0 ../bad"),
        ("1 1 5 shower", "0 1 5 shower"),
        ("1 1 5 shower", "1 1 7 shower"),
        ("1 1 5 shower 1", "1 1 5 shower 2"),
        ("1 1 5 shower 1", "1 1 5 shower 01"),
        ("1 1 5 shower 1", "1 1 5 priority 3"),
        ("1 1 5 shower 1", "1 1 5 priority 01"),
        ("1 1 5 shower 1", "1 1 5 priority 0"),
        ("1 1 5 shower 1", "1 1 5 bike 0"),
        ("pending 5 ", "pending 6 "),
    ] {
        let modified = body.replacen(initial, substitute, 1);
        assert_ne!(modified, body);
        refuses(&seal(&modified));
    }
    Ok(())
}

#[test]
fn a_full_order_log_remains_loadable_and_rejects_the_next_change() -> Check {
    use rustcity::play::{MAX_ORDERS, MAX_SESSION_BYTES};
    let (plan, streets) = track(Map::MappedRustCity);
    let mut s = Session::new(&plan, &streets, SEED)?;
    for i in 0..MAX_ORDERS {
        s.order(s.request(Select(i % 250)))?;
    }
    let text = s.save();
    assert!(text.len() <= MAX_SESSION_BYTES);
    assert!(s.order(s.request(Bike)).is_err());
    assert_eq!(text, s.save());
    let replay = Session::load(&plan, &streets, &text)?;
    assert_eq!(replay.orders().len(), MAX_ORDERS);
    assert!(s.orders() == replay.orders());
    assert!(s.game_bytes() == replay.game_bytes());
    Ok(())
}

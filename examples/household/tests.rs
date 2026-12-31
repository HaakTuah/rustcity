use super::*;
fn at(town: &Town, h: usize, m: u16) -> Row {
    *town[h].iter().rev().find(|r| r.minute <= m).unwrap()
}
#[test]
fn both_histories_account_for_the_same_town() {
    let g = opening(Map::RustCity, HOMES, SEED).unwrap();
    let a = history(&g, false, false).unwrap();
    let b = history(&g, true, false).unwrap();
    for minute in 405..411 {
        let meet = at(&a, 130, minute);
        assert_eq!(meet.pair[0][10], 0);
        assert_eq!(meet.pair[0][4], 411 - u32::from(minute));
    }
    assert_eq!(
        at(&a, 130, 411).pair.map(|p| (p[8], p[9], p[10])),
        [(7, 4, 1), (6, 2, 1)]
    );
    let race = at(&b, 130, 406);
    assert_eq!(race.race, 2);
    assert_eq!(race.pair.map(|p| p[2]), [0, 2]);
    assert_eq!(at(&b, 130, 417).pair[0][19], 0);
    assert_eq!(at(&b, 130, 418).pair[0][19], 1);
    assert_eq!(at(&b, 130, 417).cash - at(&b, 130, 418).cash, 325);
    assert_eq!(at(&a, 130, 435).pair[0][4], 1);
    assert_eq!(at(&b, 130, 435).pair[0][0], 1);
    assert_eq!(at(&b, 130, 510).pair[0][0], 2);
    assert_eq!(at(&a, 130, 525).pair[0][16], 1);
    assert_eq!(at(&b, 80, 525).pair[0][16], 1);
    assert_eq!(at(&a, 80, 525).pair[0][0], 2);
    for (town, expected) in [(&a, vec![160, 310]), (&b, vec![310])] {
        let home = at(town, 130, 450);
        assert_eq!(home.pair.map(|p| p[11]), [1, 1]);
        let mut hired = Vec::new();
        let mut places = 0;
        for h in 0..HOMES {
            for (k, p) in at(town, h, 525).pair.iter().enumerate() {
                if p[17] == 10 && p[0] == 2 {
                    places += 1;
                    if p[1] == u32::from(rustcity::SHIFT_TICKS) {
                        hired.push(h * 2 + k);
                    }
                }
            }
        }
        assert_eq!(places, 6);
        assert_eq!(hired, expected);
        for minute in [1260, 1770] {
            let shifts: u32 = (0..HOMES)
                .map(|h| at(town, h, minute).pair.map(|p| p[15]).iter().sum::<u32>())
                .sum();
            assert_eq!(shifts, 300);
        }
    }
    assert_eq!(at(&a, 130, 1260).cash, 21343);
    assert_eq!(at(&b, 130, 1260).cash, 27643);
    assert_eq!(at(&a, 80, 1260).cash - at(&b, 80, 1260).cash, 6300);
    assert_eq!(at(&a, 130, 1770).pair[0][10], 1);
    assert_eq!(at(&b, 130, 1770).pair[0][10], 0);
    assert_eq!(at(&a, 130, 1770).cash, 20693);
    assert_eq!(at(&b, 130, 1770).cash, 26993);
    assert_eq!(
        (0..HOMES).filter(|&h| a[h] != b[h]).collect::<Vec<_>>(),
        [80, 130]
    );
}

const FINAL: u16 = 7 * 1440;

#[test]
fn same_save_four_choices_and_named_wage_transfers() {
    let g = opening(Map::RustCity, HOMES, SEED).unwrap();
    let walk = history(&g, false, false).unwrap();
    for (priority, bike, departure, arrival, evening, tomorrow, end, shifts) in [
        (false, false, 450, 525, 21343, 20693, 31793, [2, 2]),
        (true, false, 435, 510, 27643, 26993, 38093, [3, 2]),
        (false, true, 450, 495, 23143, 22493, 46193, [4, 3]),
        (true, true, 435, 480, 23143, 22493, 46193, [4, 3]),
    ] {
        let town = history(&g, priority, bike).unwrap();
        let home = |m| at(&town, FOCUS, m);
        assert_eq!(home(405).cash, if bike { 10868 } else { 15368 });
        assert_eq!(
            home(405).pair.map(|p| p[20]),
            if bike { [45, 30] } else { [75, 45] }
        );
        assert_eq!(home(departure - 1).pair[0][0], 0);
        assert_eq!(home(departure).pair[0][0], 1);
        assert_eq!(home(arrival - 1).pair[0][0], 1);
        assert_eq!(
            home(arrival).pair[0][0],
            if bike || priority { 2 } else { 3 }
        );
        assert_eq!(home(420).pair[1][0], 1);
        assert_eq!(home(if bike { 450 } else { 465 }).pair[1][0], 2);
        assert_eq!(home(1260).cash, evening);
        assert_eq!(home(1770).cash, tomorrow);
        let week = home(FINAL);
        assert_eq!(week.cash, end);
        assert_eq!(week.pair.map(|p| p[15]), shifts);
        assert_eq!(
            week.pair.map(|p| p[21]),
            if bike { [630, 420] } else { [1050, 630] }
        );
        assert_eq!(
            week.pair.map(|p| (p[8], p[9], p[10])),
            if priority {
                [(0, 0, 0); 2]
            } else {
                [(7, 4, 1), (6, 2, 1)]
            }
        );
        let mut changed = Vec::new();
        for day in 1..=7 {
            let at_close = day * 1440;
            for h in 0..HOMES {
                let row = at(&town, h, at_close);
                assert_eq!(row.bike, h == FOCUS && bike);
                for member in 0..2 {
                    let diff = |m| {
                        let paid = |t| i64::from(at(t, h, m).pair[member][15]);
                        paid(&town) - paid(&walk)
                    };
                    let delta = diff(at_close) - diff(if day == 1 { 405 } else { at_close - 1440 });
                    if delta != 0 {
                        changed.push((day, 2 * h + member, delta));
                    }
                }
            }
        }
        let mut expected = Vec::new();
        if bike || priority {
            expected.extend([(1, 160, -1), (1, 260, 1)]);
        }
        if bike {
            expected.extend([(5, 61, -1), (5, 261, 1), (7, 260, 1), (7, 310, -1)]);
        }
        assert_eq!(changed, expected);
    }
    assert_eq!(g, opening(Map::RustCity, HOMES, SEED).unwrap());
}

#[test]
fn a_balanced_ledger_alone_cannot_verify_the_winners() {
    let mut game = opening(Map::RustCity, HOMES, SEED).unwrap();
    game.buy_bike().unwrap();
    let purchased = game.save();
    assert!(game.buy_bike().is_err());
    assert_eq!(game.save(), purchased);
    game.select(80).unwrap();
    while game.world().tick < 84 {
        game.tick().unwrap();
    }
    let w = game.world();
    assert_eq!(w.external.shop, 228100);
    assert_eq!(w.external.payroll, 86310000);
    let winners = |world: &World| [260, 160].map(|i| world.residents[i].shifts);
    assert_eq!(winners(w), [1, 0]);
    let mut wrong = w.clone();
    wrong.households[130].cash -= WAGE;
    wrong.households[80].cash += WAGE;
    assert_eq!(wrong.total_money(), w.total_money());
    assert!(wrong.audit().is_err());
    // Make the counts agree with the wrong wage. The ledger now balances.
    for (i, shifts) in [(260, 0), (160, 1)] {
        wrong.residents[i].shifts = shifts;
        wrong.residents[i].denials = 1 - shifts;
    }
    assert_eq!(wrong.total_money(), w.total_money());
    assert_eq!(wrong.external, w.external);
    wrong.audit().unwrap();
    assert_ne!(winners(&wrong), [1, 0]);
    assert_ne!(&wrong, w);
}

#[test]
fn the_strip_town_changes_when_the_bike_pays_for_itself() {
    let g = opening(Map::LongyearCity, HOMES, SEED).unwrap();
    for priority in [false, true] {
        let foot = history(&g, priority, false).unwrap();
        let bike = history(&g, priority, true).unwrap();
        assert_eq!(
            (0..HOMES)
                .filter(|&h| foot[h] != bike[h])
                .collect::<Vec<_>>(),
            [80, 130]
        );
        for (town, arrival, evening, end, travel) in [
            (
                &foot,
                if priority { 480 } else { 495 },
                27643,
                63293,
                [630, 210],
            ),
            (
                &bike,
                if priority { 465 } else { 480 },
                23143,
                65093,
                [420, 210],
            ),
        ] {
            let a = |minute| at(town, FOCUS, minute).pair[0];
            assert_eq!(a(arrival - 1)[0], 1);
            assert_eq!(a(arrival)[0], 2);
            assert_eq!(at(town, FOCUS, 435).pair[1][0], 2);
            assert_eq!(at(town, FOCUS, 1260).cash, evening);
            assert_eq!(at(town, 80, 1260).cash, 11401);
            assert_eq!(at(town, FOCUS, 1260).pair.map(|p| p[15]), [1, 1]);
            assert_eq!(at(town, FOCUS, FINAL).cash, end);
            assert_eq!(at(town, FOCUS, FINAL).pair.map(|p| p[21]), travel);
            assert_eq!(a(FINAL)[10], u32::from(!priority));
        }
        for day in 1..=7 {
            let m = day * 1440;
            let delta = i64::from(day >= 6);
            assert_eq!(
                at(&bike, FOCUS, m).cash - at(&foot, FOCUS, m).cash,
                WAGE * delta - BIKE_PRICE
            );
            assert_eq!(at(&bike, 80, m).cash - at(&foot, 80, m).cash, -WAGE * delta);
            for (home, sign) in [(80, -1), (FOCUS, 1)] {
                let shifts = |town| i64::from(at(town, home, m).pair[0][15]);
                assert_eq!(shifts(&bike) - shifts(&foot), sign * delta);
            }
        }
    }
}

#[test]
fn buying_can_change_an_indoor_choice_before_either_person_leaves() {
    use rustcity::Activity::{Breakfast, Free, Talk};
    for map in [Map::RustCity, Map::LongyearCity] {
        let mut walk = opening(map, HOMES, SEED).unwrap();
        walk.select(71).unwrap();
        let mut ride = walk.clone();
        ride.buy_bike().unwrap();
        let mut cache = IndoorCache::default();
        for (game, cost) in [(&mut walk, 0), (&mut ride, BIKE_PRICE)] {
            game.select(130).unwrap();
            let frames = game.tick_observed(&mut cache).unwrap();
            let before = frames
                .iter()
                .find(|r| r.household == 71 && r.minute == 419)
                .unwrap();
            assert_eq!(before.minds.map(|m| m.activity), [Free; 2]);
            assert_eq!(before.cash, 13806 - cost);
        }
        let mind = |game: &Game| game.world().routines().unwrap().people[143];
        let p = |game: &Game| game.world().residents[143].clone();
        assert_eq!(mind(&walk).activity, Breakfast);
        assert_eq!(mind(&ride).activity, Talk);
        assert_eq!(ride.world().routines().unwrap().people[142].activity, Talk);
        assert_eq!(mind(&ride).bond.meetings, 0);
        for t in 29..=WEEK {
            walk.tick_with_paths(&mut cache).unwrap();
            ride.tick_with_paths(&mut cache).unwrap();
            if t == 29 {
                assert_eq!(
                    (mind(&walk).bond.meetings, mind(&ride).bond.meetings),
                    (0, 1)
                );
                assert_eq!((p(&walk).hunger, p(&ride).hunger), (1, 40));
            }
            if t == TICKS_PER_DAY {
                assert_eq!((p(&walk).hunger, p(&ride).hunger), (13, 52));
            }
        }
        assert_eq!((p(&walk).meals, p(&ride).meals), (14, 13));
        assert_eq!((mind(&walk).breakfasts, mind(&ride).breakfasts), (7, 4));
        assert_eq!((p(&walk).hunger, p(&ride).hunger), (14, 14));
        let extra = if map == Map::LongyearCity { WAGE } else { 0 };
        assert_eq!(
            ride.world().households[71].cash - walk.world().households[71].cash,
            extra - BIKE_PRICE + MEAL_PRICE
        );
        assert_eq!(walk.world().total_money(), ride.world().total_money());
    }
}

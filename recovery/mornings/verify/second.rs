//! Fork the first evening's household checkpoint. Keep the earlier bike
//! purchase and all prior choices fixed in both branches.
use rustcity::{
    play::{Action::*, Session},
    Game, IndoorCache, BIKE_PRICE, WAGE,
};
use std::{fs, io::Write};

fn verify(tag: &str, s: &Session, d: &Game, plan: &str, streets: &str) -> Result<(), String> {
    let value = s.save();
    let replay = Session::load(plan, streets, &value)?;
    assert_eq!(replay.save(), value);
    assert_eq!(replay.game_bytes(), d.save());
    for i in 0..=s.today() {
        assert_eq!(replay.day(i), s.day(i));
    }
    let path = format!("/out/exact/RustCity-second-{tag}.play");
    if let Ok(existing) = fs::read(&path) {
        assert_eq!(existing, value.as_bytes());
    } else {
        fs::File::create_new(path)
            .unwrap()
            .write_all(value.as_bytes())
            .unwrap();
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let p = fs::read_to_string("/maps/RustCity.plan").unwrap();
    let g = fs::read_to_string("/maps/RustCity.streets").unwrap();
    let file = fs::read_to_string("/out/exact/RustCity-true-80.play").unwrap();
    let mut evening = Session::load(&p, &g, &file)?;
    let mut direct = Game::load(&fs::read("/out/exact/RustCity-true-80.rct").unwrap())?;
    direct.select(56)?;
    evening.order(evening.request(Select(56)))?;
    verify("evening", &evening, &direct, &p, &g)?;
    let mut cases = Vec::new();
    for order in [false, true] {
        let mut session = Session::load(&p, &g, &evening.save())?;
        let mut game = Game::load(&direct.save())?;
        if order {
            session.order(session.request(Bike))?;
            game.buy_bike()?;
        }
        let mut cache = IndoorCache::default();
        for t in 80..=176 {
            assert_eq!(session.world().tick, t);
            assert_eq!(session.world(), game.world());
            assert_eq!(session.game_bytes(), game.save());
            if t == 176 {
                break;
            }
            session.tick()?;
            game.tick_planned(&mut cache, None, None)?;
        }
        verify(
            if order { "acted" } else { "kept" },
            &session,
            &game,
            &p,
            &g,
        )?;
        let day = session.day(1).unwrap();
        let base = session.comparison(1)?;
        for id in [12, 112, 113, 207, 212, 213] {
            let t = day.trips[id];
            println!("second={order} id={id} job={} arrival={:?} rank={}/{} rotation={} wage={} paid={:?} cash={} no_orders_wage={} no_orders_cash={}",
                session.world().residents[id].job,t.arrived,t.rank,t.places,t.start,t.wage,t.paid,day.homes[id/2].cash,base.trips[id].wage,base.homes[id/2].cash);
        }
        assert_eq!(day.trips.len(), 500);
        assert_eq!(day.homes.len(), 250);
        cases.push(session);
    }
    let (before, after) = (cases[0].day(1).unwrap(), cases[1].day(1).unwrap());
    let changes: Vec<_> = after
        .trips
        .iter()
        .zip(&before.trips)
        .enumerate()
        .filter_map(|(id, (a, b))| {
            (a.won() != b.won() || a.wage != b.wage).then_some((id, a.wage - b.wage))
        })
        .collect();
    println!("Second purchase only. Day two changes {changes:?}.");
    assert_eq!(changes, [(12, -WAGE), (112, WAGE)]);
    assert_eq!(
        (before.homes[56].cash, after.homes[56].cash),
        (23217, 25017)
    );
    assert_eq!(
        after.homes[56].cash - before.homes[56].cash,
        WAGE - BIKE_PRICE
    );
    assert_eq!(after.homes[6].cash - before.homes[6].cash, -WAGE);
    for i in 0..250 {
        if i != 56 && i != 6 {
            assert_eq!(before.homes[i].cash, after.homes[i].cash);
        }
    }
    assert_eq!(after.trips[112].paid, Some(1020));
    assert_eq!(before.trips[112].arrived, Some(585));
    assert!(before.trips[212].won() && after.trips[212].won());
    for (id, rank) in [(207, 1), (212, 2), (12, 3)] {
        let t = after.trips[id];
        assert_eq!(
            (t.arrived, t.start, t.rank, t.places, t.won()),
            (Some(555), 57, rank, 2, rank <= 2)
        );
    }
    assert_eq!(cases[1].comparison(1)?, cases[0].comparison(1)?);
    assert_eq!(cases[1].last_decision(1).unwrap().household(), 56);
    assert_eq!(cases[1].without_last_decision(1)?, *before);
    assert_ne!(cases[1].comparison(1)?, *before);
    assert_eq!(cases[1].comparison(1)?.homes[56].cash, 29517);
    assert_eq!(
        cases[1].without_last_decision(0)?,
        *cases[0].day(0).unwrap()
    );
    println!("Against all orders the home has -45.00. Leaving out just its own latest purchase gives +18.00.");
    let mut s = cases.pop().unwrap();
    let mut game = Game::load(&s.game_bytes())?;
    for id in [6, 56, 106] {
        game.select(id)?;
        s.order(s.request(Select(id)))?;
        if id == 6 {
            verify("third", &s, &game, &p, &g)?;
        }
        assert_eq!(s.game_bytes(), game.save());
        assert_eq!(s.last_decision(1).unwrap().household(), 56);
        assert_eq!(s.without_last_decision(1)?, *cases[0].day(1).unwrap());
    }
    let mut cache = IndoorCache::default();
    while game.world().tick < 272 {
        game.tick_planned(&mut cache, None, None)?;
        s.tick()?;
        assert_eq!(game.save(), s.game_bytes());
    }
    let day = s.day(2).unwrap();
    let none = s.comparison(2)?;
    assert_eq!(day.homes[106].cash, 42157);
    for (id, paid) in [(213, true), (318, false)] {
        let record = day.trips[id];
        assert_eq!(s.world().residents[id].job, 14);
        assert_eq!(
            (record.arrived, record.start, record.won()),
            (Some(555), 95, paid)
        );
        assert_eq!(none.trips[id].won(), !paid);
    }
    assert!(day.trips[212].won() && !none.trips[212].won());
    assert!(!day.trips[11].won() && none.trips[11].won());
    verify("day-three", &s, &game, &p, &g)?;
    println!("Day three changed both workplaces. The 09:15 tie on job 14 admitted 213 over 318. 212 gained and 11 lost at job 49.");
    println!("Both forks reproduced through 20:00 day two. Tove now earns the wage. Ida 212 keeps her place at the tie, Ida 12 loses hers.");
    Ok(())
}

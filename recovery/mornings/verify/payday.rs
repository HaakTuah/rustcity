//! A private gameplay reference. Pair an actual admission reversal with a tie
//! that changes no pay. Every displayed number comes from a direct session.
use rustcity::{
    play::{Action, Session},
    Game, IndoorCache, Stage, BIKE_PRICE, WAGE,
};
use std::{fs, io::Write};

const CITY: &str = "RustCity";

fn save(label: &str, t: &Session, p: &str, g: &str, d: &Game) -> Result<Session, String> {
    let msg = t.save();
    let rt = Session::load(p, g, &msg)?;
    assert_eq!(rt.save(), msg);
    assert_eq!(rt.active(), t.active());
    assert_eq!(rt.game_bytes(), d.save());
    for i in 0..=t.today() {
        assert_eq!(rt.day(i), t.day(i));
    }
    let out = format!("/out/exact/{CITY}-payday-{label}.play");
    fs::File::create_new(out)
        .unwrap()
        .write_all(msg.as_bytes())
        .unwrap();
    Ok(rt)
}
fn act(s: &mut Session, d: &mut Game, cmd: Action) -> Result<(), String> {
    s.order(s.request(cmd))?;
    match cmd {
        Action::Select(h) => d.select(h)?,
        Action::Bike => d.buy_bike()?,
        _ => unreachable!(),
    }
    assert_eq!(s.game_bytes(), d.save());
    Ok(())
}
fn main() -> Result<(), String> {
    let p = fs::read_to_string(format!("/maps/{CITY}.plan")).unwrap();
    let g = fs::read_to_string(format!("/maps/{CITY}.streets")).unwrap();
    let mut s = Session::new(&p, &g, 20261227)?;
    let mut none = Session::new(&p, &g, 20261227)?;
    let mut direct = Game::routed(&p, &g, 20261227)?;
    direct.enable_routines(Stage::Context)?;
    let mut scratch = IndoorCache::default();
    for tick in 0..=125 {
        assert_eq!(direct.world().tick, tick);
        if tick == 27 {
            act(&mut s, &mut direct, Action::Select(106))?;
            act(&mut s, &mut direct, Action::Bike)?;
        }
        if tick == 84 {
            let day = s.day(0).unwrap();
            let plain = none.day(0).unwrap();
            assert_eq!(&s.comparison(0)?, plain);
            let changes: Vec<_> = day
                .trips
                .iter()
                .zip(&plain.trips)
                .enumerate()
                .filter_map(|(id, (a, b))| {
                    (a.won() != b.won() || a.wage != b.wage).then_some((id, a.wage - b.wage))
                })
                .collect();
            assert_eq!(changes, [(112, -WAGE), (212, WAGE)]);
            for (worker, position, paid) in [(212, 1, true), (112, 2, false)] {
                let r = day.trips[worker];
                assert_eq!(s.world().residents[worker].job, 49);
                assert_eq!(
                    (r.arrived, r.start, r.rank, r.places, r.won()),
                    (Some(570), 162, position, 1, paid)
                );
                assert_eq!(r.won(), !plain.trips[worker].won());
            }
            assert_eq!(day.trips[213].wage, plain.trips[213].wage);
            // Another real cutoff. A tie on its own is not a wage change.
            for (id, rank) in [(209, 1), (307, 2), (13, 3), (14, 4), (114, 5)] {
                assert_eq!(s.world().residents[id].job, 0);
                let r = day.trips[id];
                assert_eq!(r, plain.trips[id]);
                assert_eq!(
                    (r.arrived, r.start, r.rank, r.places, r.won()),
                    (Some(540), 172, rank, 3, rank <= 3)
                );
            }
            assert_eq!(
                day.homes[106].cash - plain.homes[106].cash,
                WAGE - BIKE_PRICE
            );
            assert_eq!((day.homes[56].cash, plain.homes[56].cash), (17892, 24192));
            println!("Tick 84. Job 49 rank 1 was 212, the new wage. 112 lost it. Job 0 rank 3 was 13, rank 4 was 14. Both unchanged.");
            act(&mut s, &mut direct, Action::Select(56))?;
            assert!(!s.world().households[56].bike);
            assert!(s.world().households[56].cash >= BIKE_PRICE);
            s = save("visited", &s, &p, &g, &direct)?;
            act(&mut s, &mut direct, Action::Bike)?;
            assert_eq!(s.world().households[56].cash, 13392);
            assert_eq!(s.day(0).unwrap().trips[112].wage, 0);
            assert_eq!(s.day(0).unwrap().trips[113].wage, WAGE);
            println!(
                "Home 56: 178.92 vs 241.92 kr, then 133.92 kr after two bikes. Payroll unchanged."
            );
            s = save("bought", &s, &p, &g, &direct)?;
        }
        if tick == 85 {
            act(&mut s, &mut direct, Action::Select(106))?;
            s = save("returned", &s, &p, &g, &direct)?;
        }
        if [86, 125].contains(&tick) {
            assert!(s.world().households[56].bike);
            assert_eq!(s.active(), 106);
            s = save(
                if tick == 86 { "continued" } else { "tomorrow" },
                &s,
                &p,
                &g,
                &direct,
            )?;
        }
        assert_eq!(s.game_bytes(), direct.save());
        assert_eq!(s.world(), direct.world());
        if tick == 125 {
            break;
        }
        direct.tick_planned(&mut scratch, None, None)?;
        s.tick()?;
        none.tick()?;
    }
    assert_eq!(s.comparison(1)?, *none.day(1).unwrap());
    println!("Matched played state through tick 125 after return and reload. The same-time no-orders comparison also matched a second uncontaminated run.");
    Ok(())
}

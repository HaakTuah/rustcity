//! Private verifier for one change to one household. No client or render state.
#[allow(dead_code)]
#[path = "ledger.rs"]
mod checks;
use rustcity::{
    play::{Action, Day, Event, Session},
    Game, IndoorCache, Priority, Stage,
};
use std::{env, fs, io::Write, path::Path};

fn output(file: &str) -> fs::File {
    fs::File::create_new(file).expect("use an empty output directory")
}
fn at(t: Option<u16>) -> String {
    t.map(|x| format!("{:02}:{:02}", x / 60, x % 60))
        .unwrap_or_default()
}
fn report(city: &str, kind: &str, s: &Session, other: &Day) {
    let real = s.day(0).unwrap();
    let mut rows = std::io::BufWriter::new(output(&format!("{city}-{kind}.tsv")));
    writeln!(rows,"resident\thome\tjob\twake\tdue\tleave\tarrive\trotation\trank\tvacancies\thired\tpaid_at\twage_ore\tno_order_wage_ore\thome_cash_ore\tno_order_home_cash_ore\thome_food_ore\thome_breakfast_ore\ttalk\twarmth\ttrust\tcompany_need\tno_order_warmth\tno_order_trust\tpriority\tdelay_min\thunger\topening_ore").unwrap();
    for (i, t) in real.trips.iter().enumerate() {
        let h = i / 2;
        let a = real.homes[h];
        let b = other.homes[h];
        let r = other.trips[i];
        assert_eq!(
            a.opening + real.trips[2 * h].wage + real.trips[2 * h + 1].wage - a.meal_cost,
            a.cash
        );
        assert_eq!(
            real.breakfast_cost(h),
            (i64::from(real.trips[h * 2].mind.breakfasts)
                + i64::from(real.trips[h * 2 + 1].mind.breakfasts))
                * rustcity::MEAL_PRICE
        );
        writeln!(rows,"{i}\t{h}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}",s.world().residents[i].job,
            at(Some(t.wake)),at(Some(t.due)),at(t.departed),at(t.arrived),t.start,t.rank,t.places,t.won(),at(t.paid),t.wage,r.wage,a.cash,b.cash,a.meal_cost,real.breakfast_cost(h),at(a.talked),t.mind.bond.warmth,t.mind.bond.trust,t.mind.social_need,r.mind.bond.warmth,r.mind.bond.trust,a.priority,t.mind.delay*15,t.hunger,a.opening).unwrap();
    }
    rows.flush().unwrap();
}
fn control(
    city: &str,
    plan: &str,
    streets: &str,
    kind: &str,
    goal: Option<Priority>,
) -> Result<(), String> {
    let home = if goal.is_none() { 23 } else { 129 };
    let end = if home == 23 { 28 } else { 80 };
    let mut s = Session::new(plan, streets, 20261227)?;
    let mut g = Game::routed(plan, streets, 20261227)?;
    g.enable_routines(Stage::Context)?;
    let mut paths = IndoorCache::default();
    for t in 0..=end {
        if t == 27 {
            let visit = |s: &mut Session, g: &mut Game, h| -> Result<(), String> {
                s.order(s.request(Action::Select(h)))?;
                g.select(h)
            };
            if let Some(aim) = goal {
                visit(&mut s, &mut g, 106)?;
                visit(&mut s, &mut g, home)?;
                if aim != Priority::Personal {
                    s.order(s.request(Action::Priority(aim)))?;
                    g.set_priority(aim)?;
                }
                visit(&mut s, &mut g, 106)?;
            } else {
                visit(&mut s, &mut g, home)?;
                visit(&mut s, &mut g, 33)?;
            }
        }
        if t == end {
            s.order(s.request(Action::Select(home)))?;
            g.select(home)?;
        }
        assert_eq!(s.active(), g.active());
        assert!(g.world() == s.world(), "{city} {kind} {t}");
        if t == end || (home == 129 && [27, 28, 30].contains(&t)) {
            let play = s.save();
            let bytes = g.save();
            assert_eq!(s.game_bytes(), bytes);
            let restored = Session::load(plan, streets, &play)?;
            assert_eq!(s.day(0), restored.day(0));
            assert_eq!(play, restored.save());
            g = Game::load(&bytes)?;
            assert_eq!(bytes, g.save());
            s = restored;
            output(&format!("{city}-{kind}-{t}.play"))
                .write_all(play.as_bytes())
                .unwrap();
        }
        if t < end {
            checks::verify(&mut s)?;
            g.tick_with_paths(&mut paths)?;
        }
    }
    let actual = s.day(0).unwrap();
    let reference = s.comparison(0)?;
    if s.last_decision(0).is_some() {
        assert_eq!(reference, s.without_last_decision(0)?);
    } else {
        assert_eq!(&reference, actual);
    }
    let gap = s.last_absence(home).unwrap();
    assert_eq!((gap.left, gap.returned), (27, end));
    let moments = actual.morning(home);
    let mut events = output(&format!("{city}-{kind}.txt"));
    for e in moments {
        writeln!(
            events,
            "{} {} {} {:?} {:?}",
            at(Some(e.minute)),
            if e.during(gap) { "Away" } else { "Before" },
            e.resident,
            e.priority,
            e.event
        )
        .unwrap();
    }
    if home == 23 {
        assert!(moments
            .iter()
            .any(|e| !e.during(gap) && matches!(e.event, Event::Declined(_))));
        assert!(moments
            .iter()
            .any(|e| e.during(gap) && matches!(e.event, Event::Talked { .. })));
    } else {
        report(city, kind, &s, &reference);
        if goal == Some(Priority::Together) {
            assert_eq!(actual.homes[home].talked, Some(425));
            assert_eq!(actual.trips[258].departed, Some(450));
            assert_eq!(reference.trips[258].departed, Some(435));
            let changes: Vec<_> = (0..500)
                .filter(|&id| actual.trips[id].wage != reference.trips[id].wage)
                .collect();
            if city == "RustCity" {
                assert_eq!(changes, [58, 258]);
            } else {
                assert!(changes.is_empty());
            }
        }
    }
    println!(
        "{city} {kind}: verified {end} ticks, 500 people, 250 homes and all restored decisions"
    );
    Ok(())
}
fn main() -> Result<(), String> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let [root] = args.as_slice() else {
        return Err("Use mornings MAPS in an empty directory".into());
    };
    for city in ["RustCity", "LongyearCity"] {
        let read = |ext: &str| {
            fs::read_to_string(Path::new(root).join(format!("{city}.{ext}")))
                .map_err(|e| e.to_string())
        };
        let (plan, streets) = (read("plan")?, read("streets")?);
        for (kind, goal) in [
            ("own", Some(Priority::Personal)),
            ("together", Some(Priority::Together)),
            ("breakfast", Some(Priority::Breakfast)),
            ("reconsider", None),
        ] {
            control(city, &plan, &streets, kind, goal)?;
        }
    }
    Ok(())
}

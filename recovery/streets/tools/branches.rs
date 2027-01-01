//! Private study, compiled against the same independent rustcity library. No renderer.
//! Do not use timing from this instrumented comparison as a throughput benchmark.
use rustcity::{
    play::{Action, Day, Session, Trip},
    Activity, Game, IndoorCache, Priority, Stage, World, BIKE_PRICE, MAX_TICK, MEAL_PRICE,
    TICKS_PER_DAY, WAGE,
};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufWriter, Write},
    time::Instant,
};

const HOME: usize = 129;
const TARGET: usize = HOME * 2;
const UNTIL: u32 = 7 * TICKS_PER_DAY;
const SPLIT: u32 = 27;

fn request(s: &mut Session, a: Action) -> Result<(), String> {
    s.order(s.request(a))
}
fn equal_state(a: &Session, b: &Session, navigation: bool) {
    let (x, y) = (a.world(), b.world());
    if x != y {
        let human = x
            .residents
            .iter()
            .zip(&y.residents)
            .position(|(r, s)| r != s);
        let h = x
            .households
            .iter()
            .zip(&y.households)
            .position(|(r, s)| r != s);
        let mind = x
            .routines()
            .unwrap()
            .people
            .iter()
            .zip(&y.routines().unwrap().people)
            .position(|(r, s)| r != s);
        panic!(
            "state divergence at tick {} household {:?} resident {:?} mind {:?}",
            x.tick, h, human, mind
        )
    }
    assert_eq!(a.today(), b.today());
    assert!(
        a.day(a.today()) == b.day(b.today()),
        "receipt mismatch {}",
        x.tick
    );
    for h in 0..250 {
        assert_eq!(
            a.minutes(h),
            b.minutes(h),
            "most recent minute sequence household {h} at {}",
            x.tick
        );
        assert!(a.pending(h) == b.pending(h));
    }
    if !navigation {
        assert_eq!(a.active(), b.active());
        assert!(a.orders() == b.orders(), "admitted orders {}", x.tick);
    }
}
fn restore(a: &Session, p: &str, g: &str) -> Result<Session, String> {
    let bytes = a.save();
    let stale = a.request(Action::Select(88));
    let mut b = Session::load(p, g, &bytes)?;
    if b.order(stale).is_ok() {
        return Err("stale request applied".into());
    }
    equal_state(a, &b, false);
    assert_eq!(bytes, b.save());
    assert_eq!(a.game_bytes(), b.game_bytes());
    for d in 0..=a.today() {
        assert!(a.day(d) == b.day(d))
    }
    Ok(b)
}
fn records(z: &World, d: &Day) {
    assert_eq!(z.residents.len(), 500);
    assert_eq!(d.trips.len(), 500);
    assert_eq!(d.homes.len(), 250);
    for (i, h) in d.homes.iter().enumerate() {
        let pair = &d.trips[2 * i..2 * i + 2];
        assert_eq!(
            h.opening + pair.iter().map(|t| t.wage).sum::<i64>() - h.bike_cost - h.meal_cost,
            h.cash
        );
        assert_eq!(
            h.meal_cost,
            pair.iter().map(|t| i64::from(t.meals)).sum::<i64>() * MEAL_PRICE
        );
        for t in pair {
            if t.wage != 0 {
                assert_eq!(t.wage, WAGE);
                assert!(t.won() && t.paid.is_some())
            }
        }
    }
}
fn accounting(x: &Session, money: i64) {
    let w = x.world();
    assert_eq!(w.total_money(), money);
    let mut count = vec![0; w.workplaces.len()];
    for r in &w.residents {
        if matches!(r.phase, rustcity::Phase::Working(_)) {
            count[r.job] += 1
        }
    }
    assert!(count
        .iter()
        .zip(&w.workplaces)
        .all(|(&n, j)| n <= j.capacity));
}
fn hh(t: Option<u16>) -> String {
    t.map(|m| format!("{:02}:{:02}", m / 60, m % 60))
        .unwrap_or_else(|| "-".to_string())
}
fn describe(t: &Trip) -> String {
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        hh(t.departed),
        hh(t.arrived),
        t.rank,
        t.start,
        t.places,
        t.won(),
        hh(t.paid),
        t.wage,
        hh(t.returned),
        t.duration,
        t.return_duration,
        t.mind.bond.meetings,
        t.mind.bond.trust,
        t.mind.bond.warmth,
        t.mind.delay,
        t.hunger,
        t.meals,
        t.fatigue
    )
}
fn day_report(
    prefix: &str,
    d: usize,
    w: &World,
    x: &Day,
    y: &Day,
    deltas: &mut impl Write,
    days: &mut impl Write,
) {
    records(w, x);
    records(w, y);
    let a = x.homes[HOME];
    let b = y.homes[HOME];
    let mut wins = vec![];
    let mut losses = vec![];
    let mut changed = 0;
    let mut other = 0;
    let mut jobs = 0;
    let mut travel = 0;
    for (i, (u, v)) in x.trips.iter().zip(&y.trips).enumerate() {
        if u == v {
            continue;
        }
        changed += 1;
        if i / 2 != HOME {
            other += 1
        }
        if u.won() != v.won() {
            jobs += 1
        }
        if u.duration != v.duration || u.return_duration != v.return_duration {
            travel += 1
        }
        if v.wage > u.wage {
            wins.push(i)
        }
        if v.wage < u.wage {
            losses.push(i)
        }
        writeln!(
            deltas,
            "{prefix}\t{}\t{i}\t{}\t{}\t{}\t{}",
            d + 1,
            i / 2,
            w.residents[i].job,
            describe(u),
            describe(v)
        )
        .unwrap()
    }
    let household = x
        .homes
        .iter()
        .zip(&y.homes)
        .filter(|(u, v)| u.cash != v.cash)
        .count();
    let purse =
        y.homes.iter().map(|h| h.cash).sum::<i64>() - x.homes.iter().map(|h| h.cash).sum::<i64>();
    writeln!(days,"{prefix}\t{}\t{changed}\t{other}\t{travel}\t{jobs}\t{wins:?}\t{losses:?}\t{household}\t{purse}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        d+1,hh(a.talked),hh(b.talked),b.cash-a.cash,b.meal_cost-a.meal_cost,
        b.bike_cost-a.bike_cost,
        i32::from(y.trips[TARGET].mind.bond.trust)-i32::from(x.trips[TARGET].mind.bond.trust),
        i32::from(y.trips[TARGET+1].mind.bond.trust)-i32::from(x.trips[TARGET+1].mind.bond.trust),
        i32::from(y.trips[TARGET].mind.bond.warmth)-i32::from(x.trips[TARGET].mind.bond.warmth),
        i32::from(y.trips[TARGET+1].mind.bond.warmth)-i32::from(x.trips[TARGET+1].mind.bond.warmth),
        (y.trips[TARGET].wage+y.trips[TARGET+1].wage)-(x.trips[TARGET].wage+x.trips[TARGET+1].wage)).unwrap();
}
#[derive(Default)]
struct First {
    emitted: BTreeSet<&'static str>,
    rows: Vec<String>,
}
impl First {
    fn note(&mut self, m: u32, tag: &'static str, who: usize, detail: String) {
        if self.emitted.insert(tag) {
            self.rows.push(format!("{m}\t{tag}\t{who}\t{detail}"))
        }
    }
    fn diagnostic(&mut self, a: &Session, b: &Session) {
        let now = a.world().tick * 15;
        assert_eq!(a.world().tick, b.world().tick);
        let first = (0..a.orders().len().max(b.orders().len()))
            .find(|i| a.orders().get(*i) != b.orders().get(*i));
        if let Some(i) = first {
            let q = b.orders().get(i).or_else(|| a.orders().get(i)).unwrap();
            self.note(
                now,
                "order",
                q.household(),
                format!("index={i} tick={} action={:?}", q.tick(), q.action()),
            )
        }
        for (k, (x, y)) in a
            .world()
            .households
            .iter()
            .zip(&b.world().households)
            .enumerate()
        {
            if x != y {
                self.note(
                    now,
                    "household",
                    k,
                    format!(
                        "bike={}->{} cash_delta={} shop_delta={}",
                        x.bike,
                        y.bike,
                        y.cash - x.cash,
                        b.world().external.shop - a.world().external.shop
                    ),
                );
                break;
            }
        }
        let r = a.world().routines().unwrap();
        let t = b.world().routines().unwrap();
        for h in 0..250 {
            if r.priority(h) != t.priority(h) {
                self.note(
                    now,
                    "priority",
                    h,
                    format!("{:?}->{:?}", r.priority(h), t.priority(h)),
                );
                break;
            }
        }
    }
    fn tick(&mut self, a: &Session, b: &Session) {
        let now = a.world().tick * 15;
        let (x, y) = (a.world(), b.world());
        if !self.emitted.contains("household") && x.households != y.households {
            self.diagnostic(a, b)
        }
        for (u, v) in a.minutes(HOME).iter().zip(b.minutes(HOME)) {
            assert_eq!(u.minute, v.minute);
            for i in 0..2 {
                let (p, q) = (u.minds[i], v.minds[i]);
                if u.proposals[i] != v.proposals[i] || u.displaced[i] != v.displaced[i] {
                    self.note(
                        u.minute as u32,
                        "choice",
                        TARGET + i,
                        format!(
                            "{:?}->{:?} displaced {:?}->{:?}",
                            u.proposals[i], v.proposals[i], u.displaced[i], v.displaced[i]
                        ),
                    )
                }
                if (p.activity, p.position, p.remaining) != (q.activity, q.position, q.remaining) {
                    self.note(
                        u.minute as u32,
                        "activity",
                        TARGET + i,
                        format!(
                            "{:?}@{} remaining {} -> {:?}@{} remaining {}",
                            p.activity,
                            p.position,
                            p.remaining,
                            q.activity,
                            q.position,
                            q.remaining
                        ),
                    )
                }
                if p.bond != q.bond {
                    self.note(
                        u.minute as u32,
                        "relationship",
                        TARGET + i,
                        format!("{:?} -> {:?}", p.bond, q.bond),
                    )
                }
                if u.completed[i] != v.completed[i] {
                    self.note(
                        u.minute as u32,
                        "completed",
                        TARGET + i,
                        format!("{:?}->{:?}", u.completed[i], v.completed[i]),
                    )
                }
            }
        }
        for i in 0..500 {
            let (r, s) = (&x.residents[i], &y.residents[i]);
            if r != s {
                let tag = if i / 2 == HOME {
                    "resident"
                } else {
                    "other-resident"
                };
                if !self.emitted.contains(tag) {
                    self.note(now, tag, i, format!("{:?} -> {:?}", r, s))
                }
            }
            if r.phase != s.phase && !self.emitted.contains("phase") {
                self.note(now, "phase", i, format!("{:?}->{:?}", r.phase, s.phase))
            }
            if x.road_offset_100um(i) != y.road_offset_100um(i) && !self.emitted.contains("route") {
                self.note(
                    now,
                    "route",
                    i,
                    format!("{:?}->{:?}", x.road_offset_100um(i), y.road_offset_100um(i)),
                )
            }
            if r.denials != s.denials && !self.emitted.contains("denied") {
                self.note(
                    now,
                    "denied",
                    i,
                    format!("job={} {}->{}", r.job, r.denials, s.denials),
                )
            }
            if r.shifts != s.shifts && !self.emitted.contains("paid") {
                self.note(
                    now,
                    "paid",
                    i,
                    format!("job={} {}->{}", r.job, r.shifts, s.shifts),
                )
            }
        }
    }
}

struct Tables {
    days: BufWriter<fs::File>,
    changes: BufWriter<fs::File>,
    events: BufWriter<fs::File>,
}
fn writer(name: &str) -> BufWriter<fs::File> {
    BufWriter::new(fs::File::create_new(name).unwrap())
}
impl Tables {
    fn open() -> Self {
        let mut days = writer("days.tsv");
        let mut changes = writer("people.tsv");
        let mut events = writer("first.tsv");
        let p = "town\tseed\taction\tday";
        writeln!(days,"{p}\ttrips_changed\tnon_target_trips_changed\tduration_changed\thires_changed\twage_gained\twage_lost\thomes_cash_changed\tall_cash_delta\ttalk_before\ttalk_after\tcash_delta\tfood_delta\tbikes_delta\ttrust_a\ttrust_b\twarmth_a\twarmth_b\twages_delta").unwrap();
        write!(changes, "{p}\tresident\thome\tjob").unwrap();
        for time in ["base", "choice"] {
            for name in [
                "leave",
                "arrive",
                "rank",
                "start",
                "openings",
                "hired",
                "paid",
                "wage",
                "return",
                "duration",
                "back_duration",
                "talks",
                "trust",
                "warmth",
                "delay",
                "hunger",
                "meals",
                "fatigue",
            ] {
                write!(changes, "\t{name}_{time}").unwrap()
            }
        }
        writeln!(changes).unwrap();
        writeln!(
            events,
            "town\tseed\taction\tend_minute\tkind\thome_or_person\tdetail"
        )
        .unwrap();
        Tables {
            days,
            changes,
            events,
        }
    }
}
fn experiment(city: &str, seed: u64, db: &mut Tables) -> Result<(), String> {
    let p = fs::read_to_string(format!("/pack/{city}.plan")).unwrap();
    let g = fs::read_to_string(format!("/pack/{city}.streets")).unwrap();
    let mut start = Session::new(&p, &g, seed)?;
    let money = start.world().total_money();
    while start.world().tick < SPLIT {
        start.tick()?
    }
    request(&mut start, Action::Select(HOME))?;
    let opening = start.save();
    fs::write(format!("{city}-{seed}-opening.play"), &opening).unwrap();
    let mut watched = Session::load(&p, &g, &opening)?;
    for t in SPLIT..UNTIL {
        if [27, 30, 36, 45, 72, 80].contains(&t) || t % 67 == 11 {
            request(&mut watched, Action::Select((t as usize * 7 + 17) % 250))?
        }
        start.tick()?;
        watched.tick()?;
        equal_state(&start, &watched, true);
    }
    assert_ne!(watched.save(), start.save());
    for d in 0..7 {
        assert!(start.day(d) == watched.day(d))
    }
    if seed == 20261227 {
        let mut pending = Session::load(&p, &g, &opening)?;
        request(&mut pending, Action::Plan(0, Activity::Breakfast))?;
        assert!(pending.pending(HOME).is_some());
        request(&mut pending, Action::Select(106))?;
        let mut r = restore(&pending, &p, &g)?;
        for _ in 0..9 {
            pending.tick()?;
            r.tick()?;
            equal_state(&pending, &r, false);
        }
        assert!(pending.pending(HOME).is_none());
        println!(
            "{} pending request after restore {:?}",
            city,
            pending.orders()[1].outcome()
        );
    }
    for (name, action) in [
        ("bike", Action::Bike),
        ("together", Action::Priority(Priority::Together)),
        ("breakfast", Action::Priority(Priority::Breakfast)),
    ] {
        let label = format!("{city}\t{seed}\t{name}");
        let mut a = Session::load(&p, &g, &opening)?;
        let mut b = Session::load(&p, &g, &opening)?;
        assert!(a.save() == opening && b.save() == opening);
        let mut first = First::default();
        first.diagnostic(&a, &b);
        assert!(first.emitted.is_empty());
        request(&mut b, action)?;
        first.diagnostic(&a, &b);
        assert_eq!(a.world().residents, b.world().residents);
        assert!(first.rows[0].starts_with("405\torder\t129\tindex=1 tick=27 "));
        if action == Action::Bike {
            assert_eq!(
                b.world().households[HOME].cash,
                a.world().households[HOME].cash - BIKE_PRICE
            );
            assert_eq!(
                first.rows[1],
                "405\thousehold\t129\tbike=false->true cash_delta=-4500 shop_delta=4500"
            )
        } else {
            assert!(first.rows[1].starts_with("405\tpriority\t129\t"));
        }
        for session in [&mut a, &mut b] {
            request(session, Action::Select(106))?
        }
        let mut copy = restore(&b, &p, &g)?;
        let mut count = 1;
        for t in (SPLIT + 1)..=UNTIL {
            for s in [&mut a, &mut b, &mut copy] {
                s.tick()?;
                if t == 80 {
                    request(s, Action::Select(HOME))?
                }
                accounting(s, money)
            }
            equal_state(&b, &copy, false);
            first.tick(&a, &b);
            if [28, 31, 32, 79, 80, 95, 96, 191, 317, UNTIL].contains(&t) {
                copy = restore(&copy, &p, &g)?;
                equal_state(&b, &copy, false);
                count += 1;
            }
            if t % 96 == 0 {
                let d = (t / 96 - 1) as usize;
                let x = a.day(d).unwrap();
                let y = b.day(d).unwrap();
                assert!(x == start.day(d).unwrap());
                assert!(copy.day(d).unwrap() == y);
                assert!(x == &b.without_last_decision(d)?);
                assert!(x == &b.comparison(d)?);
                day_report(&label, d, b.world(), x, y, &mut db.changes, &mut db.days);
            }
        }
        for s in [&a, &b, &copy] {
            s.world().audit()?
        }
        fs::write(format!("{city}-{seed}-{name}-final.play"), b.save()).unwrap();
        if name == "bike" {
            fs::write(format!("{city}-{seed}-control-final.play"), a.save()).unwrap()
        }
        for row in first.rows {
            writeln!(db.events, "{label}\t{row}").unwrap()
        }
        println!("{label}\t{} per-tick comparisons, {count} restores and 7 independent receipt pairs matched",UNTIL-SPLIT);
    }
    Ok(())
}
fn long(city: &str) -> Result<(), String> {
    let p = fs::read_to_string(format!("/pack/{city}.plan")).unwrap();
    let g = fs::read_to_string(format!("/pack/{city}.streets")).unwrap();
    let mut s = Session::new(&p, &g, 448289)?;
    let mut direct = Game::routed(&p, &g, 448289)?;
    direct.enable_routines(Stage::Context)?;
    let mut cache = IndoorCache::default();
    for t in 1..=MAX_TICK {
        s.tick()?;
        direct.tick_with_paths(&mut cache)?;
        assert!(s.world() == direct.world(), "long horizon {t}");
        if [28, 96, 672, 1344, 2016, MAX_TICK].contains(&t) {
            let begin = Instant::now();
            let rebuilt = restore(&s, &p, &g)?;
            let elapsed = begin.elapsed().as_millis();
            assert!(s.game_bytes() == direct.save());
            s.world().audit()?;
            let usage = fs::read_to_string("/proc/self/status").unwrap();
            let rss = usage.lines().find(|x| x.starts_with("VmRSS:")).unwrap();
            println!(
                "{city} {t} {} bytes, checked_restore_ms {elapsed} {rss}",
                s.save().len()
            );
            s = rebuilt;
        }
    }
    let unchanged = s.save();
    assert!(direct.tick().is_err() && s.tick().is_err());
    assert_eq!(unchanged, s.save());
    assert!(s.world() == direct.world());
    Ok(())
}
fn synthetic() -> Result<(), String> {
    for n in [2, 250] {
        let mut a = Game::new(n, 786133)?;
        a.enable_routines(Stage::Context)?;
        let mut b = Game::load(&a.save())?;
        let mut cache = IndoorCache::default();
        for t in 1..=MAX_TICK {
            a.tick_with_paths(&mut cache)?;
            b.tick()?;
            assert!(a == b, "synthetic {n} at {t}");
            if t % 672 == 0 {
                b = Game::load(&b.save())?;
                b.world().audit()?
            }
        }
        println!("{n} generated households cached, uncached and weekly restore through {MAX_TICK} ticks, equal")
    }
    Ok(())
}
fn main() -> Result<(), String> {
    if std::env::args().any(|x| x == "long") {
        synthetic()?;
        for city in ["RustCity", "LongyearCity"] {
            long(city)?
        }
        return Ok(());
    }
    let mut tables = Tables::open();
    for seed in [20261227, 448289, 786133] {
        for city in ["RustCity", "LongyearCity"] {
            experiment(city, seed, &mut tables)?
        }
    }
    Ok(())
}

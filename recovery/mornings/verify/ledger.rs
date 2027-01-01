//! Independent first-day accounting. No window code. Recompute each admission from
//! the people already en route, and each payment from the prior end of shift.
use rustcity::{
    play::{Action::*, Session},
    Activity::Talk,
    Phase, BIKE_PRICE, MEAL_PRICE, WAGE,
};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

fn time(t: Option<u16>) -> String {
    t.map(|m| format!("{:02}:{:02}", m / 60, m % 60))
        .unwrap_or_default()
}

fn arrival(s: &Session) -> Vec<(usize, usize, usize, usize)> {
    let w = s.world();
    let rotation = w.arrival_priority();
    let mut out = Vec::new();
    for (job, place) in w.workplaces.iter().enumerate() {
        let people = w.residents.iter().enumerate().filter(|(_, r)| r.job == job);
        let occupied = people
            .clone()
            .filter(|(_, r)| matches!(r.phase,Phase::Working(n) if n>1))
            .count();
        let remaining = place.capacity.checked_sub(occupied).unwrap();
        let mut waiting = people
            .filter(|(_, r)| r.phase == Phase::Outbound(1))
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        waiting.sort_by_key(|id| (*id < rotation, *id));
        for (i, id) in waiting.into_iter().enumerate() {
            out.push((id, rotation, remaining, i + 1));
        }
    }
    out
}

pub(crate) fn verify(s: &mut Session) -> Result<usize, String> {
    let expected = arrival(s);
    let w = s.world();
    let clock = (w.tick + 1) as u16 * 15;
    let paid = w
        .residents
        .iter()
        .enumerate()
        .filter(|(_, r)| r.phase == Phase::Working(1))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    let before = w.external.payroll;
    s.tick()?;
    let w = s.world();
    let day = s.day(0).unwrap();
    let mut count = 0;
    assert_eq!(before - w.external.payroll, paid.len() as i64 * WAGE);
    for id in paid {
        assert_eq!(day.trips[id].paid, Some(clock));
    }
    for (id, start, places, rank) in expected {
        let t = &day.trips[id];
        assert_eq!((t.start, t.places, t.rank), (start, places, rank));
        assert_eq!(t.arrived, Some(clock));
        assert_eq!(t.won(), rank <= places);
        assert_eq!(
            matches!(w.residents[id].phase, Phase::Working(_)),
            rank <= places
        );
        if rank > 1 {
            count += 1;
        }
    }
    assert_eq!((w.residents.len(), w.households.len()), (500, 250));
    for (i, t) in day.trips.iter().enumerate() {
        let r = &w.residents[i];
        assert_eq!(r.household, i / 2);
        assert_eq!(t.phase, r.phase);
        assert_eq!(t.wage, i64::from(r.shifts) * WAGE);
        assert_eq!(t.meals, r.meals);
        assert_eq!(t.mind, w.routines().unwrap().people[i]);
        assert_eq!(t.hunger, r.hunger);
        assert_eq!(t.fatigue, r.fatigue);
    }
    for (i, h) in day.homes.iter().enumerate() {
        let house = &w.households[i];
        let a = day.trips[2 * i];
        let b = day.trips[2 * i + 1];
        assert_eq!(h.cash, house.cash);
        assert_eq!(h.meal_cost, i64::from(a.meals + b.meals) * MEAL_PRICE);
        assert_eq!(h.bike_cost, if house.bike { BIKE_PRICE } else { 0 });
        assert_eq!(
            h.cash,
            h.opening - h.meal_cost - h.bike_cost + a.wage + b.wage
        );
    }
    Ok(count)
}

fn run(city: &str, action: &str, plan: &str, streets: &str, journals: &Path) -> Result<(), String> {
    let mut s = Session::new(plan, streets, 20261227)?;
    let mut followers = 0;
    for t in 0..84 {
        if t == 27 {
            if action == "talk" {
                for act in [Select(33), Plan(1, Talk), Select(106)] {
                    s.order(s.request(act))?;
                }
            } else {
                s.order(s.request(Select(106)))?;
                if action == "bike" {
                    s.order(s.request(Bike))?;
                }
            }
        }
        if t == 29 && action == "talk" {
            s.order(s.request(Select(33)))?;
        }
        followers += verify(&mut s)?;
    }
    let key = match action {
        "talk" => "33",
        "bike" => "true",
        "walk" => "false",
        _ => return Err("Unsupported choice".into()),
    };
    let source = journals.join(format!("{city}-{key}-84.play"));
    let txt = fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    assert!(txt == s.save());
    let restored = Session::load(plan, streets, &txt)?;
    assert_eq!(restored.day(0), s.day(0));
    assert_eq!(restored.world(), s.world());
    let day = s.day(0).unwrap();
    let other = s.comparison(0)?;
    if action == "walk" {
        assert_eq!(day, &other);
    }
    let file = fs::File::create_new(format!("{city}-{action}.tsv"))
        .map_err(|e| format!("Choose an empty results directory: {e}"))?;
    let mut out = BufWriter::new(file);
    writeln!(out,"resident\thome\tjob\tleave\tarrive\trotation\trank\tvacancies\thired\tpaid_at\twage_ore\tno_order_wage_ore\thome_cash_ore\tno_order_home_cash_ore\thome_food_ore\thome_bikes_ore\ttalk\twarmth\ttrust\tcompany_need\tno_order_warmth\tno_order_trust").unwrap();
    let mut diff = 0;
    for (i, t) in day.trips.iter().enumerate() {
        let h = i / 2;
        let home = &day.homes[h];
        let alt = &other.trips[i];
        if t.wage != alt.wage {
            diff += 1;
        }
        writeln!(out,"{i}\t{h}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        s.world().residents[i].job,time(t.departed),time(t.arrived),t.start,t.rank,t.places,t.won(),time(t.paid),
        t.wage,alt.wage,home.cash,other.homes[h].cash,home.meal_cost,home.bike_cost,time(home.talked),t.mind.bond.warmth,t.mind.bond.trust,t.mind.social_need,alt.mind.bond.warmth,alt.mind.bond.trust).unwrap();
    }
    out.flush().unwrap();
    println!("{city} {action} 84 ticks × 500 residents / 250 budgets. {} hires, {} paid by 21:00, {followers} non-first arrivals in a tie, {diff} wages changed",
    day.trips.iter().filter(|t|t.won()).count(),day.trips.iter().filter(|t|t.paid.is_some()).count());
    Ok(())
}
fn main() -> Result<(), String> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [maps, exact, social] = args.as_slice() else {
        return Err("Run ledger MAPS WORK_JOURNALS SOCIAL_JOURNALS in an empty directory".into());
    };
    for city in ["RustCity", "LongyearCity"] {
        let read = |suffix: &str| {
            let path = Path::new(maps).join(format!("{city}.{suffix}"));
            fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let plan = read("plan")?;
        let streets = read("streets")?;
        for case in ["walk", "bike", "talk"] {
            let source = if case == "talk" { social } else { exact };
            run(city, case, &plan, &streets, Path::new(source))?;
        }
    }
    Ok(())
}

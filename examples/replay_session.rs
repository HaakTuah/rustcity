//! Check a local session against its exact inputs and report one day.
//! Use --sample for an explicit in-memory control. No inputs are discovered
//! automatically. A binary snapshot contains the supplied layout and streets.
#[path = "replay_session/sample.rs"]
mod sample;

use rustcity::{
    play::{Action, Day, Session, MAX_SESSION_BYTES},
    roads::GRAPH_LIMIT,
    Game, Map, MAX_TICK, PLAN_LIMIT, TICKS_PER_DAY,
};
use std::{
    env, fs,
    io::{self, Read, Write},
    process::ExitCode,
};

const USAGE: &str = "Usage: replay_session --sample\n       replay_session PLAN STREETS DAY [NEW.rct] < SAVE\nDay numbers start at 1. Keep all supplied inputs and exported snapshots private.";

fn regular(path: &str, limit: usize) -> Result<String, String> {
    let error = "Supply a regular plan and street file within the size limits.";
    let meta = fs::symlink_metadata(path).map_err(|_| error)?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(error.into());
    }
    read_bounded(fs::File::open(path).map_err(|_| error)?, limit)
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<String, String> {
    let mut text = String::new();
    reader
        .take(limit as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|_| "Supply readable UTF-8 text.")?;
    if text.len() > limit {
        return Err("Input exceeds the size limit.".into());
    }
    Ok(text)
}

fn export(path: &str, bytes: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| "Choose a new file in a writable directory.")?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| "Incomplete output. Check free space and choose a new file.".into())
}

fn synthetic() -> Result<Session, String> {
    let (plan, streets) = sample::track(Map::MappedRustCity);
    let mut play = Session::new(&plan, &streets, sample::SEED)?;
    play.order(play.request(Action::Select(sample::BUYER)))?;
    play.order(play.request(Action::Bike))?;
    for _ in 0..90 {
        play.tick()?;
    }
    println!("Synthetic control, two parallel tracks with one crossbar");
    Session::load(&plan, &streets, &play.save())
}

fn summary(label: &str, day: &Day) {
    let admitted = day.trips.iter().filter(|t| t.won()).count();
    let paid = day.trips.iter().filter(|t| t.paid.is_some()).count();
    let denied = day
        .trips
        .iter()
        .filter(|t| t.arrived.is_some() && !t.won())
        .count();
    let missed = day.trips.iter().filter(|t| t.missed.is_some()).count();
    let talks = day.homes.iter().filter(|h| h.talked.is_some()).count();
    let balance = day.homes.iter().map(|h| h.cash).sum::<i64>();
    let wages = day.trips.iter().map(|t| t.wage).sum::<i64>();
    let costs = day
        .homes
        .iter()
        .map(|h| h.meal_cost + h.bike_cost)
        .sum::<i64>();
    println!(
        "{label} admitted={admitted} paid={paid} denied={denied} missed={missed} \
         talks={talks} wages={wages} costs={costs} balance={balance}"
    );
}

fn at(minute: Option<u16>) -> String {
    minute.map_or_else(|| "-".into(), |m| format!("{:02}:{:02}", m / 60, m % 60))
}

fn row(s: &Session, day: &Day, without: &Day, id: usize) -> Option<String> {
    let r = &s.world().residents[id];
    let h = r.household;
    let (t, b) = (&day.trips[id], &without.trips[id]);
    let (home, base) = (&day.homes[h], &without.homes[h]);
    if h != s.active() && t == b && home == base && day.morning(h) == without.morning(h) {
        return None;
    }
    Some(format!(
        "resident={id} household={h} job={} departed={} arrived={} rotation={} \
         rank={} places={} admitted={} paid={} wage={}/{} meetings={}/{} \
         balance={}/{} home_bike={}/{} home_food={}/{}",
        r.job,
        at(t.departed),
        at(t.arrived),
        t.start,
        t.rank,
        t.places,
        t.won(),
        at(t.paid),
        t.wage,
        b.wage,
        t.mind.bond.meetings,
        b.mind.bond.meetings,
        home.cash,
        base.cash,
        home.bike_cost,
        base.bike_cost,
        home.meal_cost,
        base.meal_cost
    ))
}

fn report(s: &Session, d: usize) -> Result<Vec<u8>, String> {
    let day = s.day(d).ok_or("Choose a day already played.")?;
    let without = s.comparison(d)?;
    let bytes = s.game_bytes();
    let game = Game::load(&bytes)?;
    if game.world() != s.world() || game.active() != s.active() || game.save() != bytes {
        return Err("Direct reload differed from the replay.".into());
    }
    let w = game.world();
    let check = u64::from_le_bytes(*bytes.last_chunk().unwrap());
    println!(
        "seed={} tick={} active={} orders={} game_bytes={} \
         game_checksum={check:016x} direct_reload=equal",
        w.seed,
        w.tick,
        game.active(),
        s.orders().len(),
        bytes.len()
    );
    println!(
        "day={} through_tick={} money=cents pairs=played/no_orders",
        d + 1,
        w.tick.min((d as u32 + 1) * TICKS_PER_DAY)
    );
    summary("played", day);
    summary("no_orders", &without);
    let h = s.active();
    let gaps = s.absences_on(h, d);
    for event in day.morning(h) {
        println!(
            "morning={} household={h} resident={} priority={:?} away={} event={:?}",
            at(Some(event.minute % 1440)),
            event.resident,
            event.priority,
            gaps.iter().any(|&a| event.during(a)),
            event.event
        );
    }
    for id in 0..day.trips.len() {
        if let Some(line) = row(s, day, &without, id) {
            println!("{line}");
        }
    }
    println!(
        "total through_tick={} shifts={} denied={} missed={} meals={} meetings={} balances={} \
         shop={} payroll={} conserved={}",
        w.tick,
        w.residents.iter().map(|r| r.shifts).sum::<u32>(),
        w.residents.iter().map(|r| r.denials).sum::<u32>(),
        w.residents.iter().map(|r| r.missed).sum::<u32>(),
        w.residents.iter().map(|r| r.meals).sum::<u32>(),
        w.routines().unwrap().counts.meetings,
        w.households.iter().map(|h| h.cash).sum::<i64>(),
        w.external.shop,
        w.external.payroll,
        w.total_money()
    );
    Ok(bytes)
}

fn dispatch(args: &[&str], input: impl Read) -> Result<(), String> {
    match args {
        ["--help"] => println!("{USAGE}"),
        ["--sample"] => {
            report(&synthetic()?, 0)?;
        }
        [plan, streets, day] | [plan, streets, day, _] => {
            let n = day
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=MAX_TICK / TICKS_PER_DAY).contains(n) && n.to_string() == *day)
                .ok_or(USAGE)?;
            let s = Session::load(
                &regular(plan, PLAN_LIMIT)?,
                &regular(streets, GRAPH_LIMIT)?,
                &read_bounded(input, MAX_SESSION_BYTES)?,
            )?;
            let bytes = report(&s, (n - 1) as usize)?;
            if let Some(output) = args.get(3) {
                export(output, &bytes)?;
                println!("snapshot tick={} bytes={}", s.world().tick, bytes.len());
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(5).collect();
    let args: Option<Vec<_>> = args.iter().map(|s| s.to_str()).collect();
    match args
        .ok_or_else(|| USAGE.to_string())
        .and_then(|a| dispatch(&a, io::stdin().lock()))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn immediate_switch_keeps_the_buyers_receipt() -> Result<(), String> {
        let (plan, streets) = sample::track(Map::MappedRustCity);
        let mut s = Session::new(&plan, &streets, sample::SEED)?;
        for action in [Action::Select(7), Action::Bike, Action::Select(8)] {
            s.order(s.request(action))?;
        }
        let day = s.day(0).unwrap();
        let base = s.comparison(0)?;
        assert_eq!(day.trips, base.trips);
        for id in [14, 15] {
            let text = row(&s, day, &base, id).unwrap();
            assert!(text.contains("household=7 "));
            assert!(text.contains(&format!("home_bike={}/0 ", rustcity::BIKE_PRICE)));
        }
        assert!(row(&s, day, &base, 18).is_none());
        Ok(())
    }

    #[test]
    fn sample_is_explicit_and_reads_no_input() {
        assert!(dispatch(&[], io::empty()).is_err());
        assert!(dispatch(&["--sample", "extra"], io::empty()).is_err());
        dispatch(&["--sample"], &[0xff][..]).unwrap();
        assert_eq!(read_bounded(&b"yes"[..], 3).unwrap(), "yes");
        assert!(read_bounded(&b"long"[..], 3).is_err());
        assert!(read_bounded(&[0xff][..], 3).is_err());
    }

    #[test]
    fn replay_requires_exact_inputs_and_never_overwrites() {
        let dir = env::temp_dir().join(format!("replay-session-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let name = |file| dir.join(file).to_str().unwrap().to_owned();
        let plan = name("plan");
        let streets = name("streets");
        let output = name("snapshot");
        let run =
            |day: &str, save: &str| dispatch(&[&plan, &streets, day, &output], save.as_bytes());
        for map in [Map::MappedRustCity, Map::MappedLongyearCity] {
            let (p, g) = sample::track(map);
            let mut s = Session::new(&p, &g, sample::SEED).unwrap();
            s.order(s.request(Action::Select(17))).unwrap();
            s.tick().unwrap();
            let text = s.save();
            fs::write(&plan, &p).unwrap();
            fs::write(&streets, g.trim_end()).unwrap();
            assert!(run("1", &text).is_err());
            fs::write(&streets, g).unwrap();
            assert!(run("1", "broken").is_err());
            for invalid in ["0", "01", "2", "29", "", "-1", "4294967296"] {
                assert!(run(invalid, &text).is_err());
            }
            assert!(!std::path::Path::new(&output).exists());
            let expected = s.game_bytes();
            run("1", &text).unwrap();
            s.tick().unwrap();
            assert!(run("1", &s.save()).is_err());
            assert!(fs::read(&output).unwrap() == expected);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(
                    fs::metadata(&output).unwrap().permissions().mode() & 0o077,
                    0
                );
                let alias = name("link");
                std::os::unix::fs::symlink(&plan, &alias).unwrap();
                assert!(regular(&alias, PLAN_LIMIT).is_err());
                assert!(export(&alias, b"no").is_err());
                fs::remove_file(alias).unwrap();
            }
            assert!(regular(&plan, p.len() - 1).is_err());
            fs::remove_file(&output).unwrap();
        }
        fs::remove_file(&plan).unwrap();
        fs::remove_file(&streets).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

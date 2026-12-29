//! Offline replay of the same orders accepted by the single-file browser game.
use rustcity::Map;
use rustcity_live::{Week, DEFAULT_SEED};
use std::env;

const HELP: &str = "rustcity-live [island|valley] [seed] [home] [orders...]
  +n             advance n quarters, stopping at 21:00
  bikes          buy the plan for this home
  rush-a rush-b  prioritise the first or second person's departure
  talk           ask for a shared conversation
  cook-a cook-b  ask for breakfast
  wash-a wash-b  ask for a shower
  cancel         cancel the pending request
  evening sleep  skip to 21:00, then continue to the next morning
  day            finish today without further orders
  week           finish the week without further orders
  op.n           one numeric order from a browser save, e.g. 4.0
  --view 080     look up the outcomes of a different home after play
  --json         emit the same display model as the browser
  --world        emit the canonical Rust save as a JSON array of bytes
With no arguments, show the opening. Use play/replay.py to read a saved JSON week.";

fn order(w: &mut Week, input: &str) -> Result<(), String> {
    let pair = match input {
        "day" | "week" => {
            if w.done() {
                return Err("The week is over.".into());
            }
            loop {
                if !w.at_night() {
                    w.apply(1, 84)?;
                }
                w.apply(2, 0)?;
                if w.done() || input == "day" {
                    return Ok(());
                }
            }
        }
        "bikes" => (3, 0),
        "rush-a" => (4, 0),
        "rush-b" => (4, 1),
        "talk" => (5, 0),
        "cook-a" => (6, 0),
        "cook-b" => (6, 1),
        "wash-a" => (7, 0),
        "wash-b" => (7, 1),
        "cancel" => (8, 0),
        "evening" => (1, 84),
        "sleep" => (2, 0),
        _ if input.starts_with('+') => (1, input[1..].parse().map_err(|_| "Invalid step.")?),
        _ => {
            let (op, value) = input.split_once('.').ok_or("Unknown move.")?;
            let op = op.parse().map_err(|_| "Unknown order.")?;
            if !(1..=8).contains(&op) {
                return Err("Order out of range.".into());
            }
            (op, value.parse().map_err(|_| "Unknown value.")?)
        }
    };
    w.apply(pair.0, pair.1)
}

fn clock(t: u16) -> String {
    if t == 0 {
        "--:--".into()
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
fn money(n: i64) -> String {
    format!(
        "{}{}.{:02}",
        if n < 0 { "-" } else { "" },
        n.abs() / 100,
        n.abs() % 100
    )
}
fn show(w: &Week) {
    let h = w.view;
    println!(
        "Town {:?} · seed {} · playing {:03} · viewing {:03}",
        w.game.world().map,
        w.game.world().seed,
        w.home,
        h
    );
    println!("Day  Who  Site  Due    Left   There  Status    Paid   Order  Free   Home kr  Alone kr  Talk");
    for (d, day) in w.days.iter().enumerate() {
        for id in [h * 2, h * 2 + 1] {
            let t = day.trips[id];
            let (start, places) = if t.arrived == 0 {
                ("---".into(), "--".into())
            } else {
                (format!("{:03}", t.start), format!("{:02}", t.places))
            };
            let status = [
                "waiting",
                "travelling",
                "working",
                "denied",
                "paid",
                "missed",
            ][t.phase as usize];
            println!(" {:2}  {id:03}  {:03}   {}  {}  {}  {status:10} {}   {start}    {places}    {:>7}   {:>7}   {}",
                d+1,w.game.world().residents[id].job,clock(t.due),clock(t.departed),clock(t.arrived),
                clock(t.paid),money(day.closing[h]),money(day.base_cash[h]),clock(day.talked[h]));
            if t.won() != day.base[id].won() {
                let job = w.game.world().residents[id].job;
                for (i, p) in w.game.world().residents.iter().enumerate() {
                    if p.job == job
                        && day.trips[i].won() != day.base[i].won()
                        && day.trips[i].won() != t.won()
                    {
                        let (lost, gained) = if t.won() { (i, id) } else { (id, i) };
                        println!("     Site {job:03} · {lost:03} (home {:03}) lost the shift gained by {gained:03} (home {:03})",lost/2,gained/2);
                    }
                }
            }
        }
    }
    let (cash, talks) = w.progress();
    println!(
        "Home {:03} · {} kr · {} talks · tick {} · world {}",
        w.home,
        money(cash),
        talks,
        w.now(),
        w.fingerprint()
    );
    if let Some((reserve, needed)) = w.goal() {
        let state = if w.won() {
            "reached"
        } else if w.done() {
            "missed"
        } else {
            "in progress"
        };
        println!("Goal {} kr and {needed} talks · {state}", money(reserve));
    }
}
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1).peekable();
    if matches!(args.peek().map(String::as_str), Some("-h" | "--help")) {
        println!("{HELP}");
        return Ok(());
    }
    let map = match args
        .next_if(|s| matches!(s.as_str(), "island" | "valley"))
        .as_deref()
    {
        None | Some("island") => Map::RustCity,
        Some("valley") => Map::LongyearCity,
        _ => return Err("Choose island or valley.".into()),
    };
    let seed = args
        .next_if(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .map(|n| n.parse())
        .transpose()
        .map_err(|_| "Invalid seed.")?
        .unwrap_or(DEFAULT_SEED);
    let home = args
        .next_if(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .map(|n| n.parse())
        .transpose()
        .map_err(|_| "Invalid home.")?
        .unwrap_or(130);
    let mut w = Week::new(map, seed, home)?;
    let mut output = "table";
    let mut view = None;
    while let Some(s) = args.next() {
        match s.as_str() {
            "--json" => output = "json",
            "--world" => output = "world",
            "--view" => {
                view = Some(
                    args.next()
                        .ok_or("Missing home.")?
                        .parse()
                        .map_err(|_| "Invalid home.")?,
                )
            }
            _ => order(&mut w, &s).map_err(|why| format!("Day {}, {s}. {why}", w.day() + 1))?,
        }
    }
    if let Some(id) = view {
        w.apply(9, id)?;
    }
    w.game.world().audit()?;
    w.control.world().audit()?;
    match output {
        "json" => println!("{}", w.snapshot()),
        "world" => println!("{:?}", w.game.save()),
        _ => show(&w),
    }
    Ok(())
}
fn main() {
    if let Err(err) = run() {
        eprintln!("{err}\nUse --help for the command list.");
        std::process::exit(2);
    }
}

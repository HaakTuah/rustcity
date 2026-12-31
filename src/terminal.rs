//! Line-oriented controls. The model never reads input, draws, or advances on wall time.
use crate::slots;
use rustcity::*;
use std::io::{self, BufRead, IsTerminal, Read, Write};

const HELP: &str = "select N  visit household N       step N  advance N quarter-hours
bike      buy the family plan    town    see jobs and money
save N    new slot 0-9           load N  replace this session from a slot
routine [full]  controls only, before step 1
ontime N  prioritise departure for member 0 or 1
show      inspect this home      help    repeat controls     quit  exit";
fn rules() -> String {
    format!(
        "Only step advances time. Each person tries for one shift a day.\n\
        A full workplace sends them home unpaid. A full shift pays {WAGE} cents.\n\
        At home, hunger of 60 triggers a {MEAL_PRICE}-cent meal if affordable.\n\
        Hunger of 95 or fatigue of 90 can keep someone home.\n\
        A bike plan costs {BIKE_PRICE} cents once and affects future legs only.\n\
        Trips round up to 15 minutes. An earlier arrival can win a job.\n\
        With routines, the morning meal requires completing breakfast. A late resident can miss a shift."
    )
}
const LIMIT: usize = 96;

fn clock(quarter: u32) -> String {
    format!("{:02}:{:02}", quarter / 4, (quarter % 4) * 15)
}

// A routed world is validated as a whole. Every resident has a route or none do.
fn mapped_play(w: &World) -> bool {
    w.road_trip(0).is_some() && w.routines().is_some_and(|r| r.stage == Stage::Context)
}

fn show(game: &Game, out: &mut impl Write) -> io::Result<()> {
    let w = game.world();
    let id = game.active();
    let h = &w.households[id];
    let time = if w.tick == MAX_TICK {
        "end of day 28".to_string()
    } else {
        format!(
            "day {} {}",
            1 + w.tick / TICKS_PER_DAY,
            clock(w.tick % TICKS_PER_DAY)
        )
    };
    writeln!(
        out,
        "\n{:?} | {time} | tick {} | household {id} (IDs 0 to {}) | {}",
        w.map,
        w.tick,
        w.households.len() - 1,
        h.home.id
    )?;
    if w.map.mapped_name().is_some() {
        let mode = if mapped_play(w) {
            "Street routes | full household routines"
        } else if w.road_trip(0).is_none() {
            "Experiment | grid distances | no street routes"
        } else if w.routines().is_none() {
            "Experiment | street routes | routines off"
        } else {
            "Experiment | street routes | limited routines"
        };
        writeln!(out, "{mode}")?;
    }
    let plan = if h.bike {
        "bike active".to_owned()
    } else if w.tick == MAX_TICK {
        "experiment complete".to_owned()
    } else if h.cash < BIKE_PRICE {
        format!(
            "bike costs {} cents more than available",
            BIKE_PRICE - h.cash
        )
    } else {
        format!(
            "bike costs {BIKE_PRICE}, leaving {} cents",
            h.cash - BIKE_PRICE
        )
    };
    writeln!(out, "Budget {} cents | {plan}", h.cash)?;
    if !h.bike && w.tick < MAX_TICK {
        let minutes: u32 = w.residents[2 * id..2 * id + 2]
            .iter()
            .map(|r| u32::from(r.walk_ticks - r.commute(true)) * 30)
            .sum();
        if minutes == 0 {
            writeln!(
                out,
                "Both routes take 15 minutes. A plan saves no time here."
            )?;
        } else {
            writeln!(
                out,
                "The plan saves {minutes} minutes across two full round trips."
            )?;
        }
    }
    if let Some(life) = w.routines() {
        if mapped_play(w) {
            writeln!(
                out,
                "Household priority {:?} | each member decides | priority own|talk|breakfast",
                life.priority(id).unwrap()
            )?;
        }
        writeln!(
            out,
            "Morning {:?} | shared shower and stove | chats need both members",
            life.stage
        )?;
    }
    for i in 2 * id..2 * id + 2 {
        let r = &w.residents[i];
        let job = &w.workplaces[r.job];
        let busy = w
            .residents
            .iter()
            .filter(|p| p.job == r.job && matches!(p.phase, Phase::Working(_)))
            .count();
        let status = match r.phase {
            Phase::Home if w.tick % TICKS_PER_DAY < w.departure(i) && w.tick < MAX_TICK => {
                format!("home, planned departure {}", clock(w.departure(i)))
            }
            Phase::Home => "home".to_owned(),
            Phase::Outbound(n) => format!("to work, {} min left", u32::from(n) * 15),
            Phase::Working(n) => format!("working, {} min left", u32::from(n) * 15),
            Phase::Inbound(n) => format!("to home, {} min left", u32::from(n) * 15),
        };
        writeln!(
            out,
            "  Person {i}  {status}\n    {} ({busy}/{} busy) | next leg {} min",
            job.id,
            job.capacity,
            u32::from(r.commute(h.bike)) * 15
        )?;
        if let Some(life) = w.routines() {
            let mind = life.people[i];
            let contact = mind.bond;
            writeln!(out,"    Member {} | {:?} ({} min) | wash need {} | social need {} | showers {} | breakfasts {}",
                i%2,mind.activity,mind.remaining,mind.hygiene_need,mind.social_need,mind.showers,mind.breakfasts)?;
            writeln!(out,"    To {} | warmth {} | trust {} | meetings {} | last minute {} | late starts {}{}",
                i^1,contact.warmth,contact.trust,contact.meetings,contact.last_minute,mind.delays,
                if mind.priority{" | leave on time"}else{""})?;
        }
        if let (Some(route), Some([x, z])) = (w.road_trip(i), w.road_position_100um(i)) {
            let units = f64::from(PER_METRE);
            writeln!(
                out,
                "    Road route {:.1} m incl. access | east {:.1} m, south {:.1} m",
                route.distance_100um as f64 / units,
                f64::from(x) / units,
                f64::from(z) / units
            )?;
        }
        writeln!(
            out,
            "    Hunger {}  fatigue {}  meals {}  travel {} min\n    Shifts paid {}  denied {}  missed {}",
            r.hunger,
            r.fatigue,
            r.meals,
            r.travel_ticks * 15,
            r.shifts,
            r.denials,
            r.missed
        )?;
    }
    Ok(())
}

fn town(w: &World) -> String {
    let slots: usize = w.workplaces.iter().map(|j| j.capacity).sum();
    let working = w
        .residents
        .iter()
        .filter(|r| matches!(r.phase, Phase::Working(_)))
        .count();
    let travelling = w
        .residents
        .iter()
        .filter(|r| matches!(r.phase, Phase::Outbound(_) | Phase::Inbound(_)))
        .count();
    let homes: i64 = w.households.iter().map(|h| h.cash).sum();
    format!("{} residents in {} households | {travelling} travelling | {working}/{slots} working\nHouseholds {homes} + payroll {} + shop {} = {} cents",
        w.residents.len(),w.households.len(),w.external.payroll,w.external.shop,w.total_money())
}

fn number(value: &str) -> Result<u32, String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Use a nonnegative whole number.".into());
    }
    value.parse().map_err(|_| "Enter a smaller number.".into())
}

#[derive(Debug, PartialEq)]
enum Action {
    Show,
    Message(String),
    Quit,
}

fn execute(game: &mut Game, line: &str) -> Result<Action, String> {
    if line.len() > LIMIT {
        return Err("Shorten the command to 96 bytes.".into());
    }
    let words: Vec<_> = line.split_ascii_whitespace().collect();
    match words.as_slice() {
        ["select", id] => game.select(number(id)? as usize)?,
        ["bike"] => game.buy_bike()?,
        ["routine"] => game.enable_routines(Stage::Social)?,
        ["routine", "full"] => game.enable_routines(Stage::Context)?,
        ["ontime", member] => game.on_time(number(member)? as usize)?,
        ["priority", aim] if mapped_play(game.world()) => game.set_priority(match *aim {
            "own" => Priority::Personal,
            "talk" => Priority::Together,
            "breakfast" => Priority::Breakfast,
            _ => return Err("Choose own, talk or breakfast.".into()),
        })?,

        ["step", n] => {
            let ticks = number(n)?;
            if ticks == 0 || ticks > MAX_TICK - game.world().tick {
                return Err("Advance by at least one step, within the 28-day experiment.".into());
            }
            for _ in 0..ticks {
                game.tick()?;
            }
        }
        ["save", slot] => {
            slots::save(game, slot)?;
            return Ok(Action::Message(format!(
                "Saved tick {} to rustcity-{slot}.rct.",
                game.world().tick
            )));
        }
        ["load", slot] => {
            let saved = slots::load(slot)?;
            if mapped_play(game.world()) && !mapped_play(saved.world()) {
                return Err(format!(
                    "Mapped play requires street routes and full routines. Open this control separately with rustcity resume {slot}."
                ));
            }
            *game = saved;
        }
        ["help"] => return Ok(Action::Message(format!("{}\n{HELP}", rules()))),
        ["town"] => return Ok(Action::Message(town(game.world()))),
        ["show"] => (),
        ["quit"] => return Ok(Action::Quit),
        _ => return Err("Use help to see the available commands.".into()),
    }
    Ok(Action::Show)
}

fn session(
    mut game: Game,
    mut input: impl BufRead,
    mut out: impl Write,
    prompt: bool,
) -> io::Result<()> {
    writeln!(out, "{}\n{HELP}", rules())?;
    show(&game, &mut out)?;
    let mut line = Vec::new();
    loop {
        if prompt {
            write!(out, "> ")?;
        }
        out.flush()?;
        line.clear();
        if input
            .by_ref()
            .take((LIMIT + 2) as u64)
            .read_until(b'\n', &mut line)?
            == 0
        {
            break;
        }
        // Stop before a long line can be interpreted as another command.
        if line.last() == Some(&b'\n') {
            line.pop();
        }
        if line.len() > LIMIT {
            writeln!(out, "Stopped. A command exceeded 96 bytes.")?;
            break;
        }
        let result = std::str::from_utf8(&line)
            .map_err(|_| "Use text commands.".to_owned())
            .and_then(|text| execute(&mut game, text));
        match result {
            Ok(Action::Show) => show(&game, &mut out)?,
            Ok(Action::Quit) => break,
            Ok(Action::Message(message)) => writeln!(out, "{message}")?,
            Err(reason) => writeln!(out, "Refused. {reason}")?,
        }
    }
    Ok(())
}

pub fn play(game: Game) -> Result<(), String> {
    let input = io::stdin();
    session(game, input.lock(), io::stdout().lock(), input.is_terminal())
        .map_err(|_| "Terminal unavailable. Check input and output.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hostile_commands_refuse_without_mutating_the_world() {
        let mut game = Game::new(2, 43).unwrap();
        let before = game.clone();
        for bad in [
            "",
            "<script>",
            "select -1",
            "select 2",
            "step 0",
            "step 2689",
            "step 3.0",
            "save ../a",
            "load ../0",
            "save 00",
            "load 10",
            "bike now",
            "step 1\0",
            &"a".repeat(LIMIT + 1),
        ] {
            assert!(execute(&mut game, bad).is_err());
            assert_eq!(game, before);
        }
    }

    #[test]
    fn a_long_line_never_becomes_a_second_command() {
        let mut out = Vec::new();
        let input = format!("{}bike\nstep 1\n", " ".repeat(LIMIT + 2));
        session(Game::new(2, 0).unwrap(), input.as_bytes(), &mut out, false).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("Stopped."));
        assert!(!text.contains("bike active") && !text.contains("tick 1 |"));
    }

    #[test]
    fn trip_previews_give_the_actual_departure_and_warn_about_the_minimum() {
        let mut game = Game::town(Map::LongyearCity, 250, crate::experiment::SEED).unwrap();
        game.select(1).unwrap();
        let view = |g: &Game| {
            let mut bytes = Vec::new();
            show(g, &mut bytes).unwrap();
            String::from_utf8(bytes).unwrap()
        };
        let preview = view(&game);
        assert!(preview.contains("planned departure 07:00"));
        assert!(preview.contains("saves 120 minutes"));
        for _ in 0..28 {
            game.tick().unwrap();
        }
        let departed = view(&game);
        assert!(departed.contains("day 1 07:00"));
        assert!(departed.contains("Person 2  to work, 75 min left"));
        game.select(249).unwrap();
        assert!(view(&game).contains("saves no time here"));
    }
}

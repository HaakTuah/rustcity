#![forbid(unsafe_code)]
mod experiment;
mod slots;
mod survey;
mod terminal;

use rustcity::{roads::GRAPH_LIMIT, Game, Map, Stage, PLAN_LIMIT};
use std::process::ExitCode;

const USAGE: &str = "Run rustcity small | week | control | survey | broken | play [small|rustcity|longyearcity] | resume SLOT
Mapped game with full routines from midnight   play-mapped PLAN GRAPH
Street paths                                   export-routes PLAN GRAPH
Original experiments                           mapped PLAN [GRAPH] | play-control PLAN [GRAPH]
The experiments use grid distances when you omit GRAPH. Keep settlement files and saves outside Git.";

fn dispatch() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<_> = args
        .iter()
        .map(|s| s.to_str().ok_or(USAGE))
        .collect::<Result<_, _>>()?;
    match args.as_slice() {
        [] | ["small"] => experiment::verify(Map::Fixture, 2, 2, experiment::SEED),
        [mode @ ("week" | "control")] => {
            let seed = if *mode == "control" {
                2
            } else {
                experiment::SEED
            };
            experiment::verify(Map::RustCity, 250, 7, seed)?;
            experiment::verify(Map::LongyearCity, 250, 7, seed)
        }
        ["play-mapped", _] => Err(
            "Missing street graph. Use play-mapped PLAN GRAPH with both files from the same town."
                .into(),
        ),
        [mode @ ("mapped" | "play-control"), file] => {
            let plan = read_bounded(file, PLAN_LIMIT)?;
            if *mode == "mapped" {
                experiment::verify_mapped(&plan)
            } else {
                terminal::play(Game::mapped(&plan, experiment::SEED)?)
            }
        }
        [mode @ ("mapped" | "play-mapped" | "play-control" | "export-routes"), file, graph] => {
            let plan = read_bounded(file, PLAN_LIMIT)?;
            let streets = read_bounded(graph, GRAPH_LIMIT)?;
            let mut game = Game::routed(&plan, &streets, experiment::SEED)?;
            match *mode {
                "mapped" => experiment::verify_roads(game),
                "export-routes" => export_routes(&game),
                "play-mapped" => {
                    game.enable_routines(Stage::Context)?;
                    terminal::play(game)
                }
                _ => terminal::play(game),
            }
        }
        ["survey"] => survey::run(),
        ["broken"] => experiment::broken(),
        ["play"] | ["play", "small"] => {
            terminal::play(Game::town(Map::Fixture, 2, experiment::SEED)?)
        }
        ["play", "rustcity"] => terminal::play(Game::new(250, experiment::SEED)?),
        ["play", "longyearcity"] => {
            terminal::play(Game::town(Map::LongyearCity, 250, experiment::SEED)?)
        }
        ["resume", slot] => terminal::play(slots::load(slot)?),
        ["--help"] | ["-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    match dispatch() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("FAIL {reason}");
            ExitCode::FAILURE
        }
    }
}

fn read_bounded(file: &str, limit: usize) -> Result<String, String> {
    use std::fs;
    use std::io::Read;
    let invalid = "Use a bounded, regular plan or street file from the adapter.";
    let path = std::path::Path::new(file);
    let meta = fs::symlink_metadata(path).map_err(|_| invalid)?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(invalid.into());
    }
    let mut out = String::new();
    fs::File::open(path)
        .and_then(|f| f.take((limit + 1) as u64).read_to_string(&mut out))
        .map_err(|_| invalid)?;
    Ok(out)
}

// One TSV row per resident. Coordinates are local east,south in 0.1 mm.
fn export_routes(game: &Game) -> Result<(), String> {
    use std::io::Write;
    let w = game.world();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let failed = |_: std::io::Error| "Could not write route export.";
    for id in 0..w.residents.len() {
        let r = w.road_trip(id).ok_or("No street route.")?;
        write!(
            out,
            "{id}\t{}\t{}\t{}",
            r.distance_100um,
            r.street_100um,
            r.walk_ticks()
        )
        .map_err(failed)?;
        for [x, z] in &r.points {
            write!(out, "\t{x},{z}").map_err(failed)?;
        }
        writeln!(out).map_err(failed)?;
    }
    out.flush()
        .map_err(|_| "Could not finish route export.".into())
}

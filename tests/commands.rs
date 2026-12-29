//! Reproduce the saved evidence and verify that a new process can continue an on-disk town.
use rustcity::{Game, Map, Phase};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};
#[path = "../examples/replay_session/sample.rs"]
mod sample;

const BINARY: &str = env!("CARGO_BIN_EXE_rustcity");

#[test]
fn saved_observations_reproduce_including_the_expected_failure() {
    for (mode, expected) in [
        ("small", include_str!("../evidence/small.txt")),
        ("week", include_str!("../evidence/week.txt")),
        ("control", include_str!("../evidence/control.txt")),
    ] {
        let result = Command::new(BINARY).arg(mode).output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8(result.stdout).unwrap(),
            expected.replace("\r\n", "\n")
        );
    }
    let result = Command::new(BINARY).arg("broken").output().unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        result.stderr,
        b"FAIL Household 1 budget mismatch at tick 40.\n"
    );
}

fn command(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(BINARY)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if !input.is_empty() {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

fn play(dir: &Path, args: &[&str], input: &str) -> String {
    let result = command(dir, args, input);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn mapped_terminal_needs_streets_and_starts_the_same_day_as_the_client() -> Result<(), String> {
    use rustcity::play::{Action, Session};
    let dir = Path::new(BINARY)
        .parent()
        .unwrap()
        .join(format!("mapped-play-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let slot = |i| dir.join(format!("rustcity-{i}.rct"));
    let (plan, graph) = sample::track(Map::MappedRustCity);
    fs::write(dir.join("homes"), &plan).unwrap();
    fs::write(dir.join("streets"), &graph).unwrap();
    let (other_plan, other_graph) = sample::track(Map::MappedLongyearCity);
    fs::write(dir.join("wrong"), &other_graph).unwrap();
    let missing = command(&dir, &["play-mapped", "homes"], "");
    assert!(!missing.status.success());
    assert!(String::from_utf8(missing.stderr)
        .unwrap()
        .contains("Missing street graph"));
    let wrong = command(&dir, &["play-mapped", "homes", "wrong"], "");
    assert!(!wrong.status.success() && wrong.stdout.is_empty());

    let grid = play(&dir, &["play-control", "homes"], "save 0\n");
    assert!(grid.contains("grid distances"));
    let roads = play(
        &dir,
        &["play-control", "homes", "streets"],
        "save 1\nroutine\nsave 7\n",
    );
    assert!(roads.contains("street routes | routines off"));
    assert!(roads.contains("street routes | limited routines"));
    assert!(roads.contains("Morning Social"));
    let seed = 20261227;
    assert_eq!(
        fs::read(slot(0)).unwrap(),
        Game::mapped(&plan, seed)?.save()
    );
    assert_eq!(
        fs::read(slot(1)).unwrap(),
        Game::routed(&plan, &graph, seed)?.save()
    );
    let mut control = Game::mapped(&plan, sample::SEED)?;
    control.enable_routines(rustcity::Stage::Context)?;
    fs::write(slot(2), control.save()).unwrap();
    let other = play(&dir, &["resume", "2"], "quit\n");
    assert!(other.contains("grid distances") && other.contains("Morning Context"));

    let buyer = sample::BUYER;
    let opening = play(
        &dir, &["play-mapped", "homes", "streets"],
        &format!("save 3\nstep 27\nselect {buyer}\nbike\nload 0\nload 1\nload 2\nload 7\nsave 4\nstep 6\nsave 5\n"),
    );
    assert!(opening.contains("Street routes | full household routines"));
    assert_eq!(opening.matches("Refused. Mapped play requires").count(), 4);
    let mut session = Session::new(&plan, &graph, seed)?;
    assert_eq!(fs::read(slot(3)).unwrap(), session.game_bytes());
    for _ in 0..27 {
        session.tick()?;
    }
    session.order(session.request(Action::Select(buyer)))?;
    session.order(session.request(Action::Bike))?;
    assert_eq!(fs::read(slot(4)).unwrap(), session.game_bytes());
    for _ in 0..6 {
        session.tick()?;
    }
    assert_eq!(fs::read(slot(5)).unwrap(), session.game_bytes());
    let loaded = play(&dir, &["resume", "5"], "load 4\nstep 6\nsave 6\n");
    assert!(!loaded.contains("Refused"));
    assert_eq!(fs::read(slot(6)).unwrap(), session.game_bytes());
    // The explicit load command may replace the entire town.
    let other = Session::new(&other_plan, &other_graph, seed)?;
    fs::write(slot(8), other.game_bytes()).unwrap();
    let changed = play(&dir, &["resume", "5"], "load 8\nsave 9\n");
    assert!(!changed.contains("Refused") && changed.contains("MappedLongyearCity"));
    assert_eq!(fs::read(slot(9)).unwrap(), other.game_bytes());
    for i in 0..=9 {
        fs::remove_file(slot(i)).unwrap();
    }
    for input in ["homes", "streets", "wrong"] {
        fs::remove_file(dir.join(input)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
    Ok(())
}

#[test]
fn fresh_process_resumes_in_transit_and_at_work_and_refuses_overwrite() {
    let dir = Path::new(BINARY)
        .parent()
        .unwrap()
        .join(format!("slot-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = |i| dir.join(format!("rustcity-{i}.rct"));
    let initial=play(&dir,&["play","longyearcity"],
        "step 12\nselect 1\nbike\nselect 249\nstep 16\nsave 0\nstep 19\nselect 1\nsave 1\nstep 625\nsave 2\nquit\n");
    assert!(!initial.contains("Refused"));
    let trip = Game::load(&fs::read(path(0)).unwrap()).unwrap();
    assert_eq!((trip.active(), trip.world().tick), (249, 28));
    assert_eq!(trip.world().residents[2].phase, Phase::Outbound(3));
    let shift = Game::load(&fs::read(path(1)).unwrap()).unwrap();
    assert_eq!((shift.active(), shift.world().tick), (1, 47));
    assert_eq!(shift.world().residents[2].phase, Phase::Working(16));
    let end = fs::read(path(2)).unwrap();
    let town = Game::load(&end).unwrap();
    assert_eq!(town.world().map, Map::LongyearCity);
    assert_eq!(town.world().tick, 672);
    assert_eq!(town.world().households[1].cash, 78187);
    assert!(town.world().households[1].bike);
    let from_trip = play(
        &dir,
        &["resume", "0"],
        "save 2\nselect 1\nstep 644\nsave 3\nquit\n",
    );
    assert!(from_trip.contains("Refused") && from_trip.contains("household 249 "));
    let from_shift = play(&dir, &["resume", "1"], "step 625\nsave 4\nquit\n");
    assert!(!from_shift.contains("Refused"));
    for i in 2..=4 {
        assert_eq!(fs::read(path(i)).unwrap(), end);
    }
    fs::write(path(5), b"RCTY\x02").unwrap();
    let failed = play(&dir, &["resume", "2"], "load 5\nsave 6\nquit\n");
    assert!(failed.contains("Unsupported town save version"));
    assert_eq!(fs::read(path(6)).unwrap(), end);
    assert!(!command(&dir, &["resume", "../0"], "").status.success());
    assert!(!command(&dir, &["resume", "5"], "").status.success());
    assert!(!command(&dir, &["play", "<bad>"], "").status.success());
    for i in 0..=6 {
        fs::remove_file(path(i)).unwrap();
    }
    fs::remove_dir(&dir).unwrap();
}

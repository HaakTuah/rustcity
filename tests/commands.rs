//! Reproduce the saved evidence and verify that a new process can continue an on-disk town.
use rustcity::{Game, Map, Phase};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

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

//! Invented plans exercise distinct building and household keys, exact local distances and saves.
use rustcity::{Game, Map, Phase, PLAN_LIMIT};
use std::fmt::Write;

// Each made-up home contains two households. A way and relation can use the same number.
fn fixture() -> String {
    let mut s = String::from("rustcity-mapped\t1\tRustCity\n");
    for i in 1..=50 {
        writeln!(s, "W\tosm/way/{i}\t{}\t0\t6", 5_000_000 + i - 1).unwrap();
    }
    for i in 0..250 {
        writeln!(
            s,
            "H\t{i}\tosm/relation/{}\t0\t0\t4\tosm/way/{}\tosm/way/{}",
            i / 2 + 1,
            i % 50 + 1,
            (i + 1) % 50 + 1
        )
        .unwrap();
    }
    s
}

#[test]
fn stable_keys_ignore_row_order_and_keep_shared_home_budgets_separate() -> Result<(), String> {
    let data = fixture();
    let mut g = Game::mapped(&data, 17)?;
    let mut rows: Vec<_> = data.lines().collect();
    rows[1..].reverse();
    let shuffled = Game::mapped(&rows.join("\n"), 17)?;
    assert_eq!(g, shuffled);
    assert_eq!(g.save(), shuffled.save());
    let w = g.world();
    assert_eq!(w.map, Map::MappedRustCity);
    assert_eq!(w.households[0].home, w.households[1].home);
    assert_eq!(w.households[0].home.id, "osm/relation/1");
    assert_eq!(w.workplaces[w.residents[0].job].id, "osm/way/1");
    assert_eq!(w.households[0].home.uncertainty_m, None);
    let other = Game::mapped(&data.replace("RustCity", "LongyearCity"), 17)?;
    assert_ne!(other.save(), g.save());
    let before = w.households[1].clone();
    g.buy_bike()?;
    g.select(1)?;
    assert_eq!(g.world().households[1], before);
    assert!(g.world().households[0].bike);
    Ok(())
}

#[test]
fn keeps_a_tenth_of_a_millimetre_at_the_travel_cutoffs() -> Result<(), String> {
    let data = fixture();
    let game = Game::mapped(&data, 1)?;
    assert_eq!(
        (
            game.world().residents[0].walk_ticks,
            game.world().residents[1].walk_ticks
        ),
        (1, 2)
    );
    let exactly = data.replacen("5000000\t0", "-20000000\t20000000", 1);
    assert_eq!(
        Game::mapped(&exactly, 1)?.world().residents[0].walk_ticks,
        8
    );
    let too_far = exactly.replacen("-20000000", "-20000001", 1);
    assert!(Game::mapped(&too_far, 1)
        .unwrap_err()
        .contains("four kilometres"));
    Ok(())
}

#[test]
fn rejects_unknown_missing_overfilled_or_ambiguous_roles() {
    let data = fixture();
    for bad in [
        String::new(),
        "0".repeat(PLAN_LIMIT + 1),
        data.replacen("\t1\tRustCity", "\t2\tRustCity", 1),
        data.replacen("RustCity", "OtherTown", 1),
        data.replacen("osm/way/1", "../data", 1),
        data.replacen("osm/way/1", "<b>", 1),
        data.replacen("osm/way/1", "osm/way/2", 1),
        data.replacen("osm/way/1", "osm/way/01", 1),
        data.replace("osm/relation/1\t", "osm/relation/1111111111111111111\t"),
        data.replacen("H\t0\t", "H\t+0\t", 1),
        data.replacen("\t6\n", "\t+6\n", 1),
        data.replacen("5000000", "0005000000", 1),
        data.replacen("5000000", "5000000.5", 1),
        data.replacen("5000000", "1000000001", 1),
        data.replacen("\t6\n", "\t0\n", 1),
        data.replacen("\t6\n", "\t501\n", 1),
        data.replace("\t4\tosm", "\t2\tosm"),
        data.replacen("H\t1\t", "H\t0\t", 1),
        data.replacen("H\t1\t", "H\t250\t", 1),
        data.replacen("osm/way/1\tosm/way/2", "osm/way/888\tosm/way/2", 1),
        data.replacen("osm/way/1\tosm/way/2", "osm/way/1\tosm/way/1", 1),
        data.replacen("osm/relation/1\t0", "osm/relation/1\t1", 1),
        data.lines().take(300).collect::<Vec<_>>().join("\n"),
    ] {
        assert!(
            Game::mapped(&bad, 0).is_err(),
            "unexpectedly accepted a bad plan"
        );
    }
}

#[test]
fn mapped_save_restores_without_the_source_and_agrees_each_tick() -> Result<(), String> {
    let mut game = Game::mapped(&fixture(), u64::MAX)?;
    game.select(249)?;
    game.buy_bike()?;
    game.select(38)?;
    let mut resumed: Option<Game> = None;
    let mut trip = false;
    let mut shift = false;
    for _ in 0..2 * rustcity::TICKS_PER_DAY {
        game.tick()?;
        if let Some(check) = &mut resumed {
            check.tick()?;
            assert!(check == &game);
        }
        let r = &game.world().residents;
        let during_trip = !trip && r.iter().any(|p| p.phase == Phase::Outbound(2));
        let during_shift = !shift && r.iter().any(|p| p.phase == Phase::Working(16));
        if during_trip || during_shift {
            let restored = Game::load(&game.save())?;
            assert!(restored == game);
            assert_eq!(restored.active(), 38);
            assert_eq!(restored.save(), game.save());
            resumed = Some(restored);
            trip |= during_trip;
            shift |= during_shift;
        }
    }
    assert!(trip && shift);
    Ok(())
}

#[test]
fn full_audit_rechecks_shared_capacity_place_identity_and_route_length() -> Result<(), String> {
    let base = Game::mapped(&fixture(), 5)?;
    let mut too_many = base.world().clone();
    too_many.households[0].home.capacity = 2;
    too_many.households[1].home.capacity = 2;
    assert!(too_many.audit().is_err());
    let mut inconsistent = base.world().clone();
    inconsistent.households[0].home.east_100um += 1;
    assert!(inconsistent.audit().is_err());
    let mut route = base.world().clone();
    route.residents[0].walk_ticks = 7;
    assert!(route.audit().is_err());
    Ok(())
}

#[test]
fn edited_layout_with_surplus_jobs_and_one_tick_trips_can_be_verified() {
    use std::process::Command;
    let file = std::path::Path::new(env!("CARGO_BIN_EXE_rustcity"))
        .parent()
        .unwrap()
        .join(format!("short-{}.plan", std::process::id()));
    let mut text = String::from("rustcity-mapped\t1\tLongyearCity\n");
    for i in 1..=50 {
        writeln!(text, "W\tosm/way/{i}\t1000\t0\t11").unwrap();
    }
    for i in 0..250 {
        let east = if i == 1 { -5_099_000 } else { 0 };
        writeln!(
            text,
            "H\t{i}\tosm/relation/{}\t{east}\t0\t2\tosm/way/{}\tosm/way/{}",
            i + 1,
            i % 50 + 1,
            (i + 1) % 50 + 1
        )
        .unwrap();
    }
    {
        use std::io::Write;
        let mut output = std::fs::File::create_new(&file).unwrap();
        output.write_all(text.as_bytes()).unwrap();
    }
    let result = Command::new(env!("CARGO_BIN_EXE_rustcity"))
        .arg("mapped")
        .arg(&file)
        .output()
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(out.contains("peak_workers=500"));
    assert!(out.contains("outbound tick="));
    assert!(out.contains("paid_shifts=1"));
}

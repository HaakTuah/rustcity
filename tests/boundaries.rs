//! First-day clock and ledger, predicted from the four-person fixture and seed.
use rustcity::{Game, Map, Phase::*, World};

// (leave home, leg duration, admitted). Two desks. The earlier arrivals win.
const TRIPS: [(u32, u32, bool); 4] = [(33, 1, false), (29, 4, false), (28, 3, true), (30, 2, true)];

fn check(w: &World) {
    for (id, (depart, leg, hired)) in TRIPS.into_iter().enumerate() {
        let t = w.tick;
        let arrive = depart + leg;
        let turn = arrive + if hired { 32 } else { 0 };
        let back = turn + leg;
        let expect = if t < depart || t >= back {
            Home
        } else if t < arrive {
            Outbound((arrive - t) as u8)
        } else if t < turn {
            Working((turn - t) as u8)
        } else {
            Inbound((back - t) as u8)
        };
        let r = &w.residents[id];
        assert_eq!(r.phase, expect, "person {id} at {t}");
        assert_eq!(r.shifts, u32::from(hired && t >= turn));
        assert_eq!(r.denials, u32::from(!hired && t >= arrive));
        assert_eq!(r.missed, 0);
        assert_eq!(
            r.travel_ticks,
            t.saturating_sub(depart).min(leg) + t.saturating_sub(turn).min(leg)
        );
    }
}

#[test]
fn switches_and_reloads_straddle_all_four_trips_and_both_paydays() -> Result<(), String> {
    let mut plain = Game::town(Map::Fixture, 2, 20261227)?;
    let opening = plain.world().clone();
    let mut switched = plain.clone();
    let mut restored = plain.clone();
    for t in 1..=96 {
        plain.tick()?;
        switched.select(t as usize % 2)?;
        switched.tick()?;
        restored.tick()?;
        let w = plain.world();
        check(w);
        let paid = i64::from(t >= 63) + i64::from(t >= 64);
        assert_eq!(w.external.payroll, opening.external.payroll - 6300 * paid);
        for h in 0..2 {
            let meals: i64 = w.residents[2 * h..2 * h + 2]
                .iter()
                .map(|r| i64::from(r.meals))
                .sum();
            let wages = if h == 1 { paid * 6300 } else { 0 };
            assert_eq!(
                w.households[h].cash,
                opening.households[h].cash + wages - meals * 325
            );
        }
        assert_eq!(switched.world(), w);
        assert_eq!(restored.world(), w);
        let bytes = switched.save();
        restored = Game::load(&bytes)?;
        assert_eq!(restored, switched);
        assert_eq!(restored.save(), bytes);
    }
    Ok(())
}

#[test]
fn reject_a_stale_location_or_skipped_or_duplicate_shift_or_wage() -> Result<(), String> {
    let mut game = Game::town(Map::Fixture, 2, 20261227)?;
    for _ in 0..31 {
        game.tick()?;
    }
    let mut stale = game.world().clone();
    stale.residents[2].phase = Outbound(1);
    assert!(stale.audit().is_err());
    for _ in 31..63 {
        game.tick()?;
    }
    let clean = game.world();
    assert_eq!(clean.residents[2].shifts, 1);
    for delta in [-6300, 6300] {
        // Total still balances. Check a wrong transfer with and without a matching shift edit.
        let mut bad = clean.clone();
        bad.households[1].cash += delta;
        bad.external.payroll -= delta;
        assert_eq!(clean.total_money(), bad.total_money());
        assert!(bad.audit().is_err());
        bad.residents[2].shifts = if delta < 0 { 0 } else { 2 };
        assert!(bad.audit().is_err());
    }
    Ok(())
}

#[test]
fn one_extra_distance_unit_makes_household_zero_the_only_useful_buyer() {
    use std::fmt::Write;
    use std::process::Command;
    // Only job 1 is at 500 m. All jobs are unconstrained for this test.
    let mut s = String::from("rustcity-mapped\t1\tRustCity\n");
    for n in 1..=50 {
        let x = if n == 1 { 5_000_000 } else { 1_000 };
        writeln!(s, "W\tosm/way/{n}\t{x}\t0\t11").unwrap();
    }
    for i in 0..250 {
        writeln!(
            s,
            "H\t{i}\tosm/relation/{}\t0\t0\t2\tosm/way/{}\tosm/way/{}",
            i + 1,
            1 + i % 50,
            1 + (i + 1) % 50
        )
        .unwrap();
    }
    let only_zero = s.replacen("osm/relation/1\t0", "osm/relation/1\t-1", 1);
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_rustcity"));
    for (text, expected) in [
        (
            s,
            "buyer=1 switched_to=0 bike_price=4500 travel_ticks=28->28",
        ),
        (
            only_zero,
            "buyer=0 switched_to=1 bike_price=4500 travel_ticks=42->28",
        ),
    ] {
        let file = exe
            .parent()
            .unwrap()
            .join(format!("boundary-{}.plan", std::process::id()));
        {
            use std::io::Write;
            std::fs::File::create_new(&file)
                .unwrap()
                .write_all(text.as_bytes())
                .unwrap();
        }
        let result = Command::new(exe).arg("mapped").arg(&file).output().unwrap();
        std::fs::remove_file(&file).unwrap();
        let out = String::from_utf8(result.stdout).unwrap();
        assert!(result.status.success());
        assert!(
            out.contains(expected),
            "{}",
            out.lines()
                .find(|s| s.starts_with("choice "))
                .unwrap_or("no choice")
        );
    }
}

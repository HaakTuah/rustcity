//! Two fictional waterfronts 400 m apart. The sole crossing makes a 2 km walk.
use rustcity::{Game, Phase, SHIFT_TICKS};
use std::fmt::Write;

const HOME: [i32; 2] = [0, 0];
const WORK: [i32; 2] = [4_000_000, 0];
const CROSSING: [i32; 2] = [2_000_000, 8_000_000];

fn waterfront() -> (String, String) {
    let mut plan = String::from("rustcity-mapped\t1\tRustCity\n");
    // Two 80 m connectors and three mapped segments of 720, 400 and 720 m.
    let mut roads = String::from(
        "rustcity-streets\t1\tRustCity\nN\t0\t800000\nN\t0\t8000000\n\
         N\t4000000\t8000000\nN\t4000000\t800000\nE\t0\t1\nE\t1\t2\nE\t2\t3\n",
    );
    for w in 1..=50 {
        writeln!(plan, "W\tosm/way/{w}\t4000000\t0\t10").unwrap();
        writeln!(roads, "A\tosm/way/{w}\t3").unwrap();
    }
    for h in 0..250 {
        let house = h + 1;
        writeln!(
            plan,
            "H\t{h}\tosm/relation/{house}\t0\t0\t2\tosm/way/{}\tosm/way/{}",
            h % 50 + 1,
            (h + 1) % 50 + 1
        )
        .unwrap();
        writeln!(roads, "A\tosm/relation/{house}\t0").unwrap();
    }
    (plan, roads)
}

#[test]
fn road_distance_includes_connectors_and_preserves_the_legacy_grid() -> Result<(), String> {
    let (plan, roads) = waterfront();
    let grid = Game::mapped(&plan, 17)?;
    assert_eq!(grid.world().residents[0].walk_ticks, 1);
    assert_eq!(grid.save()[4], 1);
    assert_eq!(Game::load(&grid.save())?, grid);

    let game = Game::routed(&plan, &roads, 17)?;
    let w = game.world();
    assert!(w.residents.iter().all(|r| r.walk_ticks == 4));
    let trip = w.road_trip(0).unwrap();
    assert_eq!(trip.distance_100um, 20_000_000);
    assert_eq!(trip.points.first(), Some(&HOME));
    assert!(trip.points.contains(&[0, 8_000_000]));
    assert!(trip.points.contains(&[4_000_000, 8_000_000]));
    assert_eq!(trip.points.last(), Some(&WORK));
    assert!(w.road_trip(500).is_none());
    assert!(w.road_position_100um(500).is_none());
    Ok(())
}

#[test]
fn mid_walk_purchase_speeds_only_the_return_even_after_switch_and_reload() -> Result<(), String> {
    let (plan, roads) = waterfront();
    let mut game = Game::routed(&plan, &roads, 17)?;
    for _ in 0..game.world().departure(0) + 1 {
        game.tick()?;
    }
    assert_eq!(game.world().residents[0].phase, Phase::Outbound(3));
    assert_eq!(game.world().road_position_100um(0), Some([0, 5_000_000]));
    game.buy_bike()?;
    game.select(249)?;
    let mut resumed = Game::load(&game.save())?;
    assert_eq!(resumed.save(), game.save());

    let payday = 3 + SHIFT_TICKS;
    for elapsed in 0..=payday + 2 {
        if elapsed > 0 {
            game.tick()?;
            resumed.tick()?;
        }
        assert!(game == resumed, "diverged after {elapsed} ticks");
        let (phase, position) = match elapsed {
            0 => (Phase::Outbound(3), [0, 5_000_000]),
            1 => (Phase::Outbound(2), CROSSING),
            2 => (Phase::Outbound(1), [4_000_000, 5_000_000]),
            e if e < payday => (Phase::Working(payday - e), WORK),
            e if e == payday => (Phase::Inbound(2), WORK),
            e if e == payday + 1 => (Phase::Inbound(1), CROSSING),
            _ => (Phase::Home, HOME),
        };
        assert_eq!(resumed.world().residents[0].phase, phase);
        assert_eq!(resumed.world().road_position_100um(0), Some(position));
    }
    resumed.select(0)?;
    assert_eq!(resumed.world().residents[0].shifts, 1);
    assert_eq!(resumed.world().residents[0].travel_ticks, 6);
    Ok(())
}

#[test]
fn missing_crossing_anchor_or_matching_town_never_falls_back_to_grid() {
    let (plan, roads) = waterfront();
    for bad in [
        roads.replace("E\t1\t2\n", ""),
        roads.replace("A\tosm/way/1\t3\n", ""),
        roads.replace("RustCity", "LongyearCity"),
    ] {
        assert!(Game::routed(&plan, &bad, 17).is_err());
    }
}

#[test]
fn exact_limit_rejected_excess_and_frozen_bindings() -> Result<(), String> {
    let (plan, graph) = waterfront();
    let limit = graph.replace("8000000", "18000000");
    let game = Game::routed(&plan, &limit, 4)?;
    assert_eq!(game.world().residents[0].walk_ticks, 8);
    let over = graph.replace("8000000", "18000001");
    assert!(Game::routed(&plan, &over, 4).unwrap_err().contains("4 km"));
    let mut altered = game.world().clone();
    altered.workplaces[0].east_100um += 1;
    assert!(altered.audit().is_err());
    let mut bad = game.save();
    assert_eq!(bad[4], 2);
    bad.truncate(bad.len() - 10);
    assert!(Game::load(&bad).is_err());
    Ok(())
}

#[test]
fn household_switch_and_reloading_during_either_leg_keep_exact_arc_positions() -> Result<(), String>
{
    let (plan, roads) = waterfront();
    let start = Game::routed(&plan, &roads, 17)?;
    let w = start.world();
    assert_eq!(w.road_offset_100um(500), None);
    let sample: Vec<_> = w.road_trip(0).unwrap().measured_points().collect();
    assert_eq!(
        sample,
        vec![
            (HOME, 0),
            ([0, 800000], 800000),
            ([0, 8000000], 8000000),
            ([4000000, 8000000], 12000000),
            ([4000000, 800000], 19200000),
            (WORK, 20000000)
        ]
    );
    let begin = w.departure(0);
    // Cover a purchase before departure, mid-walk, at work, and mid-return.
    for purchase in [begin - 1, begin + 2, begin + 10, begin + 38] {
        let mut player = start.clone();
        let mut replay = Game::routed(&plan, &roads, 17)?;
        for t in 0..84 {
            if t == purchase {
                player.select(0)?;
                player.buy_bike()?;
                replay.buy_bike()?;
            }
            player.select((t as usize * 13 + 7) % 250)?;
            if [begin + 2, begin + 12, begin + 38].contains(&t) {
                let restored = Game::load(&player.save())?;
                assert!(restored == player);
                player = restored;
            }
            let w = player.world();
            let outbound = if purchase < begin { 2 } else { 4 };
            let end = begin + outbound + u32::from(SHIFT_TICKS);
            let inbound = if purchase < end { 2 } else { 4 };
            let progress = if t < begin {
                0
            } else if t < end {
                (t - begin).min(outbound) * 20_000_000 / outbound
            } else {
                (end + inbound).saturating_sub(t) * 20_000_000 / inbound
            };
            let pos = match progress {
                d if d < 8_000_000 => [0, d as i32],
                d if d < 12_000_000 => [(d - 8_000_000) as i32, 8_000_000],
                d => [4_000_000, (20_000_000 - d) as i32],
            };
            assert_eq!(w.road_offset_100um(0), Some(u64::from(progress)));
            assert_eq!(w.road_position_100um(0), Some(pos));
            assert!(w == replay.world());
            player.tick()?;
            replay.tick()?;
        }
        player.select(0)?;
        assert_eq!(player, replay);
        assert_eq!(player.world().total_money(), start.world().total_money());
    }
    Ok(())
}

#[test]
fn a_routine_snapshot_rebuilds_streets_and_all_commitments() -> Result<(), String> {
    let (plan, roads) = waterfront();
    let mut a = Game::routed(&plan, &roads, 20261227)?;
    a.enable_routines(rustcity::Stage::Social)?;
    let mut b = a.clone();
    for tick in 0..192 {
        if tick == 26 {
            for g in [&mut a, &mut b] {
                g.select(131)?;
                g.on_time(0)?;
                g.buy_bike()?;
            }
        }
        b.select((tick * 23) % 250)?;
        if [25, 26, 27, 30, 48, 65, 87, 112, 127].contains(&tick) {
            let bytes = b.save();
            assert_eq!(bytes[4], 4);
            b = Game::load(&bytes)?;
            assert_eq!(bytes, b.save());
        }
        a.tick()?;
        b.tick()?;
        assert!(a.world() == b.world());
        for id in 0..500 {
            assert_eq!(
                a.world().road_position_100um(id),
                b.world().road_position_100um(id)
            );
        }
    }
    Ok(())
}

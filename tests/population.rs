//! Every household is playable midweek. Observation and reload preserve the whole town.
use rustcity::{Game, Map, Phase, BIKE_PRICE, TICKS_PER_DAY};

const MAPS: [Map; 2] = [Map::RustCity, Map::LongyearCity];
const HOMES: usize = 250;
const SEED: u64 = 83_719;

#[test]
fn every_household_can_buy_a_bike_on_day_three() -> Result<(), String> {
    for map in MAPS {
        let mut morning = Game::town(map, HOMES, SEED)?;
        for _ in 0..2 * TICKS_PER_DAY {
            morning.tick()?;
        }
        assert_eq!(morning.world().map, map);
        assert_eq!(morning.world().seed, SEED);
        assert_eq!(morning.world().households.len(), HOMES);
        assert_eq!(morning.world().tick, 2 * TICKS_PER_DAY);
        let mut later = morning.clone();
        // Before departures, only the purchase should distinguish the two branches.
        let elapsed = 4;
        for _ in 0..elapsed {
            later.tick()?;
        }
        for buyer in 0..HOMES {
            let mut branch = morning.clone();
            let other = (buyer + 1) % HOMES;
            branch.select(other)?;
            branch.select(buyer)?;
            assert_eq!(branch.active(), buyer);
            branch
                .buy_bike()
                .map_err(|e| format!("{map:?} buyer {buyer}: {e}"))?;
            branch.select(other)?;

            for (steps, control) in [(0, &morning), (elapsed, &later)] {
                for _ in 0..steps {
                    branch.tick()?;
                }
                let mut expected = control.world().clone();
                assert!(!expected.households[buyer].bike);
                expected.households[buyer].bike = true;
                expected.households[buyer].cash -= BIKE_PRICE;
                expected.external.shop += BIKE_PRICE;
                assert_eq!(branch.active(), other);
                assert!(
                    branch.world() == &expected,
                    "{map:?} buyer {buyer} tick {}",
                    expected.tick
                );
            }
        }
    }
    Ok(())
}

#[test]
fn a_week_agrees_across_idle_fixed_switching_and_reloaded_views() -> Result<(), String> {
    for map in MAPS {
        let start = || Game::town(map, HOMES, SEED);
        let mut idle = start()?;
        let mut fixed = start()?;
        fixed.select(HOMES / 2)?;
        let mut switching = start()?;
        let mut resumed = start()?;
        let mut seen = [false; HOMES];
        let mut saved_trip = false;
        let mut saved_shift = false;
        for tick in 1..=7 * TICKS_PER_DAY {
            // A stride coprime to the number of homes visits every ID in a different order.
            let id = (73 * tick as usize + 41) % HOMES;
            switching.select(id)?;
            resumed.select(id)?;
            assert!(
                idle.world() == switching.world(),
                "{map:?} select before {tick}"
            );
            for game in [&mut idle, &mut fixed, &mut switching, &mut resumed] {
                game.tick()?;
                assert_eq!(game.world().tick, tick);
            }
            assert_eq!(fixed.active(), HOMES / 2);
            assert_eq!(switching.active(), id);
            seen[switching.active()] = true;
            assert!(idle.world() == fixed.world(), "{map:?} fixed at {tick}");
            assert!(
                idle.world() == switching.world(),
                "{map:?} switching at {tick}"
            );
            assert!(switching == resumed, "{map:?} resume at {tick}");

            for resident in switching
                .world()
                .residents
                .iter()
                .filter(|r| r.household == id)
            {
                let checkpoint = match resident.phase {
                    Phase::Outbound(2..) if tick < 3 * TICKS_PER_DAY => &mut saved_trip,
                    Phase::Working(_) if tick >= 3 * TICKS_PER_DAY => &mut saved_shift,
                    _ => continue,
                };
                if !*checkpoint {
                    let bytes = resumed.save();
                    resumed = Game::load(&bytes)?;
                    assert!(resumed == switching, "{map:?} load at {tick}");
                    assert!(resumed.save() == bytes, "{map:?} save at {tick}");
                    *checkpoint = true;
                }
            }
        }
        assert!(seen.iter().all(|&v| v));
        assert!(saved_trip && saved_shift, "{map:?} missing checkpoint");
        let bytes = idle.save();
        for game in [&mut fixed, &mut switching, &mut resumed] {
            game.select(idle.active())?;
            assert!(game.save() == bytes, "{map:?} final save");
        }
    }
    Ok(())
}

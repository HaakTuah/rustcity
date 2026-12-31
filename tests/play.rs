//! Viewing a household leaves the town alone. Player choices survive switching, replay and reload.

use rustcity::{Game, Phase, BIKE_PRICE, TICKS_PER_DAY};

#[test]
fn every_household_can_buy_its_own_bike() -> Result<(), String> {
    let mut game = Game::new(5, 17)?;
    for id in [4, 0, 2, 1, 3] {
        game.select(id)?;
        assert_eq!(game.active(), id);
        let mut expected = game.world().clone();
        assert!(!expected.households[id].bike);
        expected.households[id].bike = true;
        expected.households[id].cash -= BIKE_PRICE;
        expected.external.shop += BIKE_PRICE;

        game.buy_bike()?;
        assert_eq!(game.world(), &expected, "purchase by household {id}");
    }
    Ok(())
}

#[test]
fn invalid_selection_preserves_the_current_game() -> Result<(), String> {
    let mut game = Game::new(3, 11)?;
    game.select(1)?;
    game.tick()?;
    let before = game.clone();
    for invalid in [3, usize::MAX] {
        assert!(game.select(invalid).is_err());
        assert_eq!(game, before, "invalid selection {invalid}");
    }
    Ok(())
}

#[test]
fn switching_views_never_changes_a_tick() -> Result<(), String> {
    let mut fixed = Game::new(7, 23)?;
    let mut visiting = fixed.clone();
    for tick in 0..2 * TICKS_PER_DAY {
        let id = (tick as usize + 1) % 7;
        visiting.select(id)?;
        assert_eq!(visiting.world(), fixed.world(), "selection at tick {tick}");
        visiting.tick()?;
        fixed.tick()?;
        assert_eq!(visiting.active(), id);
        assert_eq!(visiting.world().tick, tick + 1);
        assert_eq!(visiting.world(), fixed.world(), "after tick {tick}");
    }
    Ok(())
}

#[test]
fn a_bike_shortens_the_buyers_trip_while_another_household_is_viewed() -> Result<(), String> {
    let mut walking = Game::new(8, 29)?;
    for _ in 0..TICKS_PER_DAY {
        let mut riding = walking.clone();
        walking.tick()?;
        // Find a trip long enough for the upgrade to matter without fixing a generated route.
        for (i, resident) in walking.world().residents.iter().enumerate() {
            let duration = match resident.phase {
                Phase::Outbound(n) if n > 1 => n,
                _ => continue,
            };
            if riding.world().residents[i].phase != Phase::Home {
                continue;
            }
            riding.select(resident.household)?;
            riding.buy_bike()?;
            riding.select((resident.household + 1) % 8)?;
            riding.tick()?;
            let shortened = duration - duration / 2;
            assert_eq!(
                riding.world().residents[i].phase,
                Phase::Outbound(shortened)
            );
            for _ in 0..shortened {
                riding.tick()?;
                walking.tick()?;
            }
            assert!(!matches!(
                riding.world().residents[i].phase,
                Phase::Outbound(_)
            ));
            assert!(matches!(
                walking.world().residents[i].phase,
                Phase::Outbound(_)
            ));
            return Ok(());
        }
    }
    Err("expected at least one outbound trip longer than a tick".into())
}

#[test]
fn independent_replays_match_at_every_tick() -> Result<(), String> {
    for seed in [0, 37, u64::MAX] {
        let mut first = Game::new(4, seed)?;
        let mut replay = Game::new(4, seed)?;
        for tick in 0..=TICKS_PER_DAY {
            for game in [&mut first, &mut replay] {
                if tick == 1 {
                    game.select(3)?;
                    game.buy_bike()?;
                    game.select(1)?;
                }
                game.tick()?;
            }
            assert_eq!(first, replay, "seed {seed}, tick {tick}");
        }
    }
    Ok(())
}

#[test]
fn reload_restores_the_view_and_the_absent_households_purchase() -> Result<(), String> {
    let mut game = Game::new(4, 31)?;
    game.select(2)?;
    game.buy_bike()?;
    game.select(1)?;
    game.tick()?;

    let saved = game.save();
    let mut loaded = Game::load(&saved)?;
    assert_eq!(loaded.active(), 1);
    assert_eq!(loaded, game);
    assert_eq!(loaded.save(), saved);
    for _ in 0..TICKS_PER_DAY {
        game.tick()?;
        loaded.tick()?;
        assert_eq!(loaded, game);
    }

    loaded.select(2)?;
    assert!(loaded.world().households[2].bike);
    let before = loaded.clone();
    assert!(loaded.buy_bike().is_err());
    assert_eq!(loaded, before);
    Ok(())
}

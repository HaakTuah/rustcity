//! Household choices affect newly started trips. Needs and purchases have real budget limits.
use rustcity::Phase::{Home, Inbound, Outbound, Working};
use rustcity::{Game, Map, BIKE_PRICE, MAX_TICK, MEAL_PRICE, TICKS_PER_DAY, WAGE};

#[test]
fn mid_trip_purchase_preserves_the_leg_but_speeds_up_the_return() -> Result<(), String> {
    let mut g = Game::new(8, 17)?;
    for _ in 0..28 {
        g.tick()?;
    }
    let r = &g.world().residents[5];
    assert_eq!(r.phase, Outbound(3));
    g.select(r.household)?;
    let original = g.world().residents.clone();
    g.buy_bike()?;
    assert_eq!(g.world().residents, original);
    g.select(0)?;
    let mut saw_work = false;
    let mut saw_return = false;
    for _ in 0..60 {
        let before = g.world().residents[5].phase;
        g.tick()?;
        let now = g.world().residents[5].phase;
        saw_work |= matches!(now, Working(_));
        if let Inbound(n) = now {
            if !matches!(before, Inbound(_)) {
                assert_eq!(n, 2);
                assert_eq!(Game::load(&g.save())?, g);
                saw_return = true;
            }
        }
        if now == Home {
            break;
        }
    }
    assert!(saw_work && saw_return);
    assert_eq!(g.world().residents[5].travel_ticks, 5);
    Ok(())
}

#[test]
fn fatigue_accumulates_away_and_falls_at_home() -> Result<(), String> {
    let mut g = Game::new(8, 17)?;
    let mut saw_recovery = false;
    let mut saw_exertion = false;
    for _ in 0..TICKS_PER_DAY {
        let before = g.world().residents.clone();
        g.tick()?;
        for (a, b) in before.iter().zip(&g.world().residents) {
            let expected = if a.phase == Home {
                saw_recovery |= a.fatigue > 0 && a.travel_ticks > 0;
                a.fatigue.saturating_sub(3)
            } else {
                saw_exertion |= a.fatigue < 100;
                (a.fatigue + 2).min(100)
            };
            assert_eq!(b.fatigue, expected);
            let hunger = (a.hunger + 1).min(100);
            assert_eq!(
                b.hunger,
                if b.meals > a.meals {
                    hunger - 55
                } else {
                    hunger
                }
            );
        }
    }
    assert!(saw_recovery && saw_exertion);
    Ok(())
}

#[test]
fn poor_household_cannot_overspend_and_misses_work_when_hungry() -> Result<(), String> {
    let mut game = Game::town(Map::LongyearCity, 2, 246)?;
    for _ in 0..636 {
        game.tick()?;
    }
    assert_eq!(game.world().households[0].cash, 4440);
    let before = game.clone();
    assert!(game.buy_bike().is_err());
    assert_eq!(game, before);
    for _ in 636..1087 {
        game.tick()?;
    }
    let mut loaded = Game::load(&game.save())?;
    let r = &loaded.world().residents[0];
    assert_eq!((r.phase, r.hunger, r.missed), (Home, 100, 0));
    assert_eq!(loaded.world().households[0].cash, 215);
    game.tick()?;
    loaded.tick()?;
    assert_eq!(loaded, game);
    let r = &loaded.world().residents[0];
    assert_eq!(
        (r.phase, r.hunger, r.missed, r.shifts, r.denials),
        (Home, 100, 1, 0, 11)
    );
    assert_eq!(loaded.world().households[0].cash, 215);
    Ok(())
}

#[test]
fn end_of_experiment_allows_inspection_but_no_more_spending() -> Result<(), String> {
    let mut g = Game::new(2, 7)?;
    for _ in 0..MAX_TICK {
        g.tick()?;
    }
    g.select(1)?;
    let end = Game::load(&g.save())?;
    assert!(g.tick().is_err());
    assert_eq!(g, end);
    assert!(g.buy_bike().is_err());
    assert_eq!(g, end);
    Ok(())
}

#[test]
fn accounting_matches_the_quoted_prices_and_detects_a_balanced_misdirection() -> Result<(), String>
{
    assert_eq!((MEAL_PRICE, WAGE, BIKE_PRICE), (325, 6300, 4500));
    let mut game = Game::new(4, 123)?;
    for _ in 0..TICKS_PER_DAY {
        game.tick()?;
    }
    let mut wrong = game.world().clone();
    wrong.households[2].cash -= 1;
    wrong.households[3].cash += 1;
    assert_eq!(wrong.total_money(), game.world().total_money());
    assert!(wrong.audit().is_err());
    Ok(())
}

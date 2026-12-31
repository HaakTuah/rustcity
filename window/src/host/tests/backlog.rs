//! Replay alone cannot detect an input that was dropped before logging.
//! Check an explicit purchase, the target at press time and the exact receipt.
use super::*;
use crate::sample::{BUYER, SEED as SEED_ON_TRACK, track};

fn interval(app: &mut App, millis: u64) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        millis,
    )));
}

fn tick_with_debt(map: Map) -> Result<(App, Session), String> {
    let (plan, streets) = track(map);
    let start = || Session::new(&plan, &streets, SEED_ON_TRACK);
    let mut app = harness(Town(start()?));
    let mut direct = start()?;
    act(&mut app, Intent::Enter(BUYER));
    direct.order(direct.request(Action::Select(BUYER)))?;
    act(&mut app, Intent::Pace(2));
    // Ten and a half quarters due. Four are committed. Six and a half remain.
    interval(&mut app, 3150);
    app.update();
    for _ in 0..4 {
        direct.tick()?;
    }
    assert_eq!(town(&app).save(), direct.save());
    assert_eq!(crossing(&app).tick, 4);
    Ok((app, direct))
}

#[test]
fn a_purchase_at_pause_stays_with_the_buyer_through_catch_up_and_reload() -> Result<(), String> {
    for map in [Map::MappedRustCity, Map::MappedLongyearCity] {
        let (mut app, mut direct) = tick_with_debt(map)?;
        send(&mut app, Intent::Pace(0));
        act(&mut app, Intent::Order(Action::Bike));
        direct.order(direct.request(Action::Bike))?;
        assert_eq!(view(&app).pace, 0);
        assert_eq!(crossing(&app).tick, 4);
        assert_eq!(town(&app).orders().len(), 2);
        let bought = &town(&app).orders()[1];
        assert_eq!(
            (bought.tick(), bought.household(), bought.action()),
            (4, BUYER, Action::Bike)
        );
        act(&mut app, Intent::Enter(16));
        direct.order(direct.request(Action::Select(16)))?;
        assert_eq!(town(&app).save(), direct.save());
        assert!(town(&app).world().households[BUYER].bike);
        assert!(!town(&app).world().households[16].bike);

        // Neither complete quarters nor a fraction can leak through deliberate pause.
        act(&mut app, Intent::Pace(2));
        interval(&mut app, 299);
        app.update();
        assert_eq!(town(&app).save(), direct.save());
        interval(&mut app, 1);
        app.update();
        direct.tick()?;
        assert_eq!(town(&app).save(), direct.save());
        act(&mut app, Intent::Pace(0));
        for tick in 6..=90 {
            act(&mut app, Intent::Step(1));
            direct.tick()?;
            assert_eq!(town(&app).save(), direct.save());
            assert!(town(&app).world() == direct.world());
            if tick == 32 {
                assert!(matches!(
                    direct.world().residents[199].phase,
                    rustcity::Phase::Outbound(_)
                ));
                let (plan, streets) = track(map);
                let loaded = Session::load(&plan, &streets, &town(&app).save())?;
                assert_eq!(loaded.day(0), direct.day(0));
                app = harness(Town(loaded));
            }
        }
        let played = town(&app).day(0).unwrap();
        let control = direct.comparison(0)?;
        assert_eq!(Some(played), direct.day(0));
        let first = played.trips[199];
        let last = played.trips[32];
        assert_eq!(
            (first.arrived, first.paid, first.wage),
            (Some(495), Some(975), 6300)
        );
        assert_eq!(
            (last.arrived, last.rank, last.places, last.wage),
            (Some(525), 1, 0, 0)
        );
        assert_eq!(played.homes[BUYER].cash - control.homes[BUYER].cash, 1800);
        assert_eq!(played.homes[16].cash - control.homes[16].cash, -6300);
    }
    Ok(())
}

#[test]
fn a_held_order_cannot_be_retargeted_by_changing_home() -> Result<(), String> {
    for map in [Map::MappedRustCity, Map::MappedLongyearCity] {
        let (mut app, mut direct) = tick_with_debt(map)?;
        send(&mut app, Intent::Pace(0));
        send(&mut app, Intent::Enter(16));
        act(&mut app, Intent::Order(Action::Bike));
        direct.order(direct.request(Action::Select(16)))?;
        assert_eq!(town(&app).save(), direct.save());
        assert_eq!(town(&app).active(), 16);
        assert_eq!(view(&app).pace, 0);
        assert!(view(&app).notice.contains("out of date"));
        assert!(town(&app).world().households.iter().all(|h| !h.bike));
    }
    Ok(())
}

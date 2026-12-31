//! The shipping Apply schedule must match direct Game for every quarter, with
//! different projection counts and opposite resident-to-entity mappings.
use super::*;
use bevy::time::TimeUpdateStrategy;
use rustcity::{Activity, Game, IndoorCache, Stage as RoutineStage, TICKS_PER_DAY};
use std::time::Duration;

mod backlog;

#[cfg(feature = "local-scenes")]
fn inputs(valley: bool) -> (&'static str, &'static str) {
    let files = crate::inputs::files(valley).unwrap();
    (files.plan, files.streets)
}

#[cfg(not(feature = "local-scenes"))]
fn inputs(valley: bool) -> (&'static str, &'static str) {
    use std::sync::OnceLock;
    static FIXTURES: [OnceLock<(String, String)>; 2] = [OnceLock::new(), OnceLock::new()];
    let map = if valley {
        Map::MappedLongyearCity
    } else {
        Map::MappedRustCity
    };
    let (plan, streets) = FIXTURES[usize::from(valley)].get_or_init(|| crate::sample::track(map));
    (plan, streets)
}

fn first_view(valley: bool) -> Result<Town, String> {
    let (plan, streets) = inputs(valley);
    Town::start(
        if valley { "LongyearCity" } else { "RustCity" },
        plan,
        streets,
    )
}

#[test]
fn a_complete_swapped_pair_is_refused_even_if_its_own_graph_is_valid() -> Result<(), String> {
    for valley in [false, true] {
        let (plan, streets) = inputs(valley);
        let wrong = if valley { "RustCity" } else { "LongyearCity" };
        assert!(Town::start(wrong, plan, streets).is_err());
        let saved = first_view(valley)?.0.save();
        let loaded = Session::load(plan, streets, &saved)?;
        assert!(Town::checked(wrong, loaded).is_err());
    }
    Ok(())
}

fn harness(town: Town) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(town)
        .add_plugins(Play);
    app
}

fn send(app: &mut App, intent: Intent) {
    app.world_mut().resource_scope(|w, mut inbox: Mut<Inbox>| {
        inbox.send(w.resource::<View>(), w.resource::<Town>(), intent);
    });
}

fn act(app: &mut App, intent: Intent) {
    send(app, intent);
    app.update();
}

fn town(app: &App) -> &Session {
    &app.world().resource::<Town>().0
}
fn view(app: &App) -> &View {
    app.world().resource::<View>()
}
fn crossing(app: &App) -> &Crossing {
    app.world().resource::<Crossing>()
}

#[test]
fn a_route_review_is_bounded_by_the_real_trip_and_preserves_the_save() -> Result<(), String> {
    for valley in [false, true] {
        let mut app = harness(first_view(valley)?);
        let home = view(&app).marker;
        act(&mut app, Intent::Enter(home));
        act(&mut app, Intent::Order(Action::Bike));
        act(&mut app, Intent::Follow(1));
        let id = 2 * town(&app).active() + view(&app).member;
        let inspect = |distance| Intent::Inspect {
            resident: id,
            distance,
        };
        act(&mut app, inspect(1));
        assert_eq!(view(&app).review, None);
        while travelled(town(&app), id).is_none() && town(&app).world().tick < 60 {
            act(&mut app, Intent::Step(1));
        }
        let end = travelled(town(&app), id).unwrap();
        let paused = town(&app).world().tick;
        let save = town(&app).save();
        act(&mut app, inspect(end + 1));
        assert_eq!(view(&app).review, None);
        act(&mut app, inspect(end / 2));
        assert_eq!(view(&app).review, Some(end / 2));
        let replay = |last| Intent::Replay {
            resident: id,
            first: end / 2,
            last,
        };
        act(&mut app, replay(end + 1));
        assert_eq!(view(&app).replay_to, None);
        act(&mut app, replay(end));
        assert_eq!(view(&app).replay_to, Some(end));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            70,
        )));
        app.update();
        assert!(view(&app).review.unwrap() > end / 2);
        assert_eq!(town(&app).world().tick, paused);
        act(
            &mut app,
            Intent::Replay {
                resident: id,
                first: end - 1,
                last: end,
            },
        );
        app.update();
        assert_eq!(view(&app).replay_to, None);
        assert_eq!(view(&app).review, Some(end));
        act(&mut app, replay(end));
        assert_eq!(town(&app).save(), save);
        act(&mut app, Intent::Visit(0));
        assert_eq!(view(&app).replay_to, None);
        assert_eq!(view(&app).member, 0);
        assert_eq!(view(&app).review, None);
        act(&mut app, inspect(end / 2));
        assert_eq!(view(&app).review, None);
        act(&mut app, Intent::Enter(home));
        assert_eq!(view(&app).member, 1);
        assert_eq!(town(&app).world().tick, paused);
    }
    Ok(())
}

#[test]
fn end_of_the_last_shift_does_not_read_as_a_new_morning() {
    assert_eq!(commands::display_tick(rustcity::MAX_TICK), "24:00");
    assert_eq!(commands::display_tick(rustcity::MAX_TICK - 1), "23:45");
}

// The first selection comes from a typed roof supplied by the test. There
// is no loaded 3D terrain while inspecting the separate portrait layer.
fn first_entry(app: &mut App, home: usize) {
    use crate::landscape::{Atlas, Roof};
    let w = town(app).world();
    let key = w.households[home].home.id.clone();
    let roof = Roof {
        homes: w
            .households
            .iter()
            .enumerate()
            .filter_map(|(h, p)| (p.home.id == key).then_some(h))
            .collect(),
        key,
        tag: "house".into(),
        job: None,
        generation: view(app).generation,
    };
    app.world_mut().resource_scope(|w, mut inbox: Mut<Inbox>| {
        inbox.send_roof(w.resource::<View>(), w.resource::<Town>(), &roof, home);
    });
    let mut atlas = app.world_mut().resource_mut::<Atlas>();
    atlas.loaded = true;
    atlas.picked = Some(roof);
    app.update();
    app.world_mut().resource_mut::<Atlas>().loaded = false;
    assert_eq!(view(app).screen, Screen::Inside);
}

fn week(valley: bool, shown: usize, reverse: bool) -> Result<(), String> {
    let (plan, streets) = inputs(valley);
    let mut game = Game::routed(plan, streets, SEED)?;
    game.enable_routines(RoutineStage::Context)?;
    let mut cache = IndoorCache::default();
    let mut plan_now = None;
    let mut app = harness(Town(Session::new(plan, streets, SEED)?));
    let mut portraits = crate::landscape::Portraits::install(&mut app, reverse);
    act(&mut app, Intent::Shown(shown));
    assert_eq!(view(&app).shown, shown);
    portraits.verify(app.world(), game.world(), game.active(), shown);
    for tick in 0..7 * TICKS_PER_DAY {
        match tick {
            0 | 27 | 34 | 73 => {
                let home = if tick == 34 { 7 } else { SUGGESTED };
                if tick == 0 {
                    first_entry(&mut app, home);
                } else {
                    act(&mut app, Intent::Enter(home));
                }
                game.select(home)?;
            }
            _ if tick % TICKS_PER_DAY == 16 => {
                let home = (tick as usize * 17 + 5) % 250;
                act(&mut app, Intent::Enter(home));
                game.select(home)?;
            }
            _ => {}
        }
        if tick % TICKS_PER_DAY == 18 {
            let goal = if tick / TICKS_PER_DAY % 2 == 0 {
                rustcity::Priority::Together
            } else {
                rustcity::Priority::Breakfast
            };
            act(&mut app, Intent::Order(Action::Priority(goal)));
            game.set_priority(goal)?;
        }
        if tick == 27 {
            act(&mut app, Intent::Order(Action::Bike));
            game.buy_bike()?;
            let choice = Activity::Shower;
            act(&mut app, Intent::Order(Action::Plan(0, choice)));
            plan_now = Some(game.plan(0, choice)?);
            act(&mut app, Intent::Follow(1));
        }
        if tick % TICKS_PER_DAY == 19 {
            act(&mut app, Intent::Order(Action::OnTime(1)));
            game.on_time(1)?;
        }
        act(&mut app, Intent::Step(1));
        game.tick_planned(&mut cache, plan_now.as_mut(), None)?;
        if plan_now.as_ref().is_some_and(|p| p.expired(tick + 1)) {
            plan_now = None;
        }
        let w = game.world();
        let s = town(&app);
        assert_eq!(crossing(&app).tick, tick + 1);
        assert_eq!(s.active(), game.active());
        assert!(
            s.world() == w,
            "valley={valley} shown={shown} reverse={reverse} tick={tick}"
        );
        assert_eq!(s.pending(s.active()), plan_now.as_ref());
        portraits.verify(app.world(), w, game.active(), shown);
        if w.tick % TICKS_PER_DAY == 0 {
            assert!(s.game_bytes() == game.save());
            w.audit()?;
        }
    }
    println!(
        "Bevy parity valley={valley} projected={shown} reversed={reverse} ticks={}",
        game.world().tick
    );
    Ok(())
}

#[test]
fn same_week_with_zero_two_and_all_projections_in_either_mapping() -> Result<(), String> {
    for valley in [false, true] {
        for shown in [0, 2, 500] {
            for reverse in [false, true] {
                week(valley, shown, reverse)?;
            }
        }
    }
    Ok(())
}

#[test]
fn old_clicks_and_deferred_steps_do_not_cross_homes_or_scenes() -> Result<(), String> {
    let mut app = harness(first_view(false)?);
    let opening = town(&app).save();
    for bad in [
        Intent::Step(0),
        Intent::Step(97),
        Intent::Pace(3),
        Intent::Order(Action::Bike),
        Intent::Enter(250),
        Intent::Focus(250),
        Intent::Follow(2),
        Intent::Shown(10),
    ] {
        act(&mut app, bad);
        assert_eq!(town(&app).save(), opening);
        assert_eq!(view(&app).pace, 0);
        assert!(!view(&app).notice.is_empty());
    }
    act(&mut app, Intent::Enter(SUGGESTED));
    let selected = town(&app).save();
    for intent in [
        Intent::Member(0),
        Intent::Follow(1),
        Intent::Fly,
        Intent::Focus(7),
    ] {
        act(&mut app, intent);
        assert_eq!(selected, town(&app).save());
    }
    assert_eq!(view(&app).marker, 7);
    assert_eq!(view(&app).overview, 1);
    assert_eq!(view(&app).focus, 1);
    send(&mut app, Intent::Enter(7));
    act(&mut app, Intent::Order(Action::Bike));
    assert_eq!(town(&app).active(), 7);
    assert!(town(&app).world().households.iter().all(|h| !h.bike));
    send(&mut app, Intent::Step(1));
    act(&mut app, Intent::Step(1));
    assert_eq!(town(&app).world().tick, FIRST_VIEW + 1);
    act(&mut app, Intent::Member(0));
    assert_eq!(view(&app).member, 0);
    let before = town(&app).save();
    #[cfg(not(feature = "local-scenes"))]
    {
        act(&mut app, Intent::Switch);
        assert_eq!(town(&app).save(), before);
        assert_eq!(view(&app).generation, 1);
        assert!(!view(&app).valley);
        assert_eq!(view(&app).member, 0);
    }
    #[cfg(feature = "local-scenes")]
    {
        send(&mut app, Intent::Switch);
        act(&mut app, Intent::Step(1));
        assert_eq!(town(&app).world().tick, FIRST_VIEW);
        assert_eq!(view(&app).generation, 2);
        assert!(view(&app).valley);
        assert_eq!(view(&app).member, 1);
        act(&mut app, Intent::Enter(4));
        let second = town(&app).save();
        act(&mut app, Intent::Switch);
        assert_eq!(town(&app).save(), before);
        assert_eq!(view(&app).generation, 3);
        assert_eq!(crossing(&app).fraction, 1.);
        assert_eq!(view(&app).member, 0);
        act(&mut app, Intent::Enter(7));
        assert_eq!(view(&app).member, 0);
        act(&mut app, Intent::Switch);
        assert_eq!(town(&app).save(), second);
        assert_eq!(view(&app).member, 1);
    }
    Ok(())
}

#[test]
fn manual_frames_keep_all_hitched_quarters_and_interpolate_only_measured_offsets()
-> Result<(), String> {
    let mut app = harness(first_view(false)?);
    act(&mut app, Intent::Enter(SUGGESTED));
    let id = 2 * town(&app).active() + 1;
    act(&mut app, Intent::Step(5));
    act(&mut app, Intent::Follow(1));
    assert_eq!(town(&app).world().tick, 32);
    let before = town(&app).world().road_offset_100um(id).unwrap();
    act(&mut app, Intent::Pace(1));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(4)));
    app.update();
    assert_eq!(crossing(&app).tick, 33);
    assert_eq!(crossing(&app).from[id], before);
    assert_eq!(crossing(&app).fraction, 0.);
    let after = town(&app).game_bytes();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(2)));
    app.update();
    assert_eq!(crossing(&app).fraction, 0.5);
    assert!(town(&app).game_bytes() == after);
    act(&mut app, Intent::Pace(0));
    assert_eq!(crossing(&app).fraction, 1.);
    assert_eq!(
        crossing(&app).from[id],
        town(&app).world().road_offset_100um(id).unwrap()
    );
    act(&mut app, Intent::Pace(2));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(3)));
    app.update();
    assert_eq!(town(&app).world().tick, 37);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    app.update();
    app.update();
    assert_eq!(town(&app).world().tick, 43);
    Ok(())
}

#[test]
fn changing_speed_keeps_elapsed_work_and_pausing_keeps_accepted_requests() -> Result<(), String> {
    let delta = |a: &mut App, ms: u64| {
        a.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            ms,
        )));
    };
    for valley in [false, true] {
        let (plan, streets) = inputs(valley);
        let mut app = harness(Town(Session::new(plan, streets, SEED)?));
        let mut direct = Session::new(plan, streets, SEED)?;
        let home = 7;
        act(&mut app, Intent::Enter(home));
        direct.order(direct.request(Action::Select(home)))?;
        act(&mut app, Intent::Pace(1));
        delta(&mut app, 2000);
        app.update();
        assert_eq!(town(&app).world().tick, 0);
        // Half a normal quarter plus half a fast quarter makes one.
        delta(&mut app, 150);
        act(&mut app, Intent::Pace(2));
        direct.tick()?;
        assert_eq!(town(&app).save(), direct.save());
        // Ten quarters arrive together. Four settle immediately.
        delta(&mut app, 3000);
        app.update();
        for _ in 0..4 {
            direct.tick()?;
        }
        assert_eq!(town(&app).save(), direct.save());
        // Lowering speed does not rescale existing work. Accept a plan
        // and process four more. Two uncommitted quarters remain.
        delta(&mut app, 0);
        send(&mut app, Intent::Pace(1));
        let order = Action::Plan(0, Activity::Shower);
        act(&mut app, Intent::Order(order));
        direct.order(direct.request(order))?;
        for _ in 0..4 {
            direct.tick()?;
        }
        assert_eq!(town(&app).save(), direct.save());
        assert!(town(&app).pending(home).is_some());
        act(&mut app, Intent::Pace(0));
        delta(&mut app, 5000);
        app.update();
        act(&mut app, Intent::Pace(2));
        delta(&mut app, 0);
        app.update();
        assert_eq!(town(&app).save(), direct.save());
        let restored = Town(Session::load(plan, streets, &town(&app).save())?);
        assert_eq!(restored.0.pending(home), direct.pending(home));
        let mut replay = harness(restored);
        for _ in 9..36 {
            act(&mut replay, Intent::Step(1));
            direct.tick()?;
            assert_eq!(town(&replay).save(), direct.save());
        }
        assert!(matches!(
            town(&replay).orders()[1].outcome(),
            Some(rustcity::play::PlanOutcome::Started(_))
        ));
    }
    Ok(())
}

#[test]
fn a_shared_roof_requires_the_current_typed_key_and_an_actual_resident() -> Result<(), String> {
    use crate::landscape::{Atlas, Roof};
    let mut app = harness(first_view(true)?);
    let w = town(&app).world();
    let key = w
        .households
        .iter()
        .map(|h| &h.home.id)
        .find(|id| w.households.iter().filter(|h| h.home.id == **id).count() > 1)
        .unwrap()
        .clone();
    let roof = Roof {
        homes: w
            .households
            .iter()
            .enumerate()
            .filter(|(_, h)| h.home.id == key)
            .map(|(h, _)| h)
            .collect(),
        key,
        job: None,
        generation: view(&app).generation,
        tag: "house".into(),
    };
    let chosen = roof.homes[1];
    let mut atlas = Atlas::default();
    atlas.loaded = true;
    atlas.picked = Some(roof.clone());
    app.insert_resource(atlas);
    let choose = |app: &mut App, source: &Roof, home: usize| {
        app.world_mut().resource_scope(|w, mut inbox: Mut<Inbox>| {
            inbox.send_roof(w.resource::<View>(), w.resource::<Town>(), source, home);
        });
    };
    let original = town(&app).save();
    // A journal link or an old shortcut cannot open a first home by ID.
    for action in [
        Intent::Enter(chosen),
        Intent::Order(Action::Select(chosen)),
        Intent::Visit(2 * chosen),
    ] {
        act(&mut app, action);
        assert_eq!(town(&app).save(), original);
        assert!(view(&app).notice.contains("roof"));
    }
    let mut old = roof.clone();
    old.generation -= 1;
    choose(&mut app, &old, chosen);
    app.update();
    assert_eq!(town(&app).save(), original);
    choose(&mut app, &roof, chosen);
    app.world_mut().resource_mut::<Atlas>().clear();
    app.update();
    assert_eq!(town(&app).save(), original);
    let mut wrong = roof.clone();
    let id = roof.key.rsplit('/').next().unwrap();
    let other = if roof.key.contains("/way/") {
        "relation"
    } else {
        "way"
    };
    wrong.key = format!("osm/{other}/{id}");
    app.world_mut().resource_mut::<Atlas>().picked = Some(wrong.clone());
    choose(&mut app, &wrong, chosen);
    app.update();
    assert_eq!(town(&app).save(), original);
    app.world_mut().resource_mut::<Atlas>().picked = Some(roof.clone());
    let other_home = (0..250).find(|h| !roof.homes.contains(h)).unwrap();
    choose(&mut app, &roof, other_home);
    app.update();
    assert_eq!(town(&app).save(), original);
    choose(&mut app, &roof, chosen);
    app.update();
    assert_eq!(town(&app).active(), chosen);
    assert_eq!(view(&app).screen, Screen::Inside);
    assert!(app.world().resource::<Atlas>().picked.is_none());
    Ok(())
}

//! Exercise the real glTF load, scene joins, motion, roster-closed street
//! actors, keyboard dispatcher and in-place save restoration without a GPU.
//! A separate roof test uses the same ray caster as the client. Check
//! pointer input and rendered pixels separately in the running builds.
mod roofs;
use super::*;
use crate::{
    host::{Inbox, Intent, Play},
    storage::Preview,
};
use bevy::{
    gltf::GltfPlugin, mesh::MeshPlugin, time::TimeUpdateStrategy,
    world_serialization::WorldSerializationPlugin,
};
use rustcity::{
    Activity,
    play::{Action, Session},
};
use std::{
    fs,
    os::unix::fs::DirBuilderExt,
    path::Path,
    time::{Duration, Instant},
};

fn start(valley: bool, street: bool) -> Result<App, String> {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(Town::open(valley)?)
        .add_plugins(Play);
    if street {
        app.add_plugins((
            AssetPlugin::default(),
            WorldSerializationPlugin,
            MeshPlugin,
            GltfPlugin::default(),
            TransformPlugin,
            bevy::camera::visibility::VisibilityPlugin,
            bevy::camera::CameraProjectionPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_resource::<Atlas>()
        .init_resource::<motion::Frame>()
        .add_systems(Startup, (figures::setup, roster::setup))
        .add_systems(
            Update,
            (scene::sync, motion::project, figures::show, roster::enabled)
                .chain()
                .in_set(crate::host::Stage::Present),
        )
        .add_observer(scene::ready);
        crate::inputs::install(&mut app);
        crate::hud::test_keyboard(&mut app);
    }
    app.finish();
    app.cleanup();
    if street {
        let limit = Instant::now() + Duration::from_secs(90);
        loop {
            app.update();
            let atlas = app.world().resource::<Atlas>();
            if let Some(error) = &atlas.error {
                return Err(error.clone());
            }
            if atlas.loaded {
                break;
            }
            assert!(Instant::now() < limit, "scene did not load");
            std::thread::yield_now();
        }
    }
    Ok(app)
}

fn s(app: &App) -> &Session {
    &app.world().resource::<Town>().0
}

fn queue(app: &mut App, intent: Intent) {
    app.world_mut()
        .resource_scope(|world, mut inbox: Mut<Inbox>| {
            inbox.send(world.resource::<View>(), world.resource::<Town>(), intent);
        });
}

fn act(app: &mut App, intent: Intent) {
    queue(app, intent);
    app.update();
}

fn keyboard(app: &mut App, keys: &[KeyCode]) {
    for &k in keys {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(k);
    }
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

fn enter(app: &mut App, home: usize) {
    let atlas = app.world().resource::<Atlas>();
    let w = s(app).world();
    let key = &w.households[home].home.id;
    assert!(atlas.surfaces.values().any(|k| k == key));
    let roof = atlas
        .catalog
        .roof(key, w, app.world().resource::<View>().generation)
        .unwrap();
    app.world_mut().resource_scope(|w, mut inbox: Mut<Inbox>| {
        inbox.send_roof(w.resource::<View>(), w.resource::<Town>(), &roof, home);
    });
    app.world_mut().resource_mut::<Atlas>().picked = Some(roof);
    app.update();
}

fn checkpoint(app: &mut App, dir: &Path, intent: Intent) {
    app.world_mut().resource_scope(|w, mut inbox: Mut<Inbox>| {
        let view = w.resource::<View>();
        inbox.confirm(
            view,
            w.resource::<Town>(),
            intent,
            Preview::isolated(view.valley, dir),
        );
    });
    if matches!(intent, Intent::Load(_)) {
        // Input from the old scene cannot follow a load into the new town.
        queue(app, Intent::Step(1));
    }
    app.update();
}

fn same(street: &App, empty: &App, direct: &Session) {
    assert!(street.world().resource::<Atlas>().loaded);
    assert!(!street.world().resource::<roster::Roster>().open);
    assert!(!empty.world().contains_resource::<Atlas>());
    for app in [street, empty] {
        let session = s(app);
        assert_eq!(session.active(), direct.active());
        assert!(session.world() == direct.world());
        assert!(session.save() == direct.save());
        assert_eq!(session.orders(), direct.orders());
        assert!(session.day(0) == direct.day(0));
        for h in 0..direct.world().households.len() {
            assert_eq!(session.minutes(h), direct.minutes(h));
            assert_eq!(session.pending(h), direct.pending(h));
        }
    }
}

fn actor(app: &mut App, id: usize) -> Vec3 {
    let view = app.world().resource::<View>();
    assert_eq!(view.screen, crate::host::Screen::Follow);
    assert_eq!(s(app).active() * 2 + view.member, id);
    assert_eq!(app.world().resource::<motion::Frame>().following, Some(id));
    let offset = s(app).world().road_offset_100um(id).unwrap();
    let path = s(app).world().road_trip(id).unwrap();
    let xz = data::metres(path.point_at_100um(offset).unwrap());
    let feet = figures::proof::position(app.world_mut(), id);
    assert!(feet.is_finite() && feet.xz().distance(xz) < 0.001);
    feet
}

fn commute(valley: bool, dir: &Path) -> Result<(), String> {
    let mut street = start(valley, true)?;
    let mut empty = start(valley, false)?;
    let mut direct = Town::open(valley)?.0;
    let home = street.world().resource::<View>().marker;
    let id = 2 * home + 1;
    let other = direct
        .world()
        .residents
        .iter()
        .find(|p| p.household != home && p.job == direct.world().residents[id - 1].job)
        .unwrap()
        .household;
    let root = street.world().resource::<Atlas>().root.unwrap();
    enter(&mut street, home);
    act(&mut empty, Intent::Enter(home));
    direct.order(direct.request(Action::Select(home)))?;
    same(&street, &empty, &direct);
    keyboard(&mut street, &[KeyCode::Space]);
    assert_eq!(street.world().resource::<View>().pace, 1);
    keyboard(&mut street, &[KeyCode::Space, KeyCode::KeyB]);
    assert_eq!(street.world().resource::<View>().pace, 0);
    same(&street, &empty, &direct);
    keyboard(&mut street, &[KeyCode::KeyB]);
    act(&mut empty, Intent::Order(Action::Bike));
    direct.order(direct.request(Action::Bike))?;
    let task = Action::Plan(0, Activity::Shower);
    direct.order(direct.request(task))?;
    for app in [&mut street, &mut empty] {
        act(app, Intent::Order(task));
        act(app, Intent::Follow(1));
    }
    same(&street, &empty, &direct);
    let mut start = None;
    for t in 28..=84 {
        keyboard(&mut street, &[KeyCode::Period]);
        act(&mut empty, Intent::Step(1));
        direct.tick()?;
        assert_eq!(direct.world().tick, t);
        same(&street, &empty, &direct);
        if t == 32 {
            start = Some(actor(&mut street, id));
        }
        if t == 33 {
            let mid = actor(&mut street, id);
            assert!(mid.distance(start.unwrap()) > 1.);
            assert!(direct.pending(home).is_some());
            let generation = street.world().resource::<View>().generation;
            checkpoint(&mut street, dir, Intent::Save);
            assert_eq!(
                Preview::isolated(valley, dir).text?.as_deref(),
                Some(direct.save().as_str())
            );
            // Retain a current roof pick until load. With no intervening
            // orders or ticks, only the old generation makes the step stale.
            act(&mut street, Intent::Fly);
            let key = &direct.world().households[other].home.id;
            let mut atlas = street.world_mut().resource_mut::<Atlas>();
            atlas.picked = Some(atlas.catalog.roof(key, direct.world(), generation).unwrap());
            assert!(atlas.picked.as_ref().unwrap().homes.contains(&other));
            checkpoint(&mut street, dir, Intent::Load(1));
            let current = street.world().resource::<View>();
            assert_eq!(current.generation, generation + 1);
            assert!(current.notice.contains("out of date"));
            let atlas = street.world().resource::<Atlas>();
            assert!(atlas.picked.is_none() && atlas.matches(current));
            assert_eq!(atlas.root, Some(root));
            same(&street, &empty, &direct);
            keyboard(&mut street, &[KeyCode::KeyF]);
            assert_eq!(actor(&mut street, id), mid);
            act(&mut street, Intent::Enter(other));
            act(&mut street, Intent::Step(1));
            assert_eq!(s(&street).active(), other);
            assert_eq!(s(&street).world().tick, t + 1);
            checkpoint(&mut street, dir, Intent::Load(0));
            let view = street.world().resource::<View>();
            assert_eq!(view.member, 0);
            assert_eq!(
                (view.generation, view.pace, view.screen),
                (generation + 2, 0, crate::host::Screen::Inside)
            );
            assert!(view.notice.contains("out of date"));
            let atlas = street.world().resource::<Atlas>();
            assert_eq!(atlas.root, Some(root));
            assert!(atlas.picked.is_none() && atlas.matches(view));
            same(&street, &empty, &direct);
            keyboard(&mut street, &[KeyCode::Digit2]);
            keyboard(&mut street, &[KeyCode::KeyF]);
            assert_eq!(actor(&mut street, id), mid);
        }
        if t == 34 || t == 67 {
            let select = if t == 34 { other } else { home };
            for app in [&mut street, &mut empty] {
                act(app, Intent::Enter(select));
                act(app, Intent::Follow(1));
            }
            direct.order(direct.request(Action::Select(select)))?;
            same(&street, &empty, &direct);
        }
    }
    println!(
        "Matched loaded street, unloaded schedule and direct session for both households, ticks 27..=84, valley={valley}"
    );
    Ok(())
}

#[test]
fn loaded_street_and_no_scene_match_through_a_live_restore() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("rustcity-street-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    for valley in [false, true] {
        commute(valley, &dir)?;
    }
    for file in fs::read_dir(&dir).unwrap() {
        fs::remove_file(file.unwrap().path()).unwrap();
    }
    fs::remove_dir(dir).unwrap();
    Ok(())
}

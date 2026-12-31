//! Check the marker, projection, visibility and nearest hit together.
use super::*;
use bevy::camera::RenderTargetInfo;

const SIZE: UVec2 = UVec2::new(1152, 720);

fn flight_camera(w: &mut World) -> Entity {
    let config = w.resource::<Atlas>().catalog.settings.unwrap();
    let mut lens = camera::projection(config);
    lens.update(SIZE.x as f32, SIZE.y as f32);
    let mut eye = Camera::default();
    // In a window the renderer supplies these values.
    eye.computed.target_info = Some(RenderTargetInfo {
        physical_size: SIZE,
        scale_factor: 1.,
    });
    eye.computed.clip_from_view = lens.get_clip_from_view();
    w.spawn((FlightCamera, eye, lens, Transform::IDENTITY)).id()
}

fn aim(w: &mut World, eye: Entity, home: usize) {
    w.resource_mut::<View>().marker = home;
    w.resource_mut::<Atlas>().clear();
    let atlas = w.resource::<Atlas>();
    let config = atlas.catalog.settings.unwrap();
    let key = &w.resource::<Town>().0.world().households[home].home.id;
    let offset = camera::framing(SIZE.as_vec2(), config.fov);
    let mut pose = camera::focus(&atlas.catalog.sites[key], offset);
    camera::clamp(&mut pose, atlas, config);
    *w.get_mut::<Transform>(eye).unwrap() = pose;
}

// Insert a test surface between the eye and the same marked roof. The
// previous hit must be cleared even though the marker has not changed.
fn block(w: &mut World, eye: Entity) -> Entity {
    let atlas = w.resource::<Atlas>();
    let roof = atlas.picked.as_ref().unwrap();
    let point = atlas.catalog.sites[&roof.key].peak;
    let from = w.get::<Transform>(eye).unwrap().translation;
    let pose = Transform::from_translation(from.lerp(point, 0.1));
    let mesh = w
        .resource_mut::<Assets<Mesh>>()
        .add(Cuboid::from_length(2.));
    let entity = w.spawn((Mesh3d(mesh), pose, RayCastBackfaces)).id();
    w.resource_mut::<Atlas>()
        .surfaces
        .insert(entity, "Terrain".into());
    entity
}

fn check_hit(
    In((home, blocker)): In<(usize, Option<Entity>)>,
    mut atlas: ResMut<Atlas>,
    mut rays: MeshRayCast,
    eye: Single<(&Camera, &GlobalTransform), With<FlightCamera>>,
    town: Res<Town>,
    view: Res<View>,
) {
    assert_eq!(view.marker, home);
    let (camera, pose) = *eye;
    let pixel = marker::keyboard_target(camera, pose, &atlas, &town, &view)
        .unwrap_or_else(|| panic!("Marker for home {home} fell outside the viewport"));
    if let Some(entity) = blocker {
        let ray = camera.viewport_to_world(pose, pixel).unwrap();
        let options = MeshRayCastSettings::default();
        let hit = rays.cast_ray(ray, &options).first().unwrap();
        assert_eq!(hit.0, entity);
        assert!(atlas.picked.is_some());
        input::pick(&mut atlas, &mut rays, *eye, pixel, &town, &view);
        assert!(atlas.picked.is_none());
        return;
    }
    input::pick(&mut atlas, &mut rays, *eye, pixel, &town, &view);
    let roof = atlas
        .picked
        .as_ref()
        .unwrap_or_else(|| panic!("No roof at home {home}"));
    assert!(
        roof.key == town.0.world().households[home].home.id,
        "Wrong roof at home {home}"
    );
    assert!(
        roof.homes.contains(&home),
        "Home {home} missing from the hit"
    );
    assert_eq!(roof.generation, view.generation);
}

#[test]
fn every_residential_marker_hits_its_own_roof() -> Result<(), String> {
    for valley in [false, true] {
        let mut app = start(valley, true)?;
        let before = s(&app).world().clone();
        let save = s(&app).save();
        let eye = flight_camera(app.world_mut());
        let check = app.world_mut().register_system(check_hit);
        for home in 0..before.households.len() {
            aim(app.world_mut(), eye, home);
            app.update();
            app.world_mut()
                .run_system_with(check, (home, None))
                .unwrap();
            if home == 0 {
                let blocker = block(app.world_mut(), eye);
                app.update();
                app.world_mut()
                    .run_system_with(check, (home, Some(blocker)))
                    .unwrap();
                app.world_mut()
                    .resource_mut::<Atlas>()
                    .surfaces
                    .remove(&blocker);
                app.world_mut().despawn(blocker);
                app.update();
                app.world_mut()
                    .run_system_with(check, (home, None))
                    .unwrap();
            }
        }
        assert!(before == *s(&app).world());
        assert_eq!(save, s(&app).save());
    }
    Ok(())
}

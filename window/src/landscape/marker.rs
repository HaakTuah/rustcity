//! A screen-sized pin in 3D with its tip at the measured roof. It is
//! intentionally outside the pick filter; only real scene faces can hit.
use super::{Atlas, FlightCamera};
use crate::host::{Screen, Town, View};
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub(super) struct Pin {
    selected: bool,
}

fn anchor(atlas: &Atlas, town: &Town, view: &View) -> Option<Vec3> {
    let home = &town.0.world().households.get(view.marker)?.home;
    let key = atlas.picked.as_ref().map_or(home.id.as_str(), |b| &b.key);
    atlas.catalog.sites.get(key).map(|site| site.peak)
}

pub(super) fn keyboard_target(
    cam: &Camera,
    pose: &GlobalTransform,
    atlas: &Atlas,
    town: &Town,
    view: &View,
) -> Option<Vec2> {
    let screen = cam.logical_viewport_rect()?;
    let at = anchor(atlas, town, view)?;
    cam.world_to_viewport(pose, at)
        .ok()
        .filter(|p| screen.contains(*p))
}

fn shape(size: f32) -> Mesh {
    let r = size / 2.;
    let mut top = Mesh::from(Circle::new(r)).translated_by(Vec3::Y * 21.);
    let arrow = Triangle2d::new(
        Vec2::new(-0.87 * r, 21. - r * 0.48),
        Vec2::new(0., 21. - 1.57 * r),
        Vec2::new(0.87 * r, 21. - r * 0.48),
    );
    top.merge(&Mesh::from(arrow))
        .expect("the two pin parts are triangle lists");
    top
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let outline = meshes.add(shape(29.));
    let centre = meshes.add(shape(24.));
    let dot = meshes.add(Circle::new(5.5));
    for selected in [true, false] {
        let face = if selected {
            Color::srgb_u8(244, 82, 48)
        } else {
            Color::srgb_u8(255, 174, 29)
        };
        let parent = commands
            .spawn((Pin { selected }, Transform::IDENTITY, Visibility::Hidden))
            .id();
        for (mesh, color, y, z) in [
            (&outline, Color::srgb_u8(17, 51, 55), 0., 0.),
            (&centre, face, 0., 0.4),
            (&dot, Color::srgb_u8(255, 248, 227), 21., 0.8),
        ] {
            commands.spawn((
                ChildOf(parent),
                NotShadowCaster,
                Mesh3d(mesh.clone()),
                Transform::from_xyz(0., y, z),
                MeshMaterial3d(materials.add(StandardMaterial {
                    unlit: true,
                    base_color: color,
                    fog_enabled: false,
                    ..default()
                })),
            ));
        }
    }
}

pub(super) fn show(
    atlas: Res<Atlas>,
    view: Res<View>,
    town: Res<Town>,
    window: Single<&Window>,
    eye: Single<&Transform, With<FlightCamera>>,
    mut pins: Query<(&Pin, &mut Transform, &mut Visibility), Without<FlightCamera>>,
) {
    let at = (atlas.loaded && view.screen == Screen::Fly)
        .then(|| anchor(&atlas, &town, &view))
        .flatten();
    for (pin, mut transform, mut visibility) in &mut pins {
        let Some(hit) = at.filter(|_| pin.selected == atlas.picked.is_some()) else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let depth = (hit - eye.translation).dot(*eye.forward());
        if depth < 1. {
            *visibility = Visibility::Hidden;
            continue;
        }
        let Some(config) = atlas.catalog.settings else {
            *visibility = Visibility::Hidden;
            continue;
        };
        let pixel = 2. * depth * (config.fov / 2.).tan() / window.height().max(1.);
        let offset = (*eye.up() * 6. - *eye.forward() * 4.) * pixel;
        *transform = Transform::from_translation(hit + offset)
            .with_scale(Vec3::splat(pixel))
            .with_rotation(eye.rotation);
        *visibility = Visibility::Visible;
    }
}

//! Only the buildings between the camera and a traveller become translucent.
//! The original scene, picks, route and clock are untouched.
use super::{Atlas, FlightCamera, motion::Frame};
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

#[derive(Default)]
pub(super) struct Sight {
    root: Option<Entity>,
    changed: Vec<(Entity, Handle<StandardMaterial>)>,
    glass: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
}

fn between(
    rays: &mut MeshRayCast,
    eye: Vec3,
    feet: Vec3,
    building: &impl Fn(Entity) -> bool,
) -> HashSet<Entity> {
    let settings = MeshRayCastSettings::default()
        .with_visibility(RayCastVisibility::Any)
        .with_filter(building)
        .never_early_exit();
    let mut blocked = HashSet::default();
    for height in [0.16, 0.92, 1.68] {
        let to_person = feet + height * Vec3::Y - eye;
        let Ok(direction) = Dir3::new(to_person) else {
            continue;
        };
        let ray = Ray3d::new(eye, direction);
        for (entity, hit) in rays.cast_ray(ray, &settings) {
            if hit.distance < to_person.length() {
                blocked.insert(*entity);
            }
        }
    }
    blocked
}

impl Sight {
    fn update(
        &mut self,
        mut blocked: HashSet<Entity>,
        root: Option<Entity>,
        meshes: &mut Query<&mut MeshMaterial3d<StandardMaterial>>,
        assets: &mut Assets<StandardMaterial>,
    ) {
        if self.root != root {
            self.glass.clear();
            self.root = root;
        }
        self.changed.retain(|(entity, original)| {
            if blocked.remove(entity) {
                return true;
            }
            if let Ok(mut material) = meshes.get_mut(*entity) {
                material.0 = original.clone();
            }
            false
        });
        for entity in blocked {
            let Ok(mut mat) = meshes.get_mut(entity) else {
                continue;
            };
            let Some(original) = assets.get(&mat.0) else {
                continue;
            };
            let mut copy = original.clone();
            copy.alpha_mode = AlphaMode::Blend;
            copy.base_color = copy.base_color.with_alpha(0.12);
            let faded = self
                .glass
                .entry(mat.0.id())
                .or_insert_with(|| assets.add(copy));
            self.changed.push((entity, mat.0.clone()));
            mat.0 = faded.clone();
        }
    }
}

pub(super) fn show(
    mut sight: Local<Sight>,
    camera: Single<&Transform, With<FlightCamera>>,
    frame: Res<Frame>,
    atlas: Res<Atlas>,
    mut rays: MeshRayCast,
    mut meshes: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut assets: ResMut<Assets<StandardMaterial>>,
) {
    let blocked = match frame
        .following
        .and_then(|i| frame.people.get(i).copied().flatten())
    {
        Some(p) if atlas.loaded && frame.count > 0 => {
            between(&mut rays, camera.translation, p.feet, &|e| {
                atlas
                    .surfaces
                    .get(&e)
                    .is_some_and(|k| atlas.catalog.sites.contains_key(k))
            })
        }
        _ if sight.changed.is_empty() => return,
        _ => HashSet::default(),
    };
    sight.update(blocked, atlas.root, &mut meshes, &mut assets);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{camera::primitives::Aabb, ecs::system::SystemState};

    #[test]
    fn only_intervening_buildings_fade_even_with_a_shared_material() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let mut assets = Assets::<StandardMaterial>::default();
        let opaque = assets.add(StandardMaterial::default());
        let mut geometry = Assets::<Mesh>::default();
        let shape = geometry.add(Cuboid::new(2., 4., 2.));
        let world = app.world_mut();
        world.insert_resource(geometry);
        let [front, second, behind, ground] = [7., 4., -3., 10.].map(|z| {
            world
                .spawn((
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(opaque.clone()),
                    GlobalTransform::from_translation(Vec3::new(0., 1., z)),
                    Visibility::Inherited,
                    Aabb {
                        center: Vec3A::ZERO,
                        half_extents: Vec3A::new(1., 2., 1.),
                    },
                ))
                .id()
        });
        let mut state =
            SystemState::<(MeshRayCast, Query<&mut MeshMaterial3d<StandardMaterial>>)>::new(world);
        let (mut rays, mut meshes) = state.get_mut(world).unwrap();
        let mut sight = Sight::default();
        for _ in 0..2 {
            let hit = between(&mut rays, Vec3::new(0., 1., 15.), Vec3::ZERO, &|e| {
                e != ground
            });
            assert_eq!(hit.len(), 2);
            sight.update(hit, Some(front), &mut meshes, &mut assets);
            for id in [front, second] {
                let handle = &meshes.get(id).unwrap().0;
                assert_ne!(handle, &opaque);
                assert_eq!(assets.get(handle).unwrap().alpha_mode, AlphaMode::Blend);
            }
            assert_eq!(meshes.get(behind).unwrap().0, opaque);
            assert_eq!(meshes.get(ground).unwrap().0, opaque);
            assert_eq!(sight.glass.len(), 1);
        }
        sight.update(HashSet::default(), None, &mut meshes, &mut assets);
        assert!(sight.changed.is_empty() && sight.glass.is_empty());
        for id in [front, second] {
            assert_eq!(meshes.get(id).unwrap().0, opaque);
        }
    }
}

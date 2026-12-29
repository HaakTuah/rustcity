//! Scene 0 in the supplied glTF has one named node per place, each with
//! exactly one nonindexed mesh primitive. Bind the raycast *primitive*, never
//! its label or a guessed prefix, to the matching parent and manifest row.
use super::{
    Atlas, Ground,
    data::{Catalog, Check},
    profile::BAD_JOIN,
};
use crate::host::{Town, View};
use bevy::{
    ecs::system::SystemParam, gltf::GltfMeshName, platform::collections::HashSet, prelude::*,
    world_serialization::WorldInstanceReady,
};

const MISSING: &str = "Could not load the local 3D scene. Check the map files.";
const MISMATCH: &str = "Buildings in the 3D model do not match this city's map.";

pub(super) fn sync(
    mut commands: Commands,
    view: Res<View>,
    town: Res<Town>,
    assets: Res<AssetServer>,
    roots: Query<&WorldAssetRoot>,
    mut atlas: ResMut<Atlas>,
) {
    if atlas.matches(&view) {
        if !atlas.loaded
            && atlas.error.is_none()
            && let Some(root) = atlas.root.and_then(|e| roots.get(e).ok())
            && (assets.load_state(root.0.id()).is_failed()
                || assets
                    .recursive_dependency_load_state(root.0.id())
                    .is_failed())
        {
            atlas.fail(MISSING);
        }
        return;
    }
    // A replay of the same seed on this compiled map has exactly the
    // same assignments, mesh primitives, routes and height samples.
    // Keep the verified geometry live but invalidate every old hit.
    if atlas.loaded
        && atlas.error.is_none()
        && atlas
            .generation
            .is_some_and(|(_, valley)| valley == view.valley)
        && atlas.scene_seed == Some(town.0.world().seed)
        && atlas.root.is_some_and(|root| roots.contains(root))
    {
        atlas.clear();
        atlas.generation = Some((view.generation, view.valley));
        report(&atlas, &view);
        return;
    }
    if let Some(e) = atlas.root {
        commands.entity(e).despawn();
    }
    *atlas = Atlas {
        generation: Some((view.generation, view.valley)),
        scene_seed: Some(town.0.world().seed),
        ..default()
    };
    let files = match crate::inputs::files(view.valley) {
        Ok(files) => files,
        Err(e) => return atlas.fail(e),
    };
    if town.0.world().map.mapped_name() != Some(files.city) {
        return atlas.fail(BAD_JOIN);
    }
    let catalog = match Catalog::read(files.labels, files.streets, town.0.world()) {
        Ok(data) => data,
        Err(e) => return atlas.fail(e),
    };
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(files.scene));
    atlas.root = Some(
        commands
            .spawn((WorldAssetRoot(scene), Visibility::Hidden))
            .id(),
    );
    atlas.catalog = catalog;
}

#[derive(SystemParam)]
pub(super) struct Geometry<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    primitives: Query<
        'w,
        's,
        (
            Option<&'static GltfMeshName>,
            &'static Mesh3d,
            &'static ChildOf,
            &'static Transform,
        ),
    >,
    parents: Query<'w, 's, (&'static Name, &'static Transform)>,
    ancestry: Query<'w, 's, (&'static Transform, Option<&'static ChildOf>)>,
    meshes: Res<'w, Assets<Mesh>>,
}

// A transform above a named site would move the meshes away from their routes.
pub(super) fn aligned(
    ancestry: &Query<(&Transform, Option<&ChildOf>)>,
    site: Entity,
    root: Entity,
) -> Check<()> {
    let (_, Some(parent)) = ancestry.get(site).map_err(|_| MISMATCH)? else {
        return Err(MISMATCH);
    };
    let mut group = parent.parent();
    loop {
        let (transform, above) = ancestry.get(group).map_err(|_| MISMATCH)?;
        if *transform != Transform::IDENTITY {
            return Err(MISMATCH);
        }
        if group == root {
            return if above.is_none() {
                Ok(())
            } else {
                Err(MISMATCH)
            };
        }
        group = above.ok_or(MISMATCH)?.parent();
    }
}

impl Geometry<'_, '_> {
    fn index(&self, atlas: &mut Atlas, root: Entity) -> Check<()> {
        let config = atlas.catalog.settings.ok_or(MISMATCH)?;
        let mut names = HashSet::<&str>::default();
        let mut ground = Ground::default();
        for entity in self.children.iter_descendants(root) {
            let Ok((key, handle, parent, local)) = self.primitives.get(entity) else {
                continue;
            };
            let key = key.ok_or(MISMATCH)?;
            aligned(&self.ancestry, parent.parent(), root)?;
            let (name, transform) = self.parents.get(parent.parent()).map_err(|_| MISMATCH)?;
            let name = name.as_str();
            if name != key.0 || !names.insert(name) || *local != Transform::IDENTITY {
                return Err(MISMATCH);
            }
            let mesh = self.meshes.get(&handle.0).ok_or(MISSING)?;
            let origin = atlas
                .catalog
                .sites
                .get(name)
                .map_or(Vec3::ZERO, |s| s.origin);
            if *transform != Transform::from_translation(origin) {
                return Err(MISMATCH);
            }
            match name {
                "Water" => ground.water(mesh, config.extent)?,
                "Terrain" | "Roads" => ground.terrain(mesh)?,
                _ => ground.building(mesh, atlas.catalog.sites.get_mut(name).ok_or(MISMATCH)?)?,
            }
            atlas.surfaces.insert(entity, name.into());
        }
        if !names.contains("Terrain")
            || !names.contains("Water")
            || names.contains("Roads") != config.roads
            || names.len() != atlas.catalog.sites.len() + 2 + usize::from(config.roads)
        {
            return Err(MISMATCH);
        }
        ground.validate(config)?;
        atlas.ground = ground;
        Ok(())
    }
}

pub(super) fn ready(
    event: On<WorldInstanceReady>,
    mut commands: Commands,
    mut atlas: ResMut<Atlas>,
    view: Res<View>,
    geometry: Geometry,
) {
    if atlas.root != Some(event.entity) || !atlas.matches(&view) || atlas.error.is_some() {
        return;
    }
    atlas.clear();
    atlas.surfaces.clear();
    if let Err(e) = geometry.index(&mut atlas, event.entity) {
        commands.entity(event.entity).insert(Visibility::Hidden);
        return atlas.fail(e);
    }
    for (&id, name) in &atlas.surfaces {
        if !name.starts_with("osm/") {
            commands.entity(id).insert(bevy::light::NotShadowCaster);
        }
        // The source material is double-sided, including the back of a roof.
        commands.entity(id).insert(RayCastBackfaces);
    }
    commands.entity(event.entity).insert(Visibility::Inherited);
    atlas.loaded = true;
    report(&atlas, &view);
}

fn report(atlas: &Atlas, view: &View) {
    info!(
        "RUSTCITY_SCENE generation={} valley={} buildings={} routes={} bridges={} cautions={}",
        view.generation,
        view.valley,
        atlas.catalog.sites.len(),
        atlas.catalog.routes.len(),
        atlas.catalog.routes.iter().filter(|r| r.bridge()).count(),
        atlas.catalog.routes.iter().filter(|r| r.caution()).count()
    );
}

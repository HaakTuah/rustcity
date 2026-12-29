//! A fictional home. The floor and each occupied cell come from the same
//! routine as headless play. The cutaway is one projection of that routine.
mod furnishings;
mod people;
mod textiles;

use crate::host::{Screen, Stage, Town, View};
use crate::landscape::FlightCamera;
use crate::wardrobe::{STYLES, colour};
use bevy::{
    camera::{ScalingMode, visibility::RenderLayers},
    light::CascadeShadowConfigBuilder,
    prelude::*,
};
use std::collections::HashMap;

pub struct Room;

impl Plugin for Room {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build).add_systems(
            Update,
            (frame, people::place, textiles::dress).in_set(Stage::Present),
        );
    }
}

#[derive(Component)]
struct House;

const INTERIOR: RenderLayers = RenderLayers::layer(1);
pub(crate) const SIDEBAR: f32 = 386.;
const BASE: u32 = 0x153d43;
const OAK: u32 = 0xba7648;
const HONEY: u32 = 0xeeb872;
const WALNUT: u32 = 0x6e4236;
const TRIM: u32 = 0x293940;
const LINEN: u32 = 0xffefc8;
const SEA: u32 = 0x237476;
const SAGE: u32 = 0x92b5a6;
const SKY: u32 = 0xafe3e4;
const RED: u32 = 0xc74833;
const SALMON: u32 = 0xf28a5e;
const MUSTARD: u32 = 0xffb638;
const INK: u32 = 0x1a292c;
const BRASS: u32 = 0xb07a39;
const MILK: u32 = 0xfff9e5;
const LIGHT: u32 = 0xffdd8a;

#[derive(Clone, Copy)]
enum Shape {
    Block,
    Disc,
    Ball,
    Taper,
}
use Shape::*;

// One mesh for each primitive and one material per paint for Bevy instancing.
struct Model<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    paints: &'a mut Assets<StandardMaterial>,
    palette: HashMap<u32, Handle<StandardMaterial>>,
    shapes: [Handle<Mesh>; 4],
    parent: Entity,
}

impl Model<'_, '_, '_> {
    fn part(&mut self, shape: Shape, rgb: u32, at: [f32; 3], size: [f32; 3], rotation: Quat) {
        let paint = self.palette.entry(rgb).or_insert_with(|| {
            self.paints.add(StandardMaterial {
                base_color: colour(rgb),
                perceptual_roughness: 0.85,
                reflectance: 0.18,
                unlit: matches!(rgb, SKY | LIGHT),
                ..default()
            })
        });
        self.commands.spawn((
            ChildOf(self.parent),
            INTERIOR,
            Mesh3d(self.shapes[shape as usize].clone()),
            MeshMaterial3d(paint.clone()),
            Transform {
                translation: at.into(),
                scale: size.into(),
                rotation,
            },
        ));
    }

    fn block(&mut self, rgb: u32, at: [f32; 3], size: [f32; 3]) {
        self.part(Block, rgb, at, size, Quat::IDENTITY);
    }
    fn disc(&mut self, rgb: u32, at: [f32; 3], size: [f32; 3]) {
        self.part(Disc, rgb, at, size, Quat::IDENTITY);
    }
    fn ball(&mut self, rgb: u32, at: [f32; 3], size: [f32; 3]) {
        self.part(Ball, rgb, at, size, Quat::IDENTITY);
    }
}

fn build(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let parent = commands
        .spawn((
            Name::new("Fictional cutaway"),
            House,
            INTERIOR,
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    let shapes = [
        meshes.add(Cuboid::default()),
        meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(16)),
        meshes.add(Sphere::new(0.5).mesh().uv(14, 9)),
        meshes.add(Cone::new(0.5, 1.).mesh().resolution(12)),
    ];
    let mut model = Model {
        commands: &mut commands,
        paints: &mut materials,
        palette: HashMap::new(),
        shapes,
        parent,
    };
    furnishings::assemble(&mut model);
    people::figures(&mut model);
    textiles::remember(&mut model);
    commands.spawn((
        ChildOf(parent),
        INTERIOR,
        DirectionalLight {
            color: Color::srgb(1., 0.9, 0.75),
            illuminance: 6800.,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 46.,
            ..default()
        }
        .build(),
        Transform::from_xyz(4., 9., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for x in [1.25, 9.5] {
        commands.spawn((
            ChildOf(parent),
            INTERIOR,
            PointLight {
                color: Color::srgb(1., 0.76, 0.47),
                intensity: 6200.,
                range: 5.,
                ..default()
            },
            Transform::from_xyz(x, 2.35, 3.95),
        ));
    }
}

type CameraView<'a> = (
    &'a mut Camera,
    &'a mut Transform,
    &'a mut Projection,
    &'a mut RenderLayers,
);

/// Keep the floor in the clear part of the viewport while the side journal is open.
fn frame(
    view: Res<View>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    camera: Single<CameraView, With<FlightCamera>>,
    mut house: Single<&mut Visibility, With<House>>,
    mut previous: Local<Option<(u64, Vec2)>>,
) {
    if view.screen != Screen::Inside {
        if previous.take().is_some() {
            **house = Visibility::Hidden;
        }
        return;
    }
    let size = window.size() / scale.0;
    let key = (view.generation, size);
    if *previous == Some(key) {
        return;
    }
    *previous = Some(key);
    **house = Visibility::Visible;
    let (mut cam, mut transform, mut projection, mut layers) = camera.into_inner();
    *layers = INTERIOR;
    cam.clear_color = colour(BASE).into();
    let space = size - Vec2::new(SIDEBAR + 36., 180.);
    let density = (space.x / 15.45).min(space.y / 12.).max(1.);
    *projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: size.y / density,
        },
        viewport_origin: Vec2::new((space.x / 2. + 12.) / size.x.max(1.), 0.485),
        ..OrthographicProjection::default_3d()
    }
    .into();
    let centre = Vec3::new(6., 0.86, 4.5);
    *transform =
        Transform::from_translation(centre + Vec3::new(5., 19., 19.)).looking_at(centre, Vec3::Y);
}

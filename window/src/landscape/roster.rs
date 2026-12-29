//! The town directory reuses the same 3D actors as the street. Portrait
//! positions are UI positions in an isolated camera layer. They never
//! enter the model, the terrain index, the picker or a saved game.
use super::figures::Commuter;
use crate::host::{Town, View};
use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::render_resource::TextureFormat,
};
use rustcity::Phase;

pub const COLUMNS: usize = 25;
pub const ROWS: usize = 10;
pub const WIDTH: f32 = 900.;
pub const HEIGHT: f32 = 300.;
pub(super) const LAYER: RenderLayers = RenderLayers::layer(2);

#[cfg_attr(test, derive(Default))]
#[derive(Resource)]
pub struct Roster {
    pub image: Handle<Image>,
    pub open: bool,
    pub(super) material: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(super) struct PortraitCamera;

pub(super) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // WebGL2 cannot reinterpret an unorm image through an sRGB view.
    // Keep one matching format from the render pass through UI sampling.
    let image = images.add(Image::new_target_texture(
        WIDTH as u32,
        HEIGHT as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.spawn((
        PortraitCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            is_active: false,
            clear_color: Color::srgb_u8(25, 52, 60).into(),
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        LAYER,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: WIDTH,
                height: HEIGHT,
            },
            ..OrthographicProjection::default_3d()
        }),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_xyz(0., 0., 200.),
    ));
    let material = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    commands.insert_resource(Roster {
        image,
        open: false,
        material,
    });
}

pub(super) fn enabled(roster: Res<Roster>, mut lens: Single<&mut Camera, With<PortraitCamera>>) {
    if lens.is_active != roster.open {
        lens.is_active = roster.open;
    }
}

/// Each row contains 25 pairs in stable household order. The two members
/// face inwards and the coat colour indicates their committed activity.
pub(super) fn portrait(id: usize, phase: Phase) -> (Transform, usize) {
    let home = id / 2;
    let side = if id % 2 == 0 { -1. } else { 1. };
    let col = (home % COLUMNS) as f32 + 0.5;
    let row = (home / COLUMNS) as f32 + 0.5;
    let x = WIDTH * (col / COLUMNS as f32 - 0.5) + side * 7.;
    let y = HEIGHT * (0.5 - row / ROWS as f32) - 12.5;
    let coat = match phase {
        Phase::Home => 0,
        Phase::Working(_) => 2,
        Phase::Outbound(_) | Phase::Inbound(_) => 1,
    };
    (
        Transform::from_xyz(x, y, 0.)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI - side * 0.24))
            .with_scale(Vec3::splat(13.)),
        coat,
    )
}

type Count = (u64, u32, usize, usize, usize);

/// Count portraits Bevy considers in view after culling. The graphical
/// check also inspects every occupied portrait in the resulting frame.
pub(super) fn count(
    roster: Res<Roster>,
    town: Res<Town>,
    view: Res<View>,
    actors: Query<(&ViewVisibility, &RenderLayers), With<Commuter>>,
    mut previous: Local<Option<Count>>,
) {
    if !roster.open {
        *previous = None;
        return;
    }
    let visible = actors
        .iter()
        .filter(|(v, l)| v.get() && l.intersects(&LAYER))
        .count();
    let s = &town.0;
    let now = (
        view.generation,
        s.world().tick,
        s.active(),
        view.shown,
        visible,
    );
    if *previous != Some(now) {
        info!(
            "RUSTCITY_RESIDENTS generation={} tick={} home={} requested={} in_view={}",
            now.0, now.1, now.2, now.3, now.4
        );
        *previous = Some(now);
    }
}

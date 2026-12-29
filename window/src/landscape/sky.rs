//! A soft horizon above the original water plane. Only the sky is unlit.
//! Keep the sun off indoor layers and skip extra terrain shadow passes.
use super::{FlightCamera, profile::Settings};
use crate::host::{Screen, View};
use bevy::{
    color::ColorToComponents,
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    prelude::*,
};

#[derive(Component)]
pub(super) struct Sky;

#[derive(Component)]
pub(super) struct Sun;

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lines: ResMut<GizmoConfigStore>,
) {
    lines.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 3.4;
    commands.spawn((
        Sun,
        DirectionalLight {
            color: Color::srgb_u8(255, 235, 207),
            illuminance: 7100.,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 128.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-0.62, 0.74, 0.43).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let mut sky = Sphere::new(32_000.).mesh().uv(40, 48);
    let positions = sky
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let low = horizon().to_linear();
    let high = Color::srgb_u8(70, 150, 209).to_linear();
    let colors = positions
        .iter()
        .map(|p| {
            let amount = (p[1] / 18_000.).clamp(0., 1.).sqrt();
            low.mix(&high, amount).to_f32_array()
        })
        .collect::<Vec<_>>();
    sky.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    commands.spawn((
        Sky,
        Mesh3d(meshes.add(sky)),
        NotShadowCaster,
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })),
    ));
}

pub(super) fn horizon() -> Color {
    Color::srgb_u8(219, 233, 225)
}

pub(super) fn air(config: Settings) -> (DistanceFog, AmbientLight) {
    (
        DistanceFog {
            color: horizon(),
            directional_light_color: Color::srgba(1., 0.81, 0.65, 0.18),
            directional_light_exponent: 12.,
            falloff: FogFalloff::Linear {
                start: config.haze_start,
                end: config.haze_end,
            },
        },
        AmbientLight {
            color: Color::srgb_u8(218, 234, 255),
            brightness: 560.,
            ..default()
        },
    )
}

pub(super) fn position(
    camera: Single<&Transform, With<FlightCamera>>,
    mut sky: Single<&mut Transform, (With<Sky>, Without<FlightCamera>)>,
    mut sun: Single<&mut Visibility, With<Sun>>,
    view: Res<View>,
) {
    let inside = view.screen == Screen::Inside;
    let visibility = if inside {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    if **sun != visibility {
        **sun = visibility;
    }
    if !inside && sky.translation != camera.translation {
        sky.translation = camera.translation;
    }
}

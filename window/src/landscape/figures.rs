//! Small articulated outdoor figures. Each pose is baked once from shared
//! Bevy primitives so even a crowd costs one mesh instance per commuter.
use super::{
    motion::{self, Frame, Gait},
    roster::{self, Roster},
};
use crate::host::{Town, View};
use crate::wardrobe::{Outfit, STYLES, colour, style};
use bevy::{camera::visibility::RenderLayers, color::ColorToComponents, prelude::*};
use std::f32::consts::{FRAC_PI_2, TAU};
#[cfg(test)]
pub(crate) mod proof;

const FRAMES: usize = 8;
const INK: Color = Color::srgb_u8(21, 41, 47);
const NAVY: Color = Color::srgb_u8(26, 70, 87);
const IVORY: Color = Color::srgb_u8(255, 245, 206);
const RED: Color = Color::srgb_u8(225, 65, 34);
const GOLD: Color = Color::srgb_u8(255, 176, 26);

#[derive(Component)]
pub(super) struct Commuter(usize);

#[derive(Resource)]
pub(super) struct Figures {
    street: Vec<Handle<Mesh>>,
    paint: Handle<StandardMaterial>,
    portraits: [[Handle<Mesh>; 3]; STYLES.len()],
}

fn paint(mut mesh: Mesh, color: Color) -> Mesh {
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![color.to_linear().to_f32_array(); mesh.count_vertices()],
    );
    mesh
}

fn add(body: &mut Mesh, piece: Mesh, at: Vec3, color: Color) {
    body.merge(&paint(piece.translated_by(at), color))
        .expect("all parts use indexed triangle lists");
}

fn ball(body: &mut Mesh, centre: Vec3, radii: Vec3, color: Color) {
    let shape = Sphere::new(1.).mesh().uv(9, 6).scaled_by(radii);
    add(body, shape, centre, color);
}

fn tube(body: &mut Mesh, start: Vec3, end: Vec3, r: f32, color: Color) {
    let axis = end - start;
    let piece = Cylinder::new(r, axis.length())
        .mesh()
        .resolution(7)
        .build()
        .rotated_by(Quat::from_rotation_arc(Vec3::Y, axis.normalize()));
    add(body, piece, (start + end) * 0.5, color);
}

const BESIDE: Vec3 = Vec3::new(0.44, 0.27, 0.);
const SEAT: Vec3 = Vec3::new(0., 0.92, 0.23);
const HANDLE: Vec3 = Vec3::new(0., 1.07, -0.43);

fn bike(body: &mut Mesh, offset: Vec3) {
    let back = offset + Vec3::new(0., 0.36, 0.62);
    let front = offset + Vec3::new(0., 0.36, -0.57);
    for wheel in [back, front] {
        let tire = Torus::new(0.29, 0.36)
            .mesh()
            .major_resolution(18)
            .minor_resolution(6)
            .build()
            .rotated_by(Quat::from_rotation_z(FRAC_PI_2));
        add(body, tire, wheel, INK);
        for a in [Vec3::Z, Vec3::Y] {
            tube(body, wheel - a * 0.3, wheel + a * 0.3, 0.012, IVORY);
        }
    }
    let pedal = offset + Vec3::new(0., 0.35, 0.08);
    let seat = offset + SEAT;
    let handle = offset + HANDLE;
    for (a, b) in [
        (back, pedal),
        (seat, back),
        (pedal, seat),
        (pedal, handle),
        (seat, handle),
        (handle, front),
    ] {
        tube(body, a, b, 0.034, RED);
    }
    tube(
        body,
        handle - Vec3::X * 0.3,
        handle + Vec3::X * 0.3,
        0.035,
        INK,
    );
    ball(body, seat, Vec3::new(0.12, 0.075, 0.16), INK);
}

fn figure(angle: f32, gait: Gait, coat: Color, outfit: Outfit) -> Mesh {
    let riding = gait == Gait::Ride;
    let up = if riding {
        0.
    } else {
        angle.sin().abs() * 0.045
    };
    let (hips, neck) = if riding {
        (Vec3::new(0., 1., 0.19), Vec3::new(0., 1.43, -0.12))
    } else {
        (Vec3::Y * (0.86 + up), Vec3::Y * (1.42 + up))
    };
    let axis = neck - hips;
    let mut body = paint(
        Cylinder::new(0.224, axis.length())
            .mesh()
            .resolution(11)
            .build()
            .rotated_by(Quat::from_rotation_arc(Vec3::Y, axis.normalize()))
            .translated_by(hips + axis * 0.5),
        coat,
    );
    ball(&mut body, hips, Vec3::new(0.225, 0.105, 0.22), coat);
    ball(&mut body, neck, Vec3::new(0.255, 0.135, 0.21), coat);
    let head = neck + Vec3::new(0., 0.225, -0.036);
    ball(&mut body, head, Vec3::splat(0.195), colour(outfit.face));
    ball(
        &mut body,
        head + Vec3::Y * 0.102,
        Vec3::new(0.214, 0.158, 0.22),
        colour(outfit.wool),
    );
    ball(
        &mut body,
        neck + Vec3::Y * 0.064,
        Vec3::new(0.207, 0.075, 0.21),
        IVORY,
    );
    match gait {
        Gait::Ride => bike(&mut body, Vec3::ZERO),
        Gait::Carry => bike(&mut body, BESIDE),
        Gait::Walk => ball(&mut body, head + Vec3::Y * 0.27, Vec3::splat(0.072), IVORY),
    }
    for side in [-1., 1.] {
        let swing = angle.sin() * side;
        let hip = hips + Vec3::X * side * 0.116;
        let shoe = if riding {
            Vec3::new(
                side * 0.143,
                0.355 + angle.cos() * side * 0.169,
                0.032 - 0.169 * swing,
            )
        } else {
            Vec3::new(
                side * 0.116,
                0.09 + (angle.cos() * side).max(0.) * 0.108,
                0.325 * swing,
            )
        };
        let bend = if riding {
            0.285
        } else {
            0.052 + (angle.cos() * side).max(0.) * 0.07
        };
        let knee = hip.lerp(shoe, 0.5) - Vec3::Z * bend;
        tube(&mut body, hip, knee, 0.11, NAVY);
        tube(&mut body, knee, shoe, 0.095, NAVY);
        ball(
            &mut body,
            shoe - Vec3::Z * 0.044,
            Vec3::new(0.112, 0.093, 0.185),
            INK,
        );
        let arm = neck + Vec3::X * 0.222 * side;
        let hand = if riding {
            Vec3::new(0.24 * side, 1.09, -0.43)
        } else if gait == Gait::Carry && side > 0. {
            BESIDE + SEAT.lerp(HANDLE, 0.36)
        } else {
            arm + Vec3::new(0.073 * side, -0.47, -swing * 0.278 - 0.04)
        };
        let elbow = arm.lerp(hand, 0.48) + Vec3::Z * 0.09;
        tube(&mut body, arm, elbow, 0.102, coat);
        tube(&mut body, elbow, hand, 0.085, coat);
        ball(&mut body, hand, Vec3::splat(0.096), INK);
    }
    body
}

pub(super) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    town: Res<Town>,
) {
    let mut poses = Vec::new();
    // A followed commuter wears the same hat with a gold coat.
    for index in 0..2 * STYLES.len() {
        let outfit = STYLES[index % STYLES.len()];
        let coat = if index >= STYLES.len() {
            GOLD
        } else {
            colour(outfit.wool)
        };
        for gait in Gait::ALL {
            for i in 0..FRAMES {
                poses.push(meshes.add(figure(TAU * i as f32 / FRAMES as f32, gait, coat, outfit)));
            }
        }
    }
    let paint = materials.add(StandardMaterial {
        perceptual_roughness: 0.88,
        ..default()
    });
    for i in 0..town.0.world().residents.len() {
        commands.spawn((
            Commuter(i),
            RenderLayers::layer(0),
            Mesh3d(poses[0].clone()),
            MeshMaterial3d(paint.clone()),
            Visibility::Hidden,
        ));
    }
    // Only the coat carries a phase in the directory. The same person's
    // hat and face stay put when they arrive, work and return home.
    let portraits = STYLES.map(|outfit| {
        [Color::srgb_u8(41, 137, 142), RED, GOLD]
            .map(|coat| meshes.add(figure(0., Gait::Walk, coat, outfit)))
    });
    commands.insert_resource(Figures {
        street: poses,
        paint,
        portraits,
    });
}

type ActorMesh<'a> = (
    &'a Commuter,
    &'a mut Mesh3d,
    &'a mut Transform,
    &'a mut Visibility,
    &'a mut RenderLayers,
    &'a mut MeshMaterial3d<StandardMaterial>,
);

pub(super) fn show(
    frame: Res<Frame>,
    view: Res<View>,
    figures: Res<Figures>,
    roster: Res<Roster>,
    town: Res<Town>,
    mut people: Query<ActorMesh>,
) {
    if !frame.is_changed() && !roster.is_changed() {
        return;
    }
    for (Commuter(id), mut mesh, mut transform, mut visible, mut layers, mut paint) in &mut people {
        if roster.open {
            let r = &town.0.world().residents[*id];
            if motion::projected(view.shown, r.household, town.0.active()) {
                let (pose, coat) = roster::portrait(*id, r.phase);
                transform.set_if_neq(pose);
                mesh.set_if_neq(Mesh3d(
                    figures.portraits[style(view.valley, *id)][coat].clone(),
                ));
                paint.set_if_neq(MeshMaterial3d(roster.material.clone()));
                layers.set_if_neq(roster::LAYER);
                visible.set_if_neq(Visibility::Visible);
            } else {
                visible.set_if_neq(Visibility::Hidden);
            }
            continue;
        }
        layers.set_if_neq(RenderLayers::layer(0));
        paint.set_if_neq(MeshMaterial3d(figures.paint.clone()));
        let Some(pose) = frame
            .people
            .get(*id)
            .copied()
            .flatten()
            .filter(|_| frame.count > 0)
        else {
            if *visible != Visibility::Hidden {
                *visible = Visibility::Hidden;
            }
            continue;
        };
        let lead = frame.following == Some(*id);
        let who = style(view.valley, *id);
        let outfit = who + usize::from(lead) * STYLES.len();
        let cycle = if pose.gait == Gait::Ride { 4.2 } else { 1.65 };
        let step = if view.reduced {
            0
        } else {
            (pose.metres.rem_euclid(cycle) * FRAMES as f32 / cycle) as usize % FRAMES
        };
        let index = (outfit * Gait::ALL.len() + pose.gait as usize) * FRAMES + step;
        let model = &figures.street[index];
        if mesh.0 != *model {
            mesh.0 = model.clone();
        }
        let scale = if lead { 1.18 } else { 1. };
        *transform = Transform::from_translation(pose.feet)
            .looking_to(pose.forward, Vec3::Y)
            .with_scale(Vec3::splat(scale));
        if *visible != Visibility::Visible {
            *visible = Visibility::Visible;
        }
    }
}

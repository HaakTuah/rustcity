//! The model has a single transform per figure. A completed tick exposes
//! positions, not enough information for interpolating an indoor walk.
use super::*;
use rustcity::{Activity, Phase};

#[derive(Component)]
pub(super) struct Figure {
    member: usize,
    part: Part,
}
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Standing,
    Sleeping,
    Seated,
    Marker,
}
use Part::*;

pub(super) fn figures(m: &mut Model) {
    let room = m.parent;
    for member in 0..2 {
        let (knit, band) = if member == 0 {
            (SEA, SAGE)
        } else {
            (RED, SALMON)
        };
        for part in [Standing, Sleeping, Seated, Marker] {
            m.parent = m
                .commands
                .spawn((
                    ChildOf(room),
                    INTERIOR,
                    Figure { member, part },
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id();
            match part {
                Standing | Seated => {
                    let base = if part == Standing { 0.74 } else { 0.60 };
                    head(m, knit, band, base + 0.92, member);
                    sweater(m, knit, band, base);
                    for side in [-0.15, 0.15] {
                        if part == Standing {
                            m.block(TRIM, [side, 0.43, 0.], [0.25, 0.67, 0.25]);
                            m.block(WALNUT, [side, 0.12, 0.06], [0.26, 0.23, 0.41]);
                        } else {
                            m.block(TRIM, [side, 0.65, 0.17], [0.23, 0.23, 0.54]);
                            m.block(TRIM, [side, 0.40, 0.36], [0.23, 0.5, 0.23]);
                            m.block(WALNUT, [side, 0.15, 0.39], [0.24, 0.20, 0.29]);
                        }
                    }
                }
                Sleeping => {
                    head(m, knit, band, 0., member);
                    m.ball(knit, [0., -0.5, -0.07], [0.66, 0.72, 0.52]);
                }
                Marker => {
                    m.part(
                        Taper,
                        MUSTARD,
                        [0., 0., 0.],
                        [0.44, 0.45, 0.44],
                        Quat::from_rotation_z(std::f32::consts::PI),
                    );
                    m.disc(LIGHT, [0., 0.245, 0.], [0.46, 0.055, 0.46]);
                }
            }
        }
    }
    m.parent = room;
}

fn sweater(m: &mut Model, knit: u32, band: u32, y: f32) {
    m.disc(knit, [0., y + 0.32, 0.], [0.69, 0.69, 0.54]);
    m.disc(band, [0., y + 0.1, 0.], [0.7, 0.1, 0.55]);
    m.disc(LINEN, [0., y + 0.20, 0.], [0.70, 0.056, 0.55]);
    m.disc(band, [0., y + 0.60, 0.], [0.70, 0.13, 0.55]);
    for side in [-1., 1.] {
        m.ball(knit, [side * 0.36, y + 0.34, 0.05], [0.26, 0.62, 0.29]);
        m.ball(LINEN, [side * 0.36, y + 0.078, 0.10], [0.24, 0.23, 0.24]);
    }
}

fn head(m: &mut Model, knit: u32, band: u32, y: f32, member: usize) {
    let skin = if member == 0 { 0xca845c } else { 0xf5bd85 };
    m.ball(skin, [0., y, 0.], [0.72, 0.72, 0.68]);
    m.ball(WALNUT, [0., y + 0.04, -0.1], [0.76, 0.76, 0.57]);
    m.ball(knit, [0., y + 0.245, -0.015], [0.77, 0.51, 0.76]);
    m.disc(band, [0., y + 0.176, 0.], [0.80, 0.135, 0.76]);
    m.ball(LINEN, [0., y + 0.51, -0.03], [0.21, 0.21, 0.21]);
    for side in [-1., 1.] {
        m.ball(INK, [side * 0.14, y + 0.02, 0.31], [0.068, 0.096, 0.055]);
        m.ball(
            SALMON,
            [side * 0.225, y - 0.06, 0.25],
            [0.105, 0.073, 0.042],
        );
    }
    m.ball(skin, [0., y - 0.036, 0.332], [0.11, 0.10, 0.10]);
}

fn pose(activity: Activity, before_waking: bool, member: usize) -> (Part, Quat, Vec3) {
    use std::f32::consts::{FRAC_PI_2, PI};
    match activity {
        _ if before_waking => (
            Sleeping,
            Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2),
            Vec3::new(-0.19, 0.99, 0.),
        ),
        Activity::Talk => (
            Seated,
            Quat::from_rotation_y(if member == 0 { FRAC_PI_2 } else { -FRAC_PI_2 }),
            Vec3::ZERO,
        ),
        Activity::Breakfast => (Standing, Quat::from_rotation_y(PI - 0.48), Vec3::ZERO),
        Activity::Shower => (Standing, Quat::from_rotation_y(0.56), Vec3::Y * 0.15),
        Activity::Free | Activity::Pack => (Seated, Quat::from_rotation_y(1.30), Vec3::Y * 0.14),
        _ => (Standing, Quat::from_rotation_y(0.14), Vec3::ZERO),
    }
}

pub(super) fn place(
    view: Res<View>,
    town: Res<Town>,
    mut actors: Query<(&Figure, &mut Transform, &mut Visibility)>,
) {
    if view.screen != Screen::Inside {
        return;
    }
    let game = &town.0;
    let Some(day) = game.day(game.today()) else {
        return;
    };
    let now = (game.world().tick * 15 - game.today() as u32 * 1440) as u16;
    for (figure, mut transform, mut visibility) in &mut actors {
        let k = figure.member;
        let t = day.trips[2 * game.active() + k];
        let cell = t.mind.position;
        let at = Vec3::new((cell % 13) as f32, 0., (cell / 13) as f32);
        let (part, rotation, offset) = pose(t.mind.activity, now < t.wake, k);
        let chosen = figure.part == Marker && k == view.member;
        let visible = view.shown != 0 && t.phase == Phase::Home && (part == figure.part || chosen);
        visibility.set_if_neq(if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        if !visible {
            continue;
        }
        let target = if chosen {
            let y = match part {
                Sleeping => 1.89,
                Seated => 2.59,
                Standing | Marker => 2.64 + offset.y,
            };
            Transform::from_translation(at + Vec3::Y * y)
        } else {
            Transform::from_translation(at + offset).with_rotation(rotation)
        };
        transform.set_if_neq(target);
    }
}

//! Read both ends of just the last committed step. Display movement along
//! the entire measured path including access links, even on a refusal or
//! when a new bike purchase affects the *next* leg only.
use super::{
    Atlas,
    data::{self, Check},
};
use crate::host::{Crossing, Screen, Town, View};
use bevy::prelude::*;
use rustcity::{Phase, RoadTrip, play::Trip};

const BAD_TRIP: &str = "This trip does not match the active streets. Reopen the local map.";
const METRE: u64 = rustcity::PER_METRE as u64;

/// The leg's mode and timing belong to the game. A carried bike changes
/// only the animation along a marked section of the route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gait {
    Walk,
    Ride,
    Carry,
}

impl Gait {
    pub const ALL: [Self; 3] = [Self::Walk, Self::Ride, Self::Carry];

    fn for_leg(bike: bool, caution: bool) -> Self {
        match (bike, caution) {
            (false, _) => Self::Walk,
            (true, false) => Self::Ride,
            (true, true) => Self::Carry,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub feet: Vec3,
    pub forward: Vec3,
    pub gait: Gait,
    pub metres: f32,
    pub bridge: bool,
}

#[derive(Resource, Default)]
pub(crate) struct Frame {
    pub(super) people: Vec<Option<Pose>>,
    pub(super) following: Option<usize>,
    pub(super) count: usize,
    route: Option<(u64, usize)>,
    track: Vec<(Vec3, Color)>,
    on_bridge: bool,
}

pub(super) fn offset(a: u64, b: u64, fraction: f32) -> u64 {
    // One of these offsets can already exceed the 24 significant bits of
    // f32. Use the exact endpoints and interpolate in double precision.
    (a as f64 + (b as f64 - a as f64) * f64::from(fraction)).round() as u64
}

fn leg(t: Trip, from: u64, to: u64, fraction: f32) -> Option<(bool, bool)> {
    if fraction < 1. && from != to {
        return Some(if from < to {
            (false, t.rode_out)
        } else {
            (true, t.rode_home)
        });
    }
    t.cycling()
        .map(|bike| (matches!(t.phase, Phase::Inbound(_)), bike))
}

fn position(road: &RoadTrip, d: u64) -> Check<Vec2> {
    road.point_at_100um(d).map(data::metres).ok_or(BAD_TRIP)
}

fn person(atlas: &Atlas, road: &RoadTrip, d: u64, returning: bool, rider: bool) -> Check<Pose> {
    let feet = atlas.ground.position(position(road, d)?);
    // A short chord gives a stable bearing through a bend. It only rotates
    // the figure, never interpolates the position between timed samples.
    let tail = position(road, d.saturating_sub(METRE * 3))?;
    let head = position(road, (d + METRE * 3).min(road.distance_100um))?;
    let bearing = if returning { tail - head } else { head - tail };
    let forward = Vec3::new(bearing.x, 0., bearing.y).normalize_or_zero();
    let section = atlas.catalog.passage(road, d)?;
    Ok(Pose {
        feet,
        forward,
        gait: Gait::for_leg(rider, section.caution()),
        metres: (if returning {
            road.distance_100um - d
        } else {
            d
        }) as f32
            / METRE as f32,
        bridge: section.bridge(),
    })
}

/// A draped line through every source waypoint, with extra vertical samples
/// only along the original segments. A tagged bridge has its own colour.
fn path(atlas: &Atlas, road: &RoadTrip) -> Check<Vec<(Vec3, Color)>> {
    let mut line = Vec::new();
    let mut previous = 0;
    for (i, (p, end)) in road.measured_points().skip(1).enumerate() {
        let flags = atlas.catalog.segment(road, i)?;
        let color = if flags.bridge() {
            Color::srgb_u8(76, 241, 227)
        } else {
            Color::srgb_u8(255, 197, 62)
        };
        let start = data::metres(road.points[i]);
        let steps = (end - previous).div_ceil(2 * METRE).max(1);
        let target = data::metres(p);
        for j in 0..steps {
            let point = start.lerp(target, j as f32 / steps as f32);
            let y = atlas.ground.position(point);
            line.push((y + Vec3::Y * 0.14, color));
        }
        previous = end;
    }
    let end = position(road, road.distance_100um)?;
    line.push((atlas.ground.position(end) + Vec3::Y * 0.14, Color::WHITE));
    Ok(line)
}

pub(super) fn projected(shown: usize, house: usize, active: usize) -> bool {
    shown != 0 && (shown != 2 || house == active)
}

impl Frame {
    /// Describe the same projected person the player sees, including a replay
    /// between two completed ticks. A hidden actor has no visible pose.
    pub(crate) fn carrying_bike(&self) -> bool {
        self.count > 0
            && self
                .following
                .and_then(|id| self.people.get(id))
                .and_then(Option::as_ref)
                .is_some_and(|pose| pose.gait == Gait::Carry)
    }

    fn update(
        &mut self,
        atlas: &Atlas,
        town: &Town,
        view: &View,
        crossing: &Crossing,
    ) -> Check<()> {
        let s = &town.0;
        let world = s.world();
        let day = s.day(s.today()).ok_or(BAD_TRIP)?;
        if crossing.tick != world.tick
            || crossing.from.len() != world.residents.len()
            || !(0.0..=1.).contains(&crossing.fraction)
        {
            return Err(BAD_TRIP);
        }
        self.people.resize(world.residents.len(), None);
        let follow = (view.screen == Screen::Follow).then_some(2 * s.active() + view.member);
        self.following = follow;
        self.count = 0;
        for (id, r) in world.residents.iter().enumerate() {
            let shown = projected(view.shown, r.household, s.active());
            if shown {
                self.count += 1;
            }
            if !shown && follow != Some(id) {
                continue;
            }
            if let Some(d) = view.review {
                if Some(id) == follow {
                    let road = world.road_trip(id).ok_or(BAD_TRIP)?;
                    self.people[id] = Some(person(atlas, road, d, false, day.trips[id].rode_out)?);
                }
                continue;
            }
            let from = crossing.from[id];
            let to = world.road_offset_100um(id).ok_or(BAD_TRIP)?;
            let t = day.trips[id];
            let Some((back, rider)) = leg(t, from, to, crossing.fraction) else {
                continue;
            };
            let road = world.road_trip(id).ok_or(BAD_TRIP)?;
            let d = offset(from, to, crossing.fraction);
            self.people[id] = Some(person(atlas, road, d, back, rider)?);
        }
        if let Some(id) = follow {
            let road = world.road_trip(id).ok_or(BAD_TRIP)?;
            if self.route != Some((view.generation, id)) {
                self.track = path(atlas, road)?;
                self.route = Some((view.generation, id));
                self.on_bridge = false;
            }
            let bridge = self.people[id].is_some_and(|p| p.bridge);
            if bridge != self.on_bridge {
                info!(
                    "RUSTCITY_BRIDGE resident={id} tick={} on={bridge} review={:?}",
                    world.tick, view.review
                );
                self.on_bridge = bridge;
            }
        }
        Ok(())
    }
}

pub(super) fn project(
    mut atlas: ResMut<Atlas>,
    view: Res<View>,
    town: Res<Town>,
    crossing: Res<Crossing>,
    mut frame: ResMut<Frame>,
) {
    if !atlas.is_changed() && !view.is_changed() && !crossing.is_changed() && !town.is_changed() {
        return;
    }
    frame.people.fill(None);
    frame.following = None;
    frame.count = 0;
    if !atlas.loaded || view.screen == Screen::Inside {
        return;
    }
    if let Err(e) = frame.update(&atlas, &town, &view, &crossing) {
        frame.people.fill(None);
        frame.following = None;
        atlas.fail(e);
    }
}

pub(super) fn trace(frame: Res<Frame>, view: Res<View>, mut lines: Gizmos) {
    let Some(id) = frame.following else {
        return;
    };
    lines.linestrip_gradient(frame.track.iter().copied());
    if view.shown > 0
        && let Some(p) = frame.people[id]
    {
        let ring = Isometry3d::new(
            p.feet + Vec3::Y * 0.055,
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        );
        lines.circle(ring, 1.17, Color::srgb_u8(248, 246, 220));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustcity::play::{Action, Session};

    #[test]
    fn a_late_buyer_walks_out_and_carries_the_bike_back_on_the_same_bridge() {
        let (catalog, road) = data::test_crossing();
        let mut atlas = Atlas {
            catalog,
            ..default()
        };
        let mut plane = Plane3d::default()
            .mesh()
            .size(40., 40.)
            .build()
            .with_duplicated_vertices();
        plane.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 6]);
        atlas.ground.water(&plane, 20.).unwrap();
        let mut frame = Frame {
            following: Some(0),
            count: 1,
            ..default()
        };
        for d in [
            80000, 70001, 70000, 60001, 60000, 50000, 40001, 40000, 25000, 10001, 10000, 0,
        ] {
            let out = person(&atlas, &road, d, false, false).unwrap();
            let back = person(&atlas, &road, d, true, true).unwrap();
            assert_eq!(out.gait, Gait::Walk);
            assert_eq!(out.feet, back.feet);
            assert_eq!(out.forward, -back.forward);
            assert_eq!(out.bridge, back.bridge);
            let carry = (10001..=40000).contains(&d) || (60001..=70000).contains(&d);
            assert_eq!(back.gait, if carry { Gait::Carry } else { Gait::Ride });
            frame.people = vec![Some(back)];
            assert_eq!(frame.carrying_bike(), carry);
            frame.count = 0;
            assert!(!frame.carrying_bike());
            frame.count = 1;
        }
    }

    #[test]
    fn only_a_bike_leg_can_show_a_carried_bike() {
        assert_eq!(Gait::for_leg(false, false), Gait::Walk);
        assert_eq!(Gait::for_leg(false, true), Gait::Walk);
        assert_eq!(Gait::for_leg(true, true), Gait::Carry);
        assert_eq!(Gait::for_leg(true, false), Gait::Ride);
        for (index, gait) in Gait::ALL.iter().copied().enumerate() {
            assert_eq!(index, gait as usize);
        }
    }

    #[test]
    fn late_purchase_does_not_repaint_the_outbound_leg() {
        let (plan, streets) = crate::sample::track(rustcity::Map::MappedRustCity);
        let mut game = Session::new(&plan, &streets, crate::sample::SEED).unwrap();
        let s = &mut game;
        let id = s
            .world()
            .residents
            .iter()
            .enumerate()
            .find(|(id, r)| r.walk_ticks > 1 && s.world().planned_departure(*id) > s.world().tick)
            .map(|(id, _)| id)
            .expect("the test track needs a multi-step commuter");
        let home = s.world().residents[id].household;
        let first_step = s.world().planned_departure(id) + 1;
        s.order(s.request(Action::Select(home))).unwrap();
        s.order(s.request(Action::OnTime(id % 2))).unwrap();
        while s.world().tick < first_step {
            s.tick().unwrap();
        }
        s.order(s.request(Action::Bike)).unwrap();
        let trip = s.day(s.today()).unwrap().trips[id];
        assert_eq!(trip.cycling(), Some(false));
        assert_eq!(leg(trip, 0, 130, 0.5), Some((false, false)));
        while s.world().tick < rustcity::TICKS_PER_DAY
            && !matches!(s.world().residents[id].phase, Phase::Inbound(_))
        {
            s.tick().unwrap();
        }
        let next = s.day(s.today()).unwrap().trips[id];
        assert_eq!(next.cycling(), Some(true));
        assert_eq!(leg(next, 130, 110, 0.5), Some((true, true)));
        assert_eq!(leg(next, 110, 130, 0.5), Some((false, false)));
    }

    #[test]
    fn zero_two_or_everyone_follows_the_active_household() {
        for (shown, count) in [(0, 0), (2, 2), (14, 14)] {
            let ids = (0..14)
                .filter(|id| projected(shown, id / 2, 3))
                .collect::<Vec<_>>();
            assert_eq!(ids.len(), count);
            if shown == 2 {
                assert_eq!(ids, [6, 7]);
            }
        }
    }
}

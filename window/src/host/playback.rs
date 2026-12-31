//! Bevy owns elapsed time. One quarter of town time is always one Session tick,
//! whether reached by a measured frame, a keyboard step or a deliberate skip.
use super::{Town, View};
use bevy::prelude::*;
use rustcity::MAX_TICK;
use std::time::Duration;

#[derive(Resource)]
pub struct Crossing {
    pub from: Vec<u64>,
    pub fraction: f32,
    pub tick: u32,
}

impl Crossing {
    pub(super) fn at(town: &Town) -> Self {
        let mut c = Self {
            from: Vec::new(),
            fraction: 1.,
            tick: 0,
        };
        c.rest(town);
        c
    }

    fn rest(&mut self, town: &Town) {
        let world = town.0.world();
        self.from.clear();
        self.from.extend((0..world.residents.len()).map(|id| {
            world
                .road_offset_100um(id)
                .expect("Session validates all commutes before play")
        }));
        self.fraction = 1.;
        self.tick = world.tick;
    }
}

// A common unit preserves partial progress when changing speeds. At 3x,
// a quarter takes four seconds. At 40x, it takes 300 milliseconds.
const QUARTER: Duration = Duration::from_secs(12);
const FRAME_LIMIT: usize = 4;

/// This cursor only revisits measured distances. Limit jumps on slow devices
/// so even a short span is visible. It never adds time to the town clock.
pub(super) fn replay(time: Res<Time<Real>>, town: Res<Town>, mut view: ResMut<View>) {
    let (Some(at), Some(last)) = (view.review, view.replay_to) else {
        return;
    };
    let s = &town.0;
    let id = 2 * s.active() + view.member;
    let riding = s.day(s.today()).is_some_and(|d| d.trips[id].rode_out);
    let speed = if riding { 3.4 } else { 1.35 };
    let meters = time.delta_secs_f64().min(1. / 12.) * speed;
    let next = at
        .saturating_add((meters * rustcity::PER_METRE as f64).round() as u64)
        .min(last);
    view.review = Some(next);
    if next == last {
        view.replay_to = None;
    }
}

#[derive(Default, Resource)]
pub(super) struct Tempo {
    accumulated: Duration,
    starting: bool,
    moving: bool,
}

impl Tempo {
    pub(super) fn pause(&mut self, view: &mut View, crossing: &mut Crossing, town: &Town) {
        // A deliberate pause stops at the displayed committed quarter, including
        // after a slow frame. Drop only unsimulated wall time. Accepted requests
        // belong to Session and survive pause, load and switching households.
        *self = Self::default();
        view.pace = 0;
        crossing.rest(town);
    }

    pub(super) fn resume(&mut self, view: &mut View, pace: u8) {
        if view.pace == 0 {
            self.starting = true;
        }
        view.pace = pace;
    }
}

/// The log uses stable resident numbers and committed events, never interpolated poses.
pub(super) fn commit(town: &mut Town) -> Result<(), String> {
    town.0.tick()?;
    let s = &town.0;
    let world = s.world();
    let minute = (world.tick % rustcity::TICKS_PER_DAY * 15) as u16;
    let day = s.day(s.today()).unwrap();
    for id in [2 * s.active(), 2 * s.active() + 1] {
        let t = day.trips[id];
        if [t.departed, t.arrived, t.missed, t.paid, t.returned].contains(&Some(minute)) {
            info!(
                "RUSTCITY_EVENT tick={} resident={id} phase={:?} admitted={} wage={} balance={}",
                world.tick,
                t.phase,
                t.won(),
                t.wage,
                day.homes[s.active()].cash
            );
        }
    }
    Ok(())
}

pub(super) fn run(
    time: Res<Time<Real>>,
    mut town: ResMut<Town>,
    mut view: ResMut<View>,
    mut crossing: ResMut<Crossing>,
    mut tempo: ResMut<Tempo>,
) {
    if view.pace == 0 {
        return;
    }
    if tempo.starting {
        // The incoming frame's time was spent paused.
        tempo.starting = false;
        return;
    }
    let speed = if view.pace == 1 { 3 } else { 40 };
    tempo.accumulated = tempo
        .accumulated
        .saturating_add(time.delta().saturating_mul(speed));
    for _ in 0..FRAME_LIMIT {
        if tempo.accumulated < QUARTER {
            break;
        }
        crossing.rest(&town);
        if let Err(message) = commit(&mut town) {
            tempo.pause(&mut view, &mut crossing, &town);
            view.notice = message;
            return;
        }
        crossing.tick = town.0.world().tick;
        tempo.accumulated -= QUARTER;
        tempo.moving = true;
        if crossing.tick == MAX_TICK {
            tempo.pause(&mut view, &mut crossing, &town);
            view.notice = "Day 28 is complete. You can review the results or start again.".into();
            return;
        }
    }
    // Preserve any debt left after a hitch. Only the displayed fraction saturates.
    if tempo.moving {
        if view.reduced || tempo.accumulated >= QUARTER {
            crossing.rest(&town);
            tempo.moving = false;
        } else {
            crossing.fraction = tempo.accumulated.div_duration_f32(QUARTER);
        }
    }
}

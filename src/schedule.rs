//! Schedule departures, rank equal-time arrivals and check the commute.
//! Reconstruct the last leg lengths from total travel without replaying the town.
use crate::model::{Resident, World, SHIFT_TICKS, TICKS_PER_DAY};
use crate::seed::sample;
use crate::Phase::*;

impl Resident {
    pub fn commute(&self, bike: bool) -> u8 {
        if bike {
            self.walk_ticks.div_ceil(2)
        } else {
            self.walk_ticks
        }
    }

    // All walking legs precede cycling legs. A purchase never changes a leg in progress.
    // Count each started leg at its full duration by adding back any time outstanding.
    pub(crate) fn last_legs(&self, bike: bool) -> Option<(u32, u32)> {
        let open = matches!(self.phase, Outbound(_) | Working(_));
        let legs = 2 * (self.shifts + self.denials) + u32::from(open);
        let remaining = match self.phase {
            Inbound(n) | Outbound(n) => u32::from(n),
            _ => 0,
        };
        let total = self.travel_ticks + remaining;
        let slow = u32::from(self.walk_ticks);
        let fast = u32::from(self.commute(bike));
        let extra = total.checked_sub(legs * fast)?;
        if total > legs * slow {
            return None;
        }
        if slow == fast {
            return Some((slow, slow));
        }
        if extra % (slow - fast) != 0 {
            return None;
        }
        let walked = extra / (slow - fast);
        let current = if walked == legs { slow } else { fast };
        let previous = if walked + 1 >= legs { slow } else { fast };
        Some((previous, current))
    }
}

pub(crate) fn departure_slot(seed: u64, id: usize, day: u32) -> u32 {
    28 + (sample(seed, id, 100 + day) % 8) as u32
}

impl World {
    pub fn planned_departure(&self, id: usize) -> u32 {
        departure_slot(self.seed, id, self.tick / TICKS_PER_DAY)
    }

    /// Quarter-hour boundary at which this resident starts the outward trip today.
    pub fn departure(&self, id: usize) -> u32 {
        // One morning attempt. Re-sample daily to avoid an unchanging queue.
        self.planned_departure(id)
            + self
                .routines
                .as_ref()
                .map_or(0, |m| u32::from(m.people[id].delay))
    }

    /// First resident in the rotated tie order for the upcoming quarter hour.
    pub fn arrival_priority(&self) -> usize {
        (sample(self.seed, 0, 1_000 + self.tick) % self.residents.len() as u64) as usize
    }

    pub(crate) fn schedule_matches(&self, id: usize, r: &Resident, bike: bool) -> bool {
        let time = self.tick % TICKS_PER_DAY;
        let depart = self.departure(id);
        let active = matches!(r.phase, Outbound(_) | Working(_));
        let attempts = self.tick / TICKS_PER_DAY + u32::from(time >= depart);
        let counted =
            u64::from(r.shifts) + u64::from(r.denials) + u64::from(r.missed) + u64::from(active);
        // Bound the counters before any arithmetic in last_legs.
        if counted != u64::from(attempts) || r.travel_ticks > self.tick || r.meals > self.tick {
            return false;
        }
        let Some((previous, last)) = r.last_legs(bike) else {
            return false;
        };
        let Some(elapsed) = time.checked_sub(depart) else {
            return r.phase == Home;
        };
        let shift = u32::from(SHIFT_TICKS);
        let round_trip = previous + last;
        match r.phase {
            Outbound(n) => n > 0 && elapsed + u32::from(n) == last,
            Working(n) => (1..=SHIFT_TICKS).contains(&n) && elapsed + u32::from(n) == last + shift,
            Inbound(n) => {
                let end = elapsed + u32::from(n);
                n > 0
                    && u32::from(n) <= last
                    && ((r.denials > 0 && end == round_trip)
                        || (r.shifts > 0 && end == round_trip + shift))
            }
            Home => {
                r.missed > 0
                    || (r.denials > 0 && elapsed >= round_trip)
                    || (r.shifts > 0 && elapsed >= round_trip + shift)
            }
        }
    }
}

//! Advance active mornings and optionally record their completed minutes.
//! A caller cannot respond partway through the simulation of a household.
use super::{
    sample, Activity, Clock, Door, Family, Finished, Household, IndoorCache, Mind, Resident,
    Routines, EXIT, FIRST, LAST, TICKS_PER_DAY,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MorningRecord {
    pub household: usize,
    /// End of this minute. Quarter-hour departures settle after this record.
    pub minute: u16,
    pub minds: [Mind; 2],
    pub hunger: [u8; 2],
    pub meals: [u32; 2],
    pub cash: i64,
    pub contested: Option<Activity>,
    /// First choices before checking mutual consent or access to a shared object.
    /// None means this resident made no proposal during this minute.
    pub proposals: [Option<Activity>; 2],
    /// The first choice displaced by a household priority at this instant.
    pub displaced: [Option<Activity>; 2],
    pub priority: super::Priority,
    /// A successful task in this minute, even at the start of a new quarter.
    pub completed: [Option<Activity>; 2],
}
impl MorningRecord {
    /// Occupied cells come from the same floor used by the path finder.
    pub fn walkable() -> [[bool; 13]; 10] {
        std::array::from_fn(|y| std::array::from_fn(|x| super::floor::open((y * 13 + x) as u8)))
    }
}

pub(crate) struct Observation<'a> {
    pub cache: &'a mut IndoorCache,
    pub records: Option<&'a mut Vec<MorningRecord>>,
    /// At most one per household, in household order.
    pub plans: &'a mut [super::MorningPlan],
}
impl Observation<'_> {
    pub(super) fn advance(&mut self, family: &mut Family, household: usize, now: u16) {
        let Some(records) = self.records.as_mut() else {
            family.minute(now, self.cache);
            return;
        };
        let showers = family.stats.shower_races;
        let stoves = family.stats.stove_races;
        let before = [family.minds[0], family.minds[1]];
        let proposals = family.minute(now, self.cache);
        let contested = if family.stats.shower_races != showers {
            Some(Activity::Shower)
        } else if family.stats.stove_races != stoves {
            Some(Activity::Breakfast)
        } else {
            None
        };
        records.push(MorningRecord {
            household,
            minute: now + 1,
            cash: family.wallet.cash,
            minds: [family.minds[0], family.minds[1]],
            hunger: [family.people[0].hunger, family.people[1].hunger],
            meals: [family.people[0].meals, family.people[1].meals],
            contested,
            proposals: proposals.first,
            displaced: proposals.displaced,
            priority: family.priority,
            completed: std::array::from_fn(|k| {
                let a = before[k];
                let b = family.minds[k];
                if b.breakfasts > a.breakfasts {
                    Some(Activity::Breakfast)
                } else if b.showers > a.showers {
                    Some(Activity::Shower)
                } else if b.bond.meetings > a.bond.meetings {
                    Some(Activity::Talk)
                } else if (b.done & !a.done) & Activity::Pack.flag() != 0 {
                    Some(Activity::Pack)
                } else {
                    None
                }
            }),
        });
    }
}

impl Routines {
    pub(crate) fn morning(
        &mut self,
        seed: u64,
        tick: u32,
        people: &mut [Resident],
        homes: &mut [Household],
        shop: &mut i64,
        mut observation: Observation,
    ) {
        let slot = tick % TICKS_PER_DAY + 1;
        if slot == TICKS_PER_DAY {
            for (i, m) in self.people.iter_mut().enumerate() {
                m.reset(i % 2);
            }
            return;
        }
        if !(FIRST..=LAST).contains(&slot) {
            return;
        }
        let day = tick / TICKS_PER_DAY;
        let begin = (tick * 15) as u16;
        for (h, ((minds, pair), wallet)) in self
            .people
            .chunks_exact_mut(2)
            .zip(people.chunks_exact_mut(2))
            .zip(homes)
            .enumerate()
        {
            if minds.iter().all(|m| m.activity == Finished) {
                continue;
            }
            let clocks = std::array::from_fn(|k| Clock::for_day(seed, 2 * h + k, day));
            if clocks.iter().all(|c| c.wake >= begin + 15) {
                continue;
            }
            let mut f = Family {
                minds,
                people: pair,
                wallet,
                shop,
                stats: &mut self.counts,
                clocks,
                stage: self.stage,
                first: (sample(seed, h, 900 + day) % 2) as usize,
                priority: self.priorities[h],
            };
            let request = observation
                .plans
                .binary_search_by_key(&h, super::MorningPlan::household)
                .ok();
            for now in begin..begin + 15 {
                if let Some(index) = request {
                    observation.plans[index].offer(&mut f, h, now);
                }
                observation.advance(&mut f, h, now);
            }
            for (k, c) in clocks.iter().enumerate() {
                let m = &mut f.minds[k];
                if c.due == begin + 15 && (m.activity != Door || m.position != EXIT[k]) {
                    m.delay = 1;
                    m.delays += 1;
                }
            }
        }
    }
}

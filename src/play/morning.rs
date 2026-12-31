//! Short, dated observations from *all* homes. No navigation or UI drives a
//! routine. The journal reconstructs these facts by replaying ordinary ticks.
use super::{Action, Day, Session};
use crate::{Activity, MorningRecord, Priority};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Absence {
    /// Absolute quarter hours. If we leave at tick 27, the first new
    /// completed minute belongs to tick 28. The return tick is included.
    pub left: u32,
    pub returned: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Moment {
    pub resident: usize,
    pub minute: u16,
    pub priority: Priority,
    pub event: Event,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    /// First choice with and without this priority, before asking the partner.
    Preferred {
        task: Activity,
        over: Activity,
    },
    /// The identified resident asked to talk. The partner preferred this.
    Declined(Activity),
    /// Both wanted the same facility. The named person got it first.
    Contested(Activity),
    Started {
        task: Activity,
        requested: bool,
        /// Hunger, hygiene need, social need or fatigue at the start.
        need: u8,
    },
    Ate {
        hunger: u8,
    },
    Talked {
        warmth: [u8; 2],
        trust: [u8; 2],
    },
    Finished(Activity),
    /// An existing commitment ended without the corresponding completion.
    Interrupted {
        task: Activity,
        leaving: bool,
        by_order: bool,
    },
    /// Still occupied when this resident's scheduled departure arrived.
    Delayed(Activity),
}

impl Moment {
    pub fn during(self, absence: Absence) -> bool {
        let start = match self.event {
            // An order can only be given while looking at this home. The
            // player can then leave at the same quarter without advancing.
            Event::Interrupted { by_order: true, .. } => return false,
            Event::Ate { .. } | Event::Talked { .. } | Event::Finished(_) | Event::Delayed(_) => {
                self.minute.saturating_sub(1)
            }
            _ => self.minute,
        };
        (absence.left..absence.returned).contains(&(u32::from(start) / 15))
    }
}

impl Session {
    /// Ignore re-entering the same home and the initial, unvisited home 0.
    /// Paused visits without any new events don't erase an earlier absence.
    pub fn absences(&self, home: usize) -> impl Iterator<Item = Absence> + '_ {
        let mut entered = false;
        let mut left = None;
        self.orders().iter().filter_map(move |order| {
            if let Action::Select(next) = order.action() {
                if next == home {
                    if let Some(t) = left.take() {
                        if t < order.tick() {
                            return Some(Absence {
                                left: t,
                                returned: order.tick(),
                            });
                        }
                    }
                    entered = true;
                } else if entered && left.is_none() {
                    left = Some(order.tick());
                }
            }
            None
        })
    }

    pub fn last_absence(&self, home: usize) -> Option<Absence> {
        self.absences(home).last()
    }

    /// A return at midnight marks yesterday's last quarter, not today's first.
    pub fn absences_on(&self, home: usize, day: usize) -> Vec<Absence> {
        if self.day(day).is_none() {
            return Vec::new();
        }
        let begin = day as u32 * crate::TICKS_PER_DAY;
        let end = begin + crate::TICKS_PER_DAY;
        self.absences(home)
            .filter(|a| a.left < end && a.returned > begin)
            .collect()
    }
}

impl Day {
    pub(super) fn promised_departure(&mut self, id: usize, now: u16) {
        if self.trips[id].mind.activity == Activity::Talk {
            self.mornings[id / 2].push(Moment {
                resident: id,
                minute: now,
                priority: self.homes[id / 2].priority,
                event: Event::Interrupted {
                    task: Activity::Talk,
                    leaving: true,
                    by_order: true,
                },
            });
        }
    }

    pub fn morning(&self, home: usize) -> &[Moment] {
        self.mornings.get(home).map_or(&[], Vec::as_slice)
    }

    /// The day's meal account also contains ordinary meals outside the routine.
    pub fn breakfast_cost(&self, home: usize) -> i64 {
        self.morning(home)
            .iter()
            .filter(|m| matches!(m.event, Event::Ate { .. }))
            .count() as i64
            * crate::MEAL_PRICE
    }

    pub(super) fn collect_mornings(&mut self, minutes: &[MorningRecord]) {
        use Activity::*;
        for (index, row) in minutes.iter().enumerate() {
            let h = row.household;
            let mut log = |k, minute, event| {
                self.mornings[h].push(Moment {
                    resident: h * 2 + k,
                    minute,
                    priority: row.priority,
                    event,
                })
            };
            let now = row.minute - 1;
            // Wake times alone do not account for other commitments.
            if row.proposals.iter().all(Option::is_some) {
                self.homes[h].free_together.get_or_insert(now % 1440);
            }
            // An interrupted task earns nothing. Read the preceding minute,
            // including a commitment made in the previous quarter.
            let previous = index
                .checked_sub(1)
                .map(|i| &minutes[i])
                .filter(|m| m.household == h);
            for k in 0..2 {
                let task =
                    previous.map_or(self.trips[2 * h + k].mind.activity, |m| m.minds[k].activity);
                if matches!(task, Shower | Breakfast | Talk | Pack)
                    && row.minds[k].activity != task
                    && row.completed[k].is_none()
                    && (task != Talk || k == 0)
                {
                    let leaving = row.minds[k].activity == Door
                        || (task == Talk && row.minds[1].activity == Door);
                    log(
                        k,
                        now,
                        Event::Interrupted {
                            task,
                            leaving,
                            by_order: false,
                        },
                    );
                }
            }
            for k in 0..2 {
                if let (Some(task), Some(over)) = (row.proposals[k], row.displaced[k]) {
                    log(k, now, Event::Preferred { task, over });
                }
            }
            for k in 0..2 {
                if row.proposals[k] == Some(Talk) {
                    if let Some(other) = row.proposals[1 - k].filter(|&a| a != Talk) {
                        log(k, now, Event::Declined(other));
                    }
                }
            }
            for (k, m) in row.minds.iter().enumerate() {
                let task = m.activity;
                if m.since == now && matches!(task, Shower | Breakfast | Pack | Talk) {
                    if row.contested == Some(task) {
                        log(k, now, Event::Contested(task));
                    } else if task != Talk || k == 0 {
                        log(
                            k,
                            now,
                            Event::Started {
                                task,
                                requested: row.proposals[k].is_none(),
                                need: match task {
                                    Shower => m.hygiene_need,
                                    Breakfast => row.hunger[k],
                                    Pack => self.trips[h * 2 + k].fatigue,
                                    _ => m.social_need,
                                },
                            },
                        );
                    }
                }
            }
            // Each proposal precedes either resident's end-of-minute result.
            for k in 0..2 {
                let event = match row.completed[k] {
                    Some(Talk) if k == 0 => {
                        // Each person can finish one conversation per morning.
                        // The previous quarter still holds the pre-talk bond.
                        let gains = |value: fn(crate::Bond) -> u8| {
                            std::array::from_fn(|i| {
                                value(row.minds[i].bond) - value(self.trips[h * 2 + i].mind.bond)
                            })
                        };
                        Event::Talked {
                            warmth: gains(|b| b.warmth),
                            trust: gains(|b| b.trust),
                        }
                    }
                    Some(Breakfast) => Event::Ate {
                        hunger: row.hunger[k],
                    },
                    Some(a @ (Pack | Shower)) => Event::Finished(a),
                    _ => continue,
                };
                log(k, row.minute, event);
            }
        }
    }
}

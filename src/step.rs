use crate::Phase::*;
use crate::*;

/// Facts captured at the point the workplace allocates a shift.
pub(crate) struct Arrival {
    pub id: usize,
    pub start: usize,
    pub places: usize,
    pub rank: usize,
}

struct Queue {
    places: usize,
    rank: usize,
}

impl Resident {
    fn at_home(
        &mut self,
        home: &mut Household,
        accounts: &mut External,
        depart: bool,
        ready: bool,
        automatic: bool,
    ) {
        self.fatigue = self.fatigue.saturating_sub(3);
        if automatic && self.hunger >= 60 && home.cash >= MEAL_PRICE {
            home.cash -= MEAL_PRICE;
            accounts.shop += MEAL_PRICE;
            self.meals += 1;
            self.hunger -= 55;
        }
        if depart {
            if !ready || self.hunger >= 95 || self.fatigue >= 90 {
                self.missed += 1;
            } else {
                self.phase = Outbound(self.commute(home.bike));
            }
        }
    }
}

impl World {
    pub(crate) fn step(
        &mut self,
        cache: &mut IndoorCache,
        records: Option<&mut Vec<MorningRecord>>,
        plans: &mut [MorningPlan],
        mut on_arrival: Option<&mut dyn FnMut(Arrival)>,
    ) -> Result<(), String> {
        if self.tick >= MAX_TICK {
            return Err("The 28-day experiment has ended.".into());
        }
        let mut queues: Vec<_> = self
            .workplaces
            .iter()
            .map(|job| Queue {
                places: job.capacity,
                rank: 0,
            })
            .collect();
        let mut arrivals = Vec::new();
        let slot = self.tick % TICKS_PER_DAY + 1;
        if let Some(mornings) = &mut self.routines {
            mornings.morning(
                self.seed,
                self.tick,
                &mut self.residents,
                &mut self.households,
                &mut self.external.shop,
                routine::Observation {
                    cache,
                    records,
                    plans,
                },
            );
        }
        let automatic = self.routines.as_ref().is_none_or(|m| {
            m.stage < Stage::Shared || !(routine::FIRST..=routine::LAST).contains(&slot)
        });
        // Rotate the tie-break independently of control. Finish shifts before filling vacancies.
        let start = self.arrival_priority();
        for i in 0..self.residents.len() {
            let id = (start + i) % self.residents.len();
            let depart = (28..=routine::LAST).contains(&slot) && self.departure(id) == slot;
            let ready = !depart || self.routines.as_mut().is_none_or(|m| m.depart(id));
            let r = &mut self.residents[id];
            let h = &mut self.households[r.household];
            r.hunger = (r.hunger + 1).min(100);
            if r.phase != Home {
                r.fatigue = (r.fatigue + 2).min(100);
            }
            if matches!(r.phase, Outbound(_) | Inbound(_)) {
                r.travel_ticks += 1;
            }
            match r.phase {
                Home => r.at_home(h, &mut self.external, depart, ready, automatic),
                Outbound(1) => arrivals.push(id),
                Outbound(n) => r.phase = Outbound(n - 1),
                Working(1) => {
                    self.external.payroll -= WAGE;
                    h.cash += WAGE;
                    r.shifts += 1;
                    r.phase = Inbound(r.commute(h.bike));
                }
                Working(n) => {
                    queues[r.job].places -= 1;
                    r.phase = Working(n - 1);
                }
                Inbound(1) => r.phase = Home,
                Inbound(n) => r.phase = Inbound(n - 1),
            }
        }
        for id in arrivals {
            let r = &mut self.residents[id];
            let queue = &mut queues[r.job];
            queue.rank += 1;
            if let Some(observe) = &mut on_arrival {
                observe(Arrival {
                    id,
                    start,
                    places: queue.places,
                    rank: queue.rank,
                });
            }
            if queue.rank <= queue.places {
                r.phase = Working(SHIFT_TICKS);
            } else {
                r.denials += 1;
                r.phase = Inbound(r.commute(self.households[r.household].bike));
            }
        }
        self.tick += 1;
        self.audit_tick()
    }
}

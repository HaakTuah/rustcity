//! Receipts read actual transitions. Times on a receipt are minutes after that day's midnight.
//! A job offer does not pay until its shift finishes.
use crate::{Mind, Phase, World, MEAL_PRICE, TICKS_PER_DAY, WAGE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Day {
    /// Indexed by stable resident ID, including residents never selected.
    pub trips: Vec<Trip>,
    pub homes: Vec<Home>,
    /// Completed decisions and results, kept separately for every home.
    pub(super) mornings: Vec<Vec<super::Moment>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Home {
    pub priority: crate::Priority,
    pub opening: i64,
    pub cash: i64,
    pub bike_cost: i64,
    pub meal_cost: i64,
    /// First minute on the day's clock when both made a proposal at once.
    pub free_together: Option<u16>,
    pub talked: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trip {
    pub wake: u16,
    pub due: u16,
    pub departed: Option<u16>,
    pub arrived: Option<u16>,
    pub paid: Option<u16>,
    pub missed: Option<u16>,
    pub returned: Option<u16>,
    pub rode_out: bool,
    pub rode_home: bool,
    pub duration: u16,
    pub return_duration: u16,
    /// First resident in the seeded rotation for this arrival.
    pub start: usize,
    /// Places still open just before simultaneous arrivals at this workplace.
    pub places: usize,
    /// One based within this group of arrivals. Zero until arrival.
    pub rank: usize,
    pub wage: i64,
    pub meals: u32,
    pub mind: Mind,
    pub hunger: u8,
    pub fatigue: u8,
    pub phase: Phase,
    admitted: bool,
    opening_meals: u32,
    opening_missed: u32,
}

impl Trip {
    fn new(w: &World, id: usize) -> Self {
        let r = &w.residents[id];
        Self {
            wake: w.waking_at(id),
            due: (w.planned_departure(id) * 15) as u16,
            departed: None,
            arrived: None,
            paid: None,
            missed: None,
            returned: None,
            rode_out: false,
            rode_home: false,
            duration: 0,
            return_duration: 0,
            start: 0,
            places: 0,
            rank: 0,
            wage: 0,
            meals: 0,
            mind: w.routines().unwrap().people[id],
            hunger: r.hunger,
            fatigue: r.fatigue,
            phase: r.phase,
            admitted: false,
            opening_meals: r.meals,
            opening_missed: r.missed,
        }
    }

    pub fn won(&self) -> bool {
        self.admitted
    }

    /// Elapsed whole minutes of the current leg as of this tick.
    pub fn elapsed(&self) -> Option<u16> {
        match self.phase {
            Phase::Outbound(n) => Some(self.duration - 15 * u16::from(n)),
            Phase::Inbound(n) => Some(self.return_duration - 15 * u16::from(n)),
            _ => None,
        }
    }

    pub fn cycling(&self) -> Option<bool> {
        match self.phase {
            Phase::Outbound(_) => Some(self.rode_out),
            Phase::Inbound(_) => Some(self.rode_home),
            _ => None,
        }
    }

    fn record(&mut self, w: &World, id: usize, time: u16) {
        let r = &w.residents[id];
        let bike = w.households[r.household].bike;
        match (self.phase, r.phase) {
            (Phase::Home, Phase::Outbound(n)) => {
                self.departed = Some(time);
                self.duration = u16::from(n) * 15;
                self.rode_out = bike;
            }
            (Phase::Outbound(1), to) => {
                self.arrived = Some(time);
                self.admitted = matches!(to, Phase::Working(_));
            }
            (Phase::Working(1), Phase::Inbound(_)) => {
                self.paid = Some(time);
                self.wage = WAGE;
            }
            (Phase::Inbound(1), Phase::Home) => self.returned = Some(time),
            _ if self.missed.is_none() && r.missed > self.opening_missed => {
                self.missed = Some(time);
            }
            _ => {}
        }
        if let (Phase::Outbound(1) | Phase::Working(1), Phase::Inbound(n)) = (self.phase, r.phase) {
            self.rode_home = bike;
            self.return_duration = u16::from(n) * 15;
        }
        self.phase = r.phase;
        self.meals = r.meals - self.opening_meals;
        self.hunger = r.hunger;
        self.fatigue = r.fatigue;
        // At midnight the Game has already reset everyone's morning for tomorrow.
        if time != 0 {
            self.mind = w.routines().unwrap().people[id];
        }
    }
}

impl Day {
    pub(super) fn new(w: &World) -> Self {
        let homes = w
            .households
            .iter()
            .enumerate()
            .map(|(id, h)| Home {
                priority: w.routines().unwrap().priority(id).unwrap(),
                opening: h.cash,
                cash: h.cash,
                bike_cost: 0,
                meal_cost: 0,
                free_together: None,
                talked: None,
            })
            .collect();
        let trips = (0..w.residents.len()).map(|id| Trip::new(w, id)).collect();
        Self {
            homes,
            trips,
            mornings: vec![Vec::new(); w.households.len()],
        }
    }

    pub(super) fn arrival(&mut self, a: crate::step::Arrival) {
        let t = &mut self.trips[a.id];
        t.rank = a.rank;
        t.places = a.places;
        t.start = a.start;
    }

    /// Read admission and payment from the resulting phases.
    pub(super) fn record(&mut self, w: &World, minutes: &[crate::MorningRecord]) {
        self.collect_mornings(minutes);
        let time = (w.tick % TICKS_PER_DAY * 15) as u16;
        for (id, t) in self.trips.iter_mut().enumerate() {
            let delay = t.mind.delay;
            t.record(w, id, time);
            if t.mind.delay > delay {
                self.mornings[id / 2].push(super::Moment {
                    resident: id,
                    minute: (w.tick * 15) as u16,
                    event: super::Event::Delayed(t.mind.activity),
                    priority: self.homes[id / 2].priority,
                });
            }
        }
        for (h, pair) in self.trips.chunks_exact(2).enumerate() {
            let home = &mut self.homes[h];
            home.cash = w.households[h].cash;
            home.meal_cost = i64::from(pair[0].meals + pair[1].meals) * MEAL_PRICE;
            let last = pair[0].mind.bond.last_minute;
            if last > 0 && u32::from(last) / 1440 == (w.tick - 1) / TICKS_PER_DAY {
                home.talked = Some(last % 1440);
            }
        }
    }
}

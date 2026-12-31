//! Job receipts. All times are minutes after local midnight. The counterfactual
//! is an ordinary town on the same seed, without any player requests.
use rustcity::{Phase, World, TICKS_PER_DAY};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Trip {
    pub departed: u16,
    pub arrived: u16,
    pub phase: u8, // 0 no trip, 1 moving, 2 working, 3 refused, 4 paid, 5 missed
    pub paid: u16,
    pub start: usize,
    pub places: u16,
    pub due: u16,
    pub duration: u16,
    pub rode_out: bool,
    pub rode_home: bool,
}

#[derive(Clone, Debug)]
pub struct Day {
    pub wakes: Vec<u16>,
    /// The played household's kitchen clock, available even after a long step.
    pub minutes: Vec<[u16; 11]>,
    pub trips: Vec<Trip>,
    pub base: Vec<Trip>,
    pub morning: Vec<i64>,
    pub base_cash: Vec<i64>,
    pub evening: Vec<i64>,
    pub closing: Vec<i64>,
    pub had_bike: Vec<bool>,
    pub together: Vec<u16>,
    pub first_meals: Vec<u32>,
    pub meals: Vec<u32>,
    pub talked: Vec<u16>,
    pub plain_talked: Vec<u16>,
}

impl Day {
    pub fn new(w: &World) -> Self {
        let trips: Vec<Trip> = (0..w.residents.len())
            .map(|id| Trip {
                due: (w.planned_departure(id) * 15) as u16,
                ..Trip::default()
            })
            .collect();
        let cash: Vec<i64> = w.households.iter().map(|h| h.cash).collect();
        Self {
            wakes: (0..w.residents.len()).map(|id| w.waking_at(id)).collect(),
            minutes: vec![],
            base: trips.clone(),
            trips,
            morning: cash.clone(),
            base_cash: cash.clone(),
            evening: cash.clone(),
            closing: cash,
            had_bike: w.households.iter().map(|h| h.bike).collect(),
            together: w
                .routines()
                .unwrap()
                .people
                .chunks_exact(2)
                .map(|p| p[0].bond.meetings)
                .collect(),
            first_meals: w
                .residents
                .chunks_exact(2)
                .map(|p| p[0].meals + p[1].meals)
                .collect(),
            meals: vec![0; w.households.len()],
            talked: vec![0; w.households.len()],
            plain_talked: vec![0; w.households.len()],
        }
    }
    pub fn settle(&mut self, w: &World, base: &World) {
        for (id, home) in w.households.iter().enumerate() {
            self.base_cash[id] = base.households[id].cash;
            self.closing[id] = home.cash;
            if w.tick % TICKS_PER_DAY == 84 {
                self.evening[id] = home.cash;
            }
            self.meals[id] =
                w.residents[id * 2].meals + w.residents[id * 2 + 1].meals - self.first_meals[id];
            let bond = w.routines().unwrap().people[id * 2].bond;
            if bond.meetings > self.together[id] {
                self.talked[id] = bond.last_minute % 1440;
            }
            let last = base.routines().unwrap().people[id * 2].bond.last_minute;
            if last > 0 && u32::from(last) / 1440 == w.tick.saturating_sub(1) / TICKS_PER_DAY {
                self.plain_talked[id] = last % 1440;
            }
        }
    }
}

impl Trip {
    pub fn won(self) -> bool {
        matches!(self.phase, 2 | 4)
    }
    pub fn row(self) -> [usize; 8] {
        [
            self.due as usize,
            self.departed as usize,
            self.arrived as usize,
            self.phase as usize,
            self.paid as usize,
            self.start,
            self.places as usize,
            self.duration as usize,
        ]
    }
}

/// Observe the states on either side of the actual step. A vacancy comes from
/// capacity less the workers who carry their shift into the next quarter.
pub struct Before {
    phase: Vec<(Phase, u32)>,
    start: usize,
    free: Vec<u16>,
}

impl Before {
    pub fn read(w: &World) -> Self {
        let mut free: Vec<u16> = w.workplaces.iter().map(|j| j.capacity as u16).collect();
        let phase = w
            .residents
            .iter()
            .map(|r| {
                if matches!(r.phase,Phase::Working(n) if n>1) {
                    free[r.job] -= 1;
                }
                (r.phase, r.missed)
            })
            .collect();
        Self {
            phase,
            start: w.arrival_priority(),
            free,
        }
    }
    pub fn record(self, w: &World, trips: &mut [Trip]) {
        let time = (w.tick % TICKS_PER_DAY * 15) as u16;
        for (id, r) in w.residents.iter().enumerate() {
            let t = &mut trips[id];
            let bike = w.households[r.household].bike;
            if matches!(r.phase, Phase::Inbound(_))
                && !matches!(self.phase[id].0, Phase::Inbound(_))
            {
                t.rode_home = bike;
            }
            match (self.phase[id].0, r.phase) {
                (Phase::Home, Phase::Outbound(n)) => {
                    t.departed = time;
                    t.phase = 1;
                    t.duration = u16::from(n) * 15;
                    t.rode_out = bike;
                }
                (Phase::Outbound(1), to) => {
                    t.arrived = time;
                    t.start = self.start;
                    t.places = self.free[r.job];
                    t.phase = if matches!(to, Phase::Working(_)) {
                        2
                    } else {
                        3
                    };
                }
                (Phase::Working(1), Phase::Inbound(_)) => {
                    t.paid = time;
                    t.phase = 4;
                }
                _ if r.missed > self.phase[id].1 => {
                    t.phase = 5;
                }
                _ => {}
            }
        }
    }
}

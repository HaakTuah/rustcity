//! Reconcile *each* account against independent counts. A matched but misdirected transfer fails too.
use crate::seed::{opening_cash, opening_payroll};
use crate::*;

impl World {
    pub fn total_money(&self) -> i64 {
        self.households.iter().map(|h| h.cash).sum::<i64>()
            + self.external.shop
            + self.external.payroll
    }

    /// Full check for constructed, loaded or externally inspected state.
    pub fn audit(&self) -> Result<(), String> {
        self.audit_tick()?;
        if let Some(life) = self.routines() {
            life.validate_history(self)?;
        }
        if self.map.mapped_name().is_some() {
            self.audit_bindings()?;
        }
        Ok(())
    }

    // The tick path never writes static bindings, so it checks dynamic state only.
    pub(crate) fn audit_tick(&self) -> Result<(), String> {
        let count = self.households.len();
        if !(1..=MAX_HOUSEHOLDS).contains(&count)
            || self.residents.len() != count * 2
            || self.workplaces.is_empty()
            || self.tick > MAX_TICK
        {
            return Err("Unexpected population, workplaces or time.".into());
        }
        if let Some(life) = self.routines() {
            life.validate(self)?;
        }
        let mut slots = vec![0; self.workplaces.len()];
        let mut expected_pay = opening_payroll(self.residents.len());
        let mut expected_shop = 0;
        let mut initial = expected_pay;
        for (id, h) in self.households.iter().enumerate() {
            let start = opening_cash(self.seed, id);
            initial += start;
            let mut spent = i64::from(h.bike) * BIKE_PRICE;
            let mut earned = 0;
            for person in 2 * id..2 * id + 2 {
                let r = &self.residents[person];
                if r.household != id
                    || h.home.capacity < 2
                    || r.job >= slots.len()
                    || r.hunger > 100
                    || r.fatigue > 100
                    || !(1..=8).contains(&r.walk_ticks)
                {
                    return Err(format!("Invalid resident in household {id}."));
                }
                if !self.schedule_matches(person, r, h.bike) {
                    return Err(format!(
                        "Impossible schedule for resident {person} at tick {}.",
                        self.tick
                    ));
                }
                if matches!(r.phase, Phase::Working(_)) {
                    slots[r.job] += 1;
                }
                earned += i64::from(r.shifts) * WAGE;
                spent += i64::from(r.meals) * MEAL_PRICE;
            }
            expected_pay -= earned;
            expected_shop += spent;
            if h.cash < 0 || h.cash != start + earned - spent {
                return Err(format!(
                    "Household {id} budget mismatch at tick {}.",
                    self.tick
                ));
            }
        }
        for (index, site) in self.workplaces.iter().enumerate() {
            if site.capacity == 0 || slots[index] > site.capacity {
                return Err(format!(
                    "Workplace {index} over capacity at tick {}.",
                    self.tick
                ));
            }
        }
        if expected_pay < 0
            || self.external.payroll != expected_pay
            || self.external.shop != expected_shop
        {
            return Err(format!("External account mismatch at tick {}.", self.tick));
        }
        if self.total_money() != initial {
            return Err(format!("Money changed at tick {}.", self.tick));
        }
        Ok(())
    }
}

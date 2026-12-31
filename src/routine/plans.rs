//! A household may agree on a next activity. Walking, time, interruptions,
//! payments and completion all still belong to the ordinary minute step.
use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MorningPlan {
    household: usize,
    member: usize,
    action: Activity,
    opens: u16,
    closes: u16,
    started: Option<u16>,
}

impl World {
    /// Today's normal wake-up minute on the town clock.
    pub fn waking_at(&self, resident: usize) -> u16 {
        Clock::for_day(self.seed, resident, self.tick / TICKS_PER_DAY).wake % 1440
    }
}

impl Game {
    pub fn plan(&self, member: usize, action: Activity) -> Result<MorningPlan, String> {
        if member > 1 || !matches!(action, Talk | Shower | Breakfast) {
            return Err("Choose a resident and a morning activity.".into());
        }
        let w = self.world();
        let lives = w
            .routines()
            .filter(|r| r.stage == Stage::Context)
            .ok_or("Start a town with full routines first.")?;
        if w.tick >= crate::MAX_TICK || w.tick % TICKS_PER_DAY >= LAST {
            return Err("The morning is over.".into());
        }
        let mut opens = (w.tick * 15) as u16;
        let mut closes = u16::MAX;
        for k in 0..2 {
            if action != Talk && k != member {
                continue;
            }
            let id = self.active * 2 + k;
            let m = &lives.people[id];
            let clock = Clock::for_day(w.seed, id, w.tick / TICKS_PER_DAY);
            opens = opens.max(clock.wake);
            closes = closes.min(clock.due);
            if m.priority {
                return Err("An on-time departure is already promised.".into());
            }
            if m.done & action.flag() != 0 {
                return Err("Already done this morning.".into());
            }
            if m.activity == action {
                return Err("Already under way.".into());
            }
            if m.activity == Finished || w.residents[id].phase != Phase::Home {
                return Err("Already out for the day.".into());
            }
        }
        if action == Breakfast && w.households[self.active].cash < MEAL_PRICE {
            return Err("A meal costs 3.25 kr.".into());
        }
        if action == Breakfast {
            // Hunger grows once at the end of each quarter, after the kitchen.
            let remaining = (u32::from(closes) / 15).saturating_sub(w.tick + 1);
            let hunger = w.residents[2 * self.active + member].hunger;
            if u32::from(hunger) + remaining < 20 {
                return Err("Not hungry enough to cook before departure.".into());
            }
        }
        if opens + u16::from(action.length()) + 1 > closes && action == Talk {
            return Err("No six minutes together before the first departure.".into());
        }
        if opens + 2 >= closes {
            return Err("Too late to start before leaving.".into());
        }
        Ok(MorningPlan {
            household: self.active,
            member,
            action,
            opens,
            closes,
            started: None,
        })
    }
}

impl MorningPlan {
    pub fn household(&self) -> usize {
        self.household
    }

    pub fn member(&self) -> usize {
        self.member
    }

    pub fn action(&self) -> Activity {
        self.action
    }

    /// Absolute minute of the earliest scheduled departure involved.
    pub fn closes(&self) -> u16 {
        self.closes
    }

    pub fn opens(&self) -> u16 {
        self.opens
    }

    pub fn started(&self) -> Option<u16> {
        self.started
    }

    pub fn expired(&self, tick: u32) -> bool {
        self.started.is_some() || tick * 15 >= self.closes as u32
    }

    pub(super) fn offer(&mut self, f: &mut Family, h: usize, now: u16) {
        if self.household != h
            || self.started.is_some()
            || now < self.opens
            || now + 2 >= self.closes
            || f.stage != Stage::Context
        {
            return;
        }
        let k = self.member;
        let action = self.action;
        let available = |i: usize| {
            f.people[i].phase == Phase::Home
                && now >= f.clocks[i].wake
                && now < f.clocks[i].due
                && f.minds[i].activity != Finished
                && f.minds[i].done & action.flag() == 0
                && !f.minds[i].priority
        };
        if !available(k) || (action == Talk && !available(1 - k)) {
            return;
        }
        if action.exclusive() && f.minds[1 - k].activity == action {
            return;
        }
        if action == Breakfast && (f.wallet.cash < MEAL_PRICE || f.people[k].hunger < 20) {
            return;
        }
        if f.minds[k].activity != action {
            if f.minds[k].activity == Talk {
                cancel_pair(f.minds, f.stats);
            }
            for i in 0..2 {
                if action == Talk || i == k {
                    if f.minds[i].activity.length() > 0 {
                        f.stats.interrupted += 1;
                    }
                    f.minds[i].start(action, now);
                }
            }
        }
        self.started = Some(now);
    }
}

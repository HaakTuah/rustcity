//! Optional household routines. Scores are integer utilities and every home advances
//! under the same rules. The display selection never enters the decision loop.
use crate::seed::sample;
use crate::{Game, Household, Phase, Resident, World, MEAL_PRICE, TICKS_PER_DAY};

mod floor;
pub use floor::IndoorCache;
mod persist;
mod plans;
pub use plans::MorningPlan;
mod priority;
pub use priority::Priority;
mod record;
pub use record::MorningRecord;
pub(crate) use record::Observation;

pub(crate) const FIRST: u32 = 23; // [05:30, 05:45)
pub(crate) const LAST: u32 = 36; // last departure at 09:00
const SHOWER: u8 = 15;
const STOVE: u8 = 23;
const SEATS: [u8; 2] = [70, 72];
const EXIT: [u8; 2] = [110, 111];
const BEDS: [u8; 2] = [79, 92];

/// Cumulative experimental stages. Legacy games have no routine state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Stage {
    Personal = 1,
    Shared,
    Social,
    Indoor,
    Avoid,
    Context,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Activity {
    #[default]
    Free,
    Pack,
    Shower,
    Breakfast,
    Talk,
    Door,
    Finished,
}
use Activity::*;

impl Activity {
    fn length(self) -> u8 {
        match self {
            Pack => 5,
            Shower => 12,
            Breakfast => 11,
            Talk => 6,
            _ => 0,
        }
    }
    fn flag(self) -> u8 {
        1 << self as u8
    }
    fn exclusive(self) -> bool {
        matches!(self, Shower | Breakfast)
    }
    fn target(self, member: usize) -> u8 {
        match self {
            Shower => SHOWER,
            Breakfast => STOVE,
            Talk => SEATS[member],
            Door | Finished => EXIT[member],
            _ => BEDS[member],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Bond {
    pub warmth: u8,
    pub trust: u8,
    pub meetings: u16,
    pub last_minute: u16,
}

/// One directed link to the other member. Identity is the resident index XOR 1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Mind {
    pub hygiene_need: u8,
    pub social_need: u8,
    pub orderliness: u8,
    pub sociability: u8,
    pub punctuality: u8,
    pub appetite: u8,
    pub bond: Bond,
    pub showers: u16,
    pub breakfasts: u16,
    pub delays: u16,
    pub priority: bool,
    pub activity: Activity,
    pub position: u8,
    pub remaining: u8,
    pub since: u16,
    pub delay: u8,
    done: u8,
}

impl Mind {
    fn new(seed: u64, id: usize) -> Self {
        let draw = |key| (sample(seed, id, key) % 61) as u8;
        Self {
            hygiene_need: 38 + draw(401),
            social_need: 32 + draw(402),
            orderliness: 20 + draw(403),
            sociability: 20 + draw(404),
            punctuality: 20 + draw(405),
            appetite: 20 + draw(406),
            bond: Bond::default(),
            showers: 0,
            breakfasts: 0,
            delays: 0,
            priority: false,
            activity: Free,
            position: BEDS[id % 2],
            remaining: 0,
            since: 0,
            delay: 0,
            done: 0,
        }
    }

    fn start(&mut self, act: Activity, minute: u16) {
        self.activity = act;
        self.remaining = act.length();
        self.since = if act == Free { 0 } else { minute };
    }
    fn reset(&mut self, member: usize) {
        self.start(Free, 0);
        self.position = BEDS[member];
        self.priority = false;
        self.delay = 0;
        self.done = 0;
        self.hygiene_need = (self.hygiene_need + 44).min(100);
        self.social_need = (self.social_need + 36).min(100);
    }
    fn participated(&mut self, partner: Mind, now: u16) {
        self.social_need = self.social_need.saturating_sub(72);
        self.bond.warmth = (self.bond.warmth + 2 + self.sociability / 15).min(100);
        self.bond.trust = (self.bond.trust + 1 + partner.punctuality / 24).min(100);
        self.bond.meetings += 1;
        self.bond.last_minute = now;
        self.done |= Talk.flag();
        self.start(Free, 0);
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counts {
    pub decisions: u32,
    pub shower_races: u32,
    pub stove_races: u32,
    pub refusals: u32,
    pub cancelled_chats: u32,
    pub meetings: u32,
    pub interrupted: u32,
    pub unpaid_meals: u32,
    pub paths: u32,
    pub steps: u32,
    pub conflicts: u32,
    pub replans: u32,
    pub encroachments: u32,
    pub unresolved: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Routines {
    pub stage: Stage,
    pub people: Vec<Mind>,
    pub counts: Counts,
    pub(crate) priorities: Vec<Priority>,
}

impl Game {
    /// Choose an experiment only at the creation of the town.
    pub fn enable_routines(&mut self, stage: Stage) -> Result<(), String> {
        let w = &mut self.world;
        if w.tick != 0 || w.routines.is_some() {
            return Err("Choose one routine mode before advancing the clock.".into());
        }
        w.routines = Some(Box::new(Routines::new(w.seed, w.residents.len(), stage)));
        Ok(())
    }

    /// An explicit choice for the selected resident. A passive visit never does this.
    pub fn on_time(&mut self, member: usize) -> Result<(), String> {
        if member > 1 {
            return Err("Choose member 0 or 1.".into());
        }
        let i = self.active * 2 + member;
        let w = &mut self.world;
        if w.tick >= crate::MAX_TICK || w.tick % TICKS_PER_DAY >= w.planned_departure(i) {
            return Err("Make this decision before the scheduled departure.".into());
        }
        let lives = w
            .routines
            .as_mut()
            .ok_or("Start a game with routines first.")?;
        if lives.people[i].priority {
            return Err("Already prioritising departure.".into());
        }
        let pair = &mut lives.people[i & !1..(i & !1) + 2];
        if pair[member].activity == Talk {
            cancel_pair(pair, &mut lives.counts);
        }
        pair[member].priority = true;
        Ok(())
    }
}

impl World {
    pub fn routines(&self) -> Option<&Routines> {
        self.routines.as_deref()
    }
}

fn cancel_pair(pair: &mut [Mind], stats: &mut Counts) {
    for m in pair {
        if m.activity == Talk {
            m.start(Free, 0);
        }
    }
    stats.cancelled_chats += 1;
}

#[derive(Clone, Copy)]
struct Clock {
    due: u16,
    wake: u16,
}

impl Clock {
    fn for_day(seed: u64, id: usize, day: u32) -> Self {
        let due =
            ((day * TICKS_PER_DAY + crate::schedule::departure_slot(seed, id, day)) * 15) as u16;
        Self {
            due,
            wake: due - (17 + (sample(seed, id, 800 + day) % 71) as u16),
        }
    }
}

struct Family<'a> {
    minds: &'a mut [Mind],
    people: &'a mut [Resident],
    wallet: &'a mut Household,
    shop: &'a mut i64,
    stats: &'a mut Counts,
    clocks: [Clock; 2],
    stage: Stage,
    first: usize,
    priority: Priority,
}

#[derive(Default)]
struct Proposals {
    first: [Option<Activity>; 2],
    displaced: [Option<Activity>; 2],
}

impl Family<'_> {
    fn available(&self, k: usize, now: u16) -> bool {
        let c = self.clocks[k];
        self.people[k].phase == Phase::Home
            && now >= c.wake
            && now < c.due + 15 * u16::from(self.minds[k].delay)
            && !matches!(self.minds[k].activity, Finished | Door)
    }

    fn spare(&self, k: usize, now: u16) -> u16 {
        self.clocks[k].due.saturating_sub(now)
    }

    fn utility(&self, k: usize, act: Activity, now: u16) -> i32 {
        let m = self.minds[k];
        let r = &self.people[k];
        let spare = i32::from(self.spare(k, now));
        let slack = spare - i32::from(act.length()) - 2;
        let urgency = match act {
            Pack => 54 + i32::from(m.orderliness),
            Shower => i32::from(m.hygiene_need) * 2 + i32::from(m.orderliness),
            Breakfast => i32::from(r.hunger) * 3 + i32::from(m.appetite),
            Talk => {
                i32::from(m.social_need) * 2
                    + i32::from(m.sociability)
                    + i32::from(m.bond.warmth) / 2
                    + i32::from(m.bond.trust) / 4
            }
            _ => 0,
        };
        let risk = if slack < 0 {
            (-slack) * (i32::from(m.punctuality) / 3)
        } else {
            0
        };
        if self.stage < Stage::Context {
            return urgency - risk;
        }
        // Nonlinear relief, current budget, practice and relationship recency.
        // Only feasible actions are evaluated, rather than a fixed number of slots.
        let (need, gain, extra) = match act {
            Breakfast => {
                let share = (MEAL_PRICE * 100 / self.wallet.cash.max(1)).min(100) as i32;
                (
                    i32::from(r.hunger),
                    55,
                    i32::from(m.breakfasts.min(12)) * 2 - share,
                )
            }
            Shower => (i32::from(m.hygiene_need), 80, 0),
            Talk => {
                let other = self.minds[1 - k];
                let since = now.saturating_sub(m.bond.last_minute);
                let recent = if m.bond.meetings > 0 && since < 1440 {
                    18
                } else {
                    0
                };
                let compatibility = 25 - i32::from(m.sociability.abs_diff(other.sociability)) / 2;
                (
                    i32::from(m.social_need),
                    72,
                    compatibility + i32::from(other.social_need) / 5 - recent,
                )
            }
            _ => (i32::from(r.fatigue), 5, 0),
        };
        let relief = need * need - (need - gain).max(0).pow(2);
        let score = urgency + relief / 90 + extra;
        score * 30 / (30 + i32::from(act.length())) - risk
    }

    // Both proposals observe the same pre-commit state. The other member must
    // independently request conversation. A proposal is not a reservation.
    fn choose(&self, k: usize, now: u16, allow_talk: bool) -> (Activity, Option<Activity>) {
        let m = self.minds[k];
        let spare = self.spare(k, now);
        let p = self.minds[1 - k];
        if spare <= 2 || (m.priority && spare <= 12) {
            return (Door, None);
        }
        let mut best = if spare <= 11 { (90, Door) } else { (50, Free) };
        // Hold this minute's needs, feasible tasks and tie order fixed.
        // This identifies a change of mind here, not a different workday.
        let mut personal = best;
        for act in [Shower, Breakfast, Talk, Pack] {
            if m.done & act.flag() != 0
                || (act.exclusive() && (self.stage < Stage::Shared || p.activity == act))
                || (act == Breakfast
                    && (self.wallet.cash < MEAL_PRICE || self.people[k].hunger < 20))
                || (act == Talk
                    && (self.stage < Stage::Social
                        || !allow_talk
                        || m.priority
                        || p.priority
                        || !self.available(1 - k, now)
                        || p.activity != Free
                        || p.done & Talk.flag() != 0))
                || (m.priority && u16::from(act.length()) + 3 > spare)
            {
                continue;
            }
            let score = self.utility(k, act, now);
            if score > personal.0 {
                personal = (score, act);
            }
            let score = score + self.priority.weight(act);
            if score > best.0 {
                best = (score, act);
            }
        }
        (best.1, (best.1 != personal.1).then_some(personal.1))
    }

    fn propose(&mut self, now: u16) -> Proposals {
        let mut proposals = Proposals::default();
        for (k, bid) in proposals.first.iter_mut().enumerate() {
            if self.minds[k].activity == Free && self.available(k, now) {
                self.stats.decisions += 1;
                let (choice, previous) = self.choose(k, now, true);
                *bid = Some(choice);
                proposals.displaced[k] = previous;
            }
        }
        let mut bids = proposals.first;
        if bids.contains(&Some(Talk)) && bids != [Some(Talk); 2] {
            self.stats.refusals += 1;
            for (k, bid) in bids.iter_mut().enumerate() {
                if *bid == Some(Talk) {
                    *bid = Some(self.choose(k, now, false).0);
                }
            }
        }
        if bids[0] == bids[1] && bids[0].is_some_and(Activity::exclusive) {
            if bids[0] == Some(Shower) {
                self.stats.shower_races += 1;
            } else {
                self.stats.stove_races += 1;
            }
            // One claim, one owner. Reconsider the loser's alternatives next minute.
            bids[1 - self.first] = None;
        }
        for (k, act) in bids.into_iter().enumerate() {
            if let Some(a) = act {
                self.minds[k].start(a, now);
            }
        }
        proposals
    }

    fn complete(&mut self, k: usize) {
        let m = &mut self.minds[k];
        let r = &mut self.people[k];
        match m.activity {
            Pack => r.fatigue = r.fatigue.saturating_sub(5),
            Shower => {
                m.showers += 1;
                m.hygiene_need = m.hygiene_need.saturating_sub(80);
            }
            Breakfast => {
                // No charge at intent time. A bike purchase may have spent the money since.
                if self.wallet.cash >= MEAL_PRICE {
                    self.wallet.cash -= MEAL_PRICE;
                    *self.shop += MEAL_PRICE;
                    r.hunger = r.hunger.saturating_sub(55);
                    r.meals += 1;
                    m.breakfasts += 1;
                } else {
                    self.stats.unpaid_meals += 1;
                }
            }
            _ => unreachable!(),
        }
        m.done |= m.activity.flag();
        m.start(Free, 0);
    }

    fn progress(&mut self, now: u16) {
        let mut arrived = [false; 2];
        for (k, ok) in arrived.iter_mut().enumerate() {
            let m = self.minds[k];
            *ok = self.available(k, now) && m.position == m.activity.target(k) && m.since < now;
        }
        if self.minds.iter().any(|m| m.activity == Talk) {
            let x = self.minds[0];
            let y = self.minds[1];
            if x.activity != Talk
                || y.activity != Talk
                || x.since != y.since
                || x.remaining != y.remaining
                || !self.available(0, now)
                || !self.available(1, now)
            {
                cancel_pair(self.minds, self.stats);
            } else if arrived == [true, true] {
                // Six complete joint minutes. Neither arrival nor an invitation pays out.
                for m in &mut *self.minds {
                    m.remaining -= 1;
                }
                if self.minds[0].remaining == 0 {
                    self.minds[0].participated(y, now + 1);
                    self.minds[1].participated(x, now + 1);
                    self.stats.meetings += 1;
                }
            }
        }
        for (k, ok) in arrived.iter().enumerate() {
            let m = &mut self.minds[k];
            if *ok && matches!(m.activity, Shower | Breakfast | Pack) {
                m.remaining -= 1;
                if m.remaining == 0 {
                    self.complete(k);
                }
            }
        }
    }

    fn minute(&mut self, now: u16, cache: &mut IndoorCache) -> Proposals {
        // A punctual resident may interrupt an existing commitment at the door deadline.
        for k in 0..2 {
            let m = self.minds[k];
            if self.available(k, now)
                && self.spare(k, now) <= 2
                && (m.priority || m.punctuality >= 58)
                && m.activity.length() > 0
            {
                if m.activity == Talk {
                    cancel_pair(self.minds, self.stats);
                } else {
                    self.minds[k].start(Free, 0);
                }
                self.stats.interrupted += 1;
            }
        }
        let proposals = self.propose(now);
        self.progress(now);
        if self.stage >= Stage::Indoor {
            floor::move_together(self.minds, self.first, self.stage, self.stats, cache);
            return proposals;
        }
        for (k, m) in self.minds.iter_mut().enumerate() {
            if !matches!(m.activity, Free | Finished) {
                m.position = m.activity.target(k);
            }
        }
        proposals
    }
}

impl Routines {
    fn new(seed: u64, n: usize, stage: Stage) -> Self {
        Self {
            stage,
            people: (0..n).map(|i| Mind::new(seed, i)).collect(),
            counts: Counts::default(),
            priorities: vec![Priority::Personal; n / 2],
        }
    }

    pub(crate) fn depart(&mut self, id: usize) -> bool {
        let m = &mut self.people[id];
        let ready = m.activity == Door && m.position == EXIT[id % 2];
        if m.activity == Talk {
            cancel_pair(&mut self.people[id & !1..(id & !1) + 2], &mut self.counts);
        }
        self.people[id].start(Finished, 0);
        ready
    }
}

#[cfg(test)]
mod tests;

//! One routed game. Requests are bound to the session in which they were made.
//! Viewing an old receipt or comparing with an unplayed morning cannot advance it.
mod day;
mod morning;
mod replay;

pub use day::{Day, Home, Trip};
pub use morning::{Absence, Event, Moment};
pub use replay::{MAX_ORDERS, MAX_SESSION_BYTES};

use crate::{
    save::checksum, Activity, Game, IndoorCache, Map, MorningPlan, MorningRecord, Stage, World,
    MAX_TICK, TICKS_PER_DAY,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Select(usize),
    Priority(crate::Priority),
    Bike,
    OnTime(usize),
    Plan(usize, Activity),
    Cancel,
}

/// The time is an absolute minute, as in MorningRecord. Starting a request
/// does not guarantee completion. Interruptions are still part of the routine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanOutcome {
    Pending,
    Started(u16),
    Expired(u16),
    Cancelled(u16),
    Replaced(u16),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Origin {
    map: Map,
    seed: u64,
    plan: u64,
    streets: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    origin: Arc<Origin>,
    tick: u32,
    sequence: usize,
    household: usize,
    action: Action,
    outcome: Option<PlanOutcome>,
}

impl Request {
    pub fn tick(&self) -> u32 {
        self.tick
    }
    pub fn sequence(&self) -> usize {
        self.sequence
    }
    pub fn household(&self) -> usize {
        self.household
    }
    pub fn action(&self) -> Action {
        self.action
    }
    pub fn outcome(&self) -> Option<PlanOutcome> {
        self.outcome
    }
}

pub struct Session {
    game: Game,
    origin: Arc<Origin>,
    cache: IndoorCache,
    orders: Vec<Request>,
    pending: Vec<MorningPlan>,
    minutes: Vec<MorningRecord>,
    days: Vec<Day>,
}

impl Session {
    pub fn new(plan: &str, streets: &str, seed: u64) -> Result<Self, String> {
        let game = Game::routed(plan, streets, seed)?;
        let origin = Origin {
            map: game.world().map,
            seed,
            plan: checksum(plan.as_bytes()),
            streets: checksum(streets.as_bytes()),
        };
        Self::opening(game, origin)
    }

    fn opening(mut game: Game, origin: Origin) -> Result<Self, String> {
        game.enable_routines(Stage::Context)?;
        Ok(Self {
            origin: Arc::new(origin),
            days: vec![Day::new(game.world())],
            game,
            cache: IndoorCache::default(),
            orders: vec![],
            pending: vec![],
            minutes: vec![],
        })
    }

    pub fn world(&self) -> &World {
        self.game.world()
    }
    pub fn active(&self) -> usize {
        self.game.active()
    }
    pub fn game_bytes(&self) -> Vec<u8> {
        self.game.save()
    }
    pub fn orders(&self) -> &[Request] {
        &self.orders
    }
    pub fn today(&self) -> usize {
        self.days.len() - 1
    }
    pub fn day(&self, day: usize) -> Option<&Day> {
        self.days.get(day)
    }

    /// Completed minutes within the latest tick. The two minds are read before
    /// quarter-hour departures settle, even if this home was not selected then.
    pub fn minutes(&self, home: usize) -> &[MorningRecord] {
        let first = self.minutes.partition_point(|m| m.household < home);
        let end = self.minutes.partition_point(|m| m.household <= home);
        &self.minutes[first..end]
    }

    pub fn pending(&self, home: usize) -> Option<&MorningPlan> {
        self.index(home).ok().map(|i| &self.pending[i])
    }

    fn index(&self, home: usize) -> Result<usize, usize> {
        self.pending
            .binary_search_by_key(&home, MorningPlan::household)
    }

    pub fn request(&self, action: Action) -> Request {
        Request {
            origin: Arc::clone(&self.origin),
            tick: self.world().tick,
            household: self.active(),
            sequence: self.orders.len(),
            action,
            outcome: None,
        }
    }

    fn resolve(&mut self, index: usize, outcome: PlanOutcome) {
        let home = self.pending.remove(index).household();
        let order = self
            .orders
            .iter_mut()
            .rev()
            .find(|r| r.household == home && r.outcome == Some(PlanOutcome::Pending))
            .expect("a pending morning always has an accepted request");
        order.outcome = Some(outcome);
    }

    pub fn order(&mut self, mut request: Request) -> Result<(), String> {
        // Arc identity rejects an event from a previous scene even after an
        // identical reload. Its address is never serialized or used by the rules.
        if !Arc::ptr_eq(&request.origin, &self.origin)
            || request.tick != self.world().tick
            || request.sequence != self.orders.len()
            || request.household != self.active()
        {
            return Err("This request is out of date. Choose again.".into());
        }
        if self.orders.len() >= MAX_ORDERS {
            return Err("This session has reached its order limit.".into());
        }
        let h = request.household;
        let now = (request.tick * 15) as u16;
        match request.action {
            Action::Select(home) => self.game.select(home)?,
            Action::Priority(aim) => {
                self.game.set_priority(aim)?;
                self.days.last_mut().unwrap().homes[h].priority = aim;
            }
            Action::Bike => {
                self.game.buy_bike()?;
                let home = &mut self.days.last_mut().unwrap().homes[h];
                let cash = self.game.world().households[h].cash;
                home.bike_cost = home.cash - cash;
                home.cash = cash;
            }
            Action::Plan(member, action) => {
                let plan = self.game.plan(member, action)?;
                let index = match self.index(h) {
                    Ok(i) => {
                        self.resolve(i, PlanOutcome::Replaced(now));
                        i
                    }
                    Err(i) => i,
                };
                self.pending.insert(index, plan);
                request.outcome = Some(PlanOutcome::Pending);
            }
            Action::OnTime(member) => {
                self.game.on_time(member)?;
                self.days
                    .last_mut()
                    .unwrap()
                    .promised_departure(2 * h + member, now);
                if let Ok(i) = self.index(h) {
                    let p = &self.pending[i];
                    if p.member() == member || p.action() == Activity::Talk {
                        self.resolve(i, PlanOutcome::Cancelled(now));
                    }
                }
                // An interrupted conversation changes both residents immediately.
                for id in [2 * h, 2 * h + 1] {
                    self.days.last_mut().unwrap().trips[id].mind =
                        self.game.world().routines().unwrap().people[id];
                }
            }
            Action::Cancel => {
                let i = self
                    .index(h)
                    .map_err(|_| "This household has no pending request.")?;
                self.resolve(i, PlanOutcome::Cancelled(now));
            }
        }
        self.orders.push(request);
        Ok(())
    }

    pub fn tick(&mut self) -> Result<(), String> {
        if self.world().tick == MAX_TICK {
            return Err("The 28-day experiment has ended.".into());
        }
        self.minutes.clear();
        let day = self.days.last_mut().unwrap();
        self.game.world.step(
            &mut self.cache,
            Some(&mut self.minutes),
            &mut self.pending,
            Some(&mut |a| day.arrival(a)),
        )?;
        let tick = self.world().tick;
        for i in (0..self.pending.len()).rev() {
            let p = &self.pending[i];
            if p.expired(tick) {
                let status = p
                    .started()
                    .map_or(PlanOutcome::Expired(p.closes()), PlanOutcome::Started);
                self.resolve(i, status);
            }
        }
        self.days
            .last_mut()
            .unwrap()
            .record(self.game.world(), &self.minutes);
        if tick % TICKS_PER_DAY == 0 && tick < MAX_TICK {
            self.days.push(Day::new(self.game.world()));
        }
        Ok(())
    }

    /// Most recent accepted decision anywhere in town by this receipt's
    /// cutoff. Selecting another home is navigation. A decision at midnight
    /// belongs to the new morning, never yesterday's closing receipt.
    pub fn last_decision(&self, day: usize) -> Option<&Request> {
        self.day(day)?;
        self.orders.iter().rev().find(|o| {
            (day == self.today() || o.tick / TICKS_PER_DAY <= day as u32)
                && !matches!(o.action, Action::Select(_))
        })
    }

    /// Leave out exactly the last decision. No later decision can become
    /// invalid because of its absence. Replay earlier requests, including
    /// those at the same tick, through the ordinary order and tick methods.
    pub fn without_last_decision(&self, day: usize) -> Result<Day, String> {
        let removed = self
            .last_decision(day)
            .ok_or("No decision in this history.")?;
        let end = self.world().tick.min((day as u32 + 1) * TICKS_PER_DAY);
        let mut replay = Self::opening(self.game.restart_routed()?, (*self.origin).clone())?;
        for order in &self.orders[..removed.sequence] {
            while replay.world().tick < order.tick {
                replay.tick()?;
            }
            replay.order(replay.request(order.action))?;
        }
        // Only household selections can follow. They cannot change a Day.
        while replay.world().tick < end {
            replay.tick()?;
        }
        Ok(replay.days.swap_remove(day))
    }

    /// Re-run this opening without player decisions. Only the requested day's
    /// receipt escapes, through the current tick or that day's closing midnight.
    pub fn comparison(&self, day: usize) -> Result<Day, String> {
        if day > self.today() {
            return Err("Choose a day already played.".into());
        }
        let w = self.world();
        let mut game = self.game.restart_routed()?;
        game.enable_routines(Stage::Context)?;
        let mut cache = IndoorCache::default();
        let begin = day as u32 * TICKS_PER_DAY;
        while game.world().tick < begin {
            game.tick_with_paths(&mut cache)?;
        }
        let mut receipt = Day::new(game.world());
        let mut minutes = Vec::new();
        while game.world().tick < w.tick.min(begin + TICKS_PER_DAY) {
            minutes.clear();
            game.world.step(
                &mut cache,
                Some(&mut minutes),
                &mut [],
                Some(&mut |a| receipt.arrival(a)),
            )?;
            receipt.record(game.world(), &minutes);
        }
        Ok(receipt)
    }
}

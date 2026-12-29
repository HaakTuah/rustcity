//! The same town and choices drive a native command line and the browser.
//! A visit is a read. The only write target is the household chosen at the start.
mod ledger;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;
use ledger::Before;
pub use ledger::{Day, Trip};
use rustcity::{
    Activity, Game, IndoorCache, Map, MorningPlan, MorningRecord, Stage, TICKS_PER_DAY,
};
pub const HOMES: usize = 250;
pub const CLOSE: u32 = 84;
pub const WEEK: u32 = 7 * TICKS_PER_DAY;
pub const OPEN: u32 = 27;
pub const DEFAULT_SEED: u32 = 20261205;
pub const RULES: u32 = 1;

pub struct Week {
    pub game: Game,
    pub control: Game,
    pub days: Vec<Day>,
    pub home: usize,
    pub view: usize,
    pub frames: Vec<MorningRecord>,
    pending: Option<(u8, usize, MorningPlan)>,
    pub notices: Vec<[usize; 5]>,
    live_cache: IndoorCache,
    base_cache: IndoorCache,
}

impl Week {
    pub fn new(map: Map, seed: u32, home: usize) -> Result<Self, String> {
        if !matches!(map, Map::RustCity | Map::LongyearCity) || home >= HOMES {
            return Err("Select one of the two towns and an existing home.".into());
        }
        let mut game = Game::town(map, HOMES, u64::from(seed))?;
        game.enable_routines(Stage::Context)?;
        game.select(home)?;
        let mut start = Self {
            game: game.clone(),
            control: game,
            days: Vec::new(),
            home,
            view: home,
            frames: Vec::new(),
            pending: None,
            notices: Vec::new(),
            live_cache: IndoorCache::default(),
            base_cache: IndoorCache::default(),
        };
        start.days.push(Day::new(start.game.world()));
        let until = if (home == 130 && seed == DEFAULT_SEED)
            || (home == 189 && map == Map::RustCity && seed == 20261227)
        {
            OPEN
        } else {
            start.wake_slot()
        };
        start.advance(until)?;
        start.frames.clear();
        Ok(start)
    }
    fn wake_slot(&self) -> u32 {
        let w = self.game.world();
        let a = w.waking_at(2 * self.home);
        let b = w.waking_at(2 * self.home + 1);
        u32::from(a.min(b)) / 15
    }
    pub fn now(&self) -> u32 {
        self.game.world().tick
    }
    pub fn day(&self) -> usize {
        self.days.len() - 1
    }
    pub fn at_night(&self) -> bool {
        self.now() % TICKS_PER_DAY == CLOSE
    }
    pub fn done(&self) -> bool {
        self.now() >= WEEK
    }
    pub fn progress(&self) -> (i64, u16) {
        let w = self.game.world();
        (
            w.households[self.home].cash,
            w.routines().unwrap().people[self.home * 2].bond.meetings,
        )
    }
    /// Curated challenges have tested solutions. Other addresses and seeds
    /// are open weeks, without a promise that a particular target is reachable.
    pub fn goal(&self) -> Option<(i64, u16)> {
        let w = self.game.world();
        if self.home != 130 || w.seed != u64::from(DEFAULT_SEED) {
            return None;
        }
        Some(if w.map == Map::LongyearCity {
            (62_500, 3)
        } else {
            (37_500, 2)
        })
    }
    pub fn won(&self) -> bool {
        let (cash, talks) = self.progress();
        self.done() && self.goal().is_some_and(|(kr, n)| cash >= kr && talks >= n)
    }
    fn notice(&mut self, what: u8, member: usize, time: usize, event: usize) {
        self.notices
            .push([self.day(), time, what as usize, member, event]);
    }
    fn tick(&mut self, observe: bool) -> Result<(), String> {
        let t = self.now();
        let logging = (27..=84).contains(&(t % 96));
        let before = logging.then(|| Before::read(self.game.world()));
        let parallel = logging.then(|| Before::read(self.control.world()));
        let mut records = vec![];
        let asked = self.pending.as_mut().map(|p| &mut p.2);
        self.game
            .tick_planned(&mut self.live_cache, asked, Some(&mut records))?;
        self.control.tick_with_paths(&mut self.base_cache)?;
        let day = self.days.last_mut().unwrap();
        for f in records.iter().filter(|f| f.household == self.home) {
            let [a, b] = f.minds;
            day.minutes.push([
                f.minute % 1440,
                a.activity as u16,
                a.remaining.into(),
                b.activity as u16,
                b.remaining.into(),
                a.bond.meetings,
                a.showers,
                b.showers,
                a.breakfasts,
                b.breakfasts,
                f.contested.map_or(0, |c| c as u16),
            ]);
        }
        if observe {
            self.frames.extend(
                records
                    .into_iter()
                    .filter(|f| f.household == self.home || f.household == self.view),
            );
        }
        if self.pending.as_ref().is_some_and(|p| p.2.expired(t + 1)) {
            let (action, member, plan) = self.pending.take().unwrap();
            let started = plan.started();
            let time = started.map_or(((t + 1) * 15) as usize, usize::from) % 1440;
            self.notice(action, member, time, if started.is_some() { 1 } else { 2 });
        }
        let day = self.days.last_mut().unwrap();
        let w = self.game.world();
        let base = self.control.world();
        if let Some(events) = before {
            events.record(w, &mut day.trips);
        }
        if let Some(events) = parallel {
            events.record(base, &mut day.base);
        }
        day.settle(w, base);
        if w.tick % 96 == 0 && w.tick < WEEK {
            self.days.push(Day::new(w));
        }
        Ok(())
    }
    /// Turns stop at the evening, even when a player asks to skip farther.
    pub fn advance(&mut self, n: u32) -> Result<(), String> {
        if n == 0 || n > CLOSE || self.done() || self.at_night() || self.view != self.home {
            return Err("No turn available.".into());
        }
        self.frames.clear();
        let amount = n.min(CLOSE - self.now() % 96);
        for _ in 0..amount {
            self.tick(n == 1)?;
        }
        Ok(())
    }
    fn sleep(&mut self) -> Result<(), String> {
        if !self.at_night() || self.view != self.home {
            return Err("Come home before ending the day.".into());
        }
        self.frames.clear();
        while self.now() % 96 != 0 {
            self.tick(false)?;
        }
        if !self.done() {
            self.advance(self.wake_slot())?;
        }
        Ok(())
    }
    pub fn ask(&mut self, what: u8, member: usize) -> Result<(), String> {
        if self.done() || member > 1 || self.view != self.home {
            return Err("No such order.".into());
        }
        let time = (self.now() as usize % 96) * 15;
        match what {
            1 => {
                self.game.buy_bike()?;
                self.days
                    .last_mut()
                    .unwrap()
                    .settle(self.game.world(), self.control.world());
            }
            2 => {
                self.game.on_time(member)?;
                if self
                    .pending
                    .as_ref()
                    .is_some_and(|(task, k, _)| *task == 3 || *k == member)
                {
                    self.pending = None;
                }
            }
            3..=5 => {
                let task = match what {
                    3 => Activity::Talk,
                    4 => Activity::Breakfast,
                    _ => Activity::Shower,
                };
                let plan = self.game.plan(member, task)?;
                self.pending = Some((what, member, plan));
            }
            6 => {
                self.pending.take().ok_or("Nothing is planned.")?;
            }
            _ => return Err("Unknown order.".into()),
        }
        self.frames.clear();
        self.notice(what, member, time, 0);
        Ok(())
    }
    /// Stable command protocol. It is also the on-disk list of player orders.
    pub fn apply(&mut self, op: u32, arg: u32) -> Result<(), String> {
        match op {
            1 => self.advance(arg),
            2 if arg == 0 => self.sleep(),
            3 if arg == 0 => self.ask(1, 0),
            4..=7 if arg < 2 => self.ask((op - 2) as u8, arg as usize),
            8 if arg == 0 => self.ask(6, 0),
            9 if arg < HOMES as u32 => {
                self.view = arg as usize;
                self.frames.clear();
                Ok(())
            }
            _ => Err("Unknown game command.".into()),
        }
    }
    pub fn fingerprint(&self) -> String {
        // A regression marker over the full canonical world, including individual
        // balances, memory, position and phase, not just a total for the town.
        let hash = self
            .game
            .save()
            .iter()
            .fold(0xcbf29ce484222325_u64, |h, x| {
                (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
            });
        format!("{hash:016x}")
    }
}

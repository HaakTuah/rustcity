//! A headless, fixed-step town. Only explicit commands may write from the player's view.
#![forbid(unsafe_code)]

mod audit;
pub mod buildings;
mod mapped;
mod model;
pub mod play;
pub mod roads;
mod routine;
mod routing;
pub use routine::{
    Activity, Bond, Counts, IndoorCache, Mind, MorningPlan, MorningRecord, Priority, Routines,
    Stage,
};
mod save;
mod schedule;
mod seed;
mod step;
mod town;

pub use mapped::{source_id, PER_METRE, PLAN_LIMIT};
pub use model::*;
pub use routing::RoadTrip;
pub use save::MAX_SAVE_BYTES;

impl Game {
    pub fn new(households: usize, seed: u64) -> Result<Self, String> {
        Self::town(Map::RustCity, households, seed)
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn select(&mut self, id: usize) -> Result<(), String> {
        if id >= self.world.households.len() {
            return Err("Select an existing household.".into());
        }
        self.active = id;
        Ok(())
    }

    /// A household bike plan covers both members. Trips already underway keep their countdown.
    pub fn buy_bike(&mut self) -> Result<(), String> {
        if self.world.tick == MAX_TICK {
            return Err("The 28-day experiment has ended.".into());
        }
        let buyer = &mut self.world.households[self.active];
        if buyer.bike {
            return Err("This household already has a bike plan.".into());
        }
        if buyer.cash < BIKE_PRICE {
            return Err("Save enough for the bike plan first.".into());
        }
        buyer.cash -= BIKE_PRICE;
        self.world.external.shop += BIKE_PRICE;
        buyer.bike = true;
        Ok(())
    }

    pub fn tick(&mut self) -> Result<(), String> {
        self.world
            .step(&mut IndoorCache::disabled(), None, &mut [], None)
    }

    /// Same rules and ledger as tick(). Discard this scratch space on any change of floor.
    pub fn tick_with_paths(&mut self, cache: &mut IndoorCache) -> Result<(), String> {
        self.world.step(cache, None, &mut [], None)
    }

    /// As tick_with_paths, plus within-step records for active mornings only,
    /// in household then minute order. Always use World at tick boundaries.
    pub fn tick_observed(&mut self, cache: &mut IndoorCache) -> Result<Vec<MorningRecord>, String> {
        let mut records = Vec::new();
        self.world.step(cache, Some(&mut records), &mut [], None)?;
        Ok(records)
    }

    /// Advance one turn with a request made before the turn began. The request
    /// names its own household. Changing the camera never redirects an order.
    pub fn tick_planned(
        &mut self,
        cache: &mut IndoorCache,
        plan: Option<&mut MorningPlan>,
        records: Option<&mut Vec<MorningRecord>>,
    ) -> Result<(), String> {
        let plans = plan.map_or(&mut [][..], std::slice::from_mut);
        self.world.step(cache, records, plans, None)
    }
}

pub const TICKS_PER_DAY: u32 = 96;
pub const SHIFT_TICKS: u8 = 32;
pub const MAX_HOUSEHOLDS: usize = 1_000;
pub const MAX_TICK: u32 = TICKS_PER_DAY * 28;
pub const WAGE: i64 = 6_300;
pub const MEAL_PRICE: i64 = 325;
pub const BIKE_PRICE: i64 = 4_500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Map {
    Fixture,
    RustCity,
    LongyearCity,
    MappedRustCity,
    MappedLongyearCity,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    pub id: String,
    pub east_100um: i32,
    pub south_100um: i32,
    pub capacity: usize,
    pub uncertainty_m: Option<u32>,
}

pub type Workplace = Place;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Household {
    pub home: Place,
    pub cash: i64,
    pub bike: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Home,
    Outbound(u8),
    Working(u8),
    Inbound(u8),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resident {
    pub household: usize,
    pub job: usize,
    pub walk_ticks: u8,
    pub phase: Phase,
    pub hunger: u8,
    pub fatigue: u8,
    pub shifts: u32,
    pub denials: u32,
    pub meals: u32,
    pub travel_ticks: u32,
    pub missed: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct External {
    pub payroll: i64,
    pub shop: i64,
}

/// Append-only indices are stable IDs. Capacity usage is derived from the current phases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct World {
    pub map: Map,
    pub seed: u64,
    pub tick: u32,
    pub households: Vec<Household>,
    pub residents: Vec<Resident>,
    pub workplaces: Vec<Workplace>,
    pub external: External,
    pub(crate) routines: Option<Box<crate::Routines>>,
    pub(crate) streets: Option<std::sync::Arc<crate::routing::StreetPlan>>,
}

/// View state is saved with the world, never passed to the step function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Game {
    pub(crate) world: World,
    pub(crate) active: usize,
}

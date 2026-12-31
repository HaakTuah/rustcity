//! Only Apply commits decisions or advances the single Town. The renderer
//! reads its latest tick and may project as many or as few people as it likes.
mod commands;
mod playback;
#[cfg(test)]
mod tests;

use crate::storage::Preview;
use bevy::prelude::*;
pub use commands::display_tick;
pub use playback::Crossing;
use rustcity::{
    Map,
    play::{Action, Request, Session},
};

const SEED: u64 = 20261227;
const FIRST_VIEW: u32 = 27;
const SUGGESTED: usize = 106;

#[derive(Resource)]
pub struct Town(pub Session);

impl Town {
    pub fn entered(&self) -> bool {
        self.0
            .orders()
            .iter()
            .any(|r| matches!(r.action(), Action::Select(_)))
    }

    pub fn open(valley: bool) -> Result<Self, String> {
        let files = crate::inputs::files(valley)?;
        Self::start(files.city, files.plan, files.streets)
    }

    fn checked(city: &str, session: Session) -> Result<Self, String> {
        if session.world().map.mapped_name() != Some(city) {
            return Err("The plan and streets belong to a different settlement.".into());
        }
        Ok(Self(session))
    }

    fn start(city: &str, plan: &str, streets: &str) -> Result<Self, String> {
        let mut town = Self::checked(city, Session::new(plan, streets, SEED)?)?;
        for _ in 0..FIRST_VIEW {
            town.0.tick()?;
        }
        Ok(town)
    }

    fn restore(valley: bool, text: &str) -> Result<Self, String> {
        let files = crate::inputs::files(valley)?;
        Self::checked(files.city, Session::load(files.plan, files.streets, text)?)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Fly,
    Inside,
    Follow,
}

#[derive(Resource)]
pub struct View {
    pub valley: bool,
    pub generation: u64,
    pub screen: Screen,
    pub member: usize,
    pub previous: Option<usize>,
    pub marker: usize,
    pub pace: u8,
    pub focus: u64,
    pub overview: u64,
    pub notice: String,
    pub shown: usize,
    pub reduced: bool,
    /// Optional distance already travelled on this day's outward leg, in
    /// units of 100 micrometres. This cursor never enters a save or an order.
    pub review: Option<u64>,
    /// End of a player-requested replay, always on the committed part of the trip.
    pub replay_to: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Order(Action),
    Enter(usize),
    Visit(usize),
    Member(usize),
    Fly,
    Follow(usize),
    Focus(usize),
    Pace(u8),
    Step(u32),
    Save,
    Load(usize),
    Switch,
    Reset,
    Shown(usize),
    Inspect {
        resident: usize,
        distance: u64,
    },
    Replay {
        resident: usize,
        first: u64,
        last: u64,
    },
    Reduced,
}

struct Input {
    generation: u64,
    tick: u32,
    sequence: usize,
    focus: u64,
    intent: Intent,
    request: Option<Request>,
    preview: Option<Preview>,
    roof: Option<(u64, String)>,
}

#[derive(Resource, Default)]
pub struct Inbox {
    inputs: Vec<Input>,
    overflow: bool,
}

impl Inbox {
    pub fn send(&mut self, view: &View, town: &Town, intent: Intent) {
        self.enqueue(view, town, intent, None, None);
    }

    pub fn confirm(&mut self, view: &View, town: &Town, intent: Intent, preview: Preview) {
        self.enqueue(view, town, intent, None, Some(preview));
    }

    pub fn send_roof(
        &mut self,
        view: &View,
        town: &Town,
        roof: &crate::landscape::Roof,
        home: usize,
    ) {
        self.enqueue(
            view,
            town,
            Intent::Enter(home),
            Some((roof.generation, roof.key.clone())),
            None,
        );
    }

    fn enqueue(
        &mut self,
        view: &View,
        town: &Town,
        intent: Intent,
        roof: Option<(u64, String)>,
        preview: Option<Preview>,
    ) {
        if self.inputs.len() == 32 {
            self.overflow = true;
            return;
        }
        let request = match intent {
            Intent::Order(a) => Some(town.0.request(a)),
            Intent::Enter(h) => Some(town.0.request(Action::Select(h))),
            Intent::Visit(id) => Some(town.0.request(Action::Select(id / 2))),
            _ => None,
        };
        self.inputs.push(Input {
            generation: view.generation,
            tick: town.0.world().tick,
            sequence: town.0.orders().len(),
            focus: view.focus,
            intent,
            request,
            preview,
            roof,
        });
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Input,
    Apply,
    Present,
    Hud,
}

pub struct Play;

impl Plugin for Play {
    fn build(&self, app: &mut App) {
        let town = app.world().resource::<Town>();
        let crossing = Crossing::at(town);
        let view = View {
            valley: town.0.world().map == Map::MappedLongyearCity,
            generation: 1,
            screen: Screen::Fly,
            member: 1,
            previous: None,
            marker: SUGGESTED,
            pace: 0,
            focus: 0,
            overview: 0,
            notice: String::new(),
            shown: town.0.world().residents.len(),
            reduced: false,
            review: None,
            replay_to: None,
        };
        info!(
            "RUSTCITY_OPEN valley={} tick={} residents={}",
            view.valley, crossing.tick, view.shown
        );
        app.insert_resource(view)
            .insert_resource(crossing)
            .init_resource::<Inbox>()
            .init_resource::<playback::Tempo>()
            .init_resource::<commands::Away>()
            .configure_sets(
                Update,
                (Stage::Input, Stage::Apply, Stage::Present, Stage::Hud).chain(),
            )
            .add_systems(
                Update,
                (commands::apply, playback::run, playback::replay)
                    .chain()
                    .in_set(Stage::Apply),
            );
    }
}

pub fn travelled(s: &Session, id: usize) -> Option<u64> {
    let trip = s.day(s.today())?.trips.get(id)?;
    trip.departed?;
    let distance = if trip.arrived.is_some() {
        s.world().road_trip(id)?.distance_100um
    } else {
        s.world().road_offset_100um(id)?
    };
    (distance > 0).then_some(distance)
}

pub fn person(id: usize) -> String {
    let names = [
        "Oda", "Even", "Eli", "Siv", "Noah", "Ane", "Åse", "Lars", "Siri", "Ada", "Kai", "Ivar",
        "Ida", "Liv", "Vera", "Mats", "Henrik", "Mina", "Knut", "Nora", "Sander", "Ola", "Frida",
        "Stian", "Maja", "Eirik", "Arne", "Eira", "Hilde", "Leif", "Lina", "Jens", "Tove", "Aksel",
        "Selma", "Jon", "Petra", "Mia", "Sondre", "Einar",
    ];
    format!("{} {id}", names[id % names.len()])
}

pub fn priority_label(aim: rustcity::Priority) -> &'static str {
    match aim {
        rustcity::Priority::Personal => "Individual choices",
        rustcity::Priority::Together => "Time together",
        rustcity::Priority::Breakfast => "Breakfast first",
    }
}

pub fn clock(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60 % 24, minute % 60)
}

pub fn money(cents: i64) -> String {
    let magnitude = cents.unsigned_abs();
    let sign = if cents < 0 { "−" } else { "" };
    format!("{sign}{}.{:02} kr", magnitude / 100, magnitude % 100)
}

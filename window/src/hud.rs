//! Bevy controls over one read-only session. Menus retain page numbers and,
//! on request, one dated receipt. No UI value determines the next simulation tick.
mod controls;
mod flight;
mod home;
mod journal;
mod menus;
mod morning;
mod residents;
mod style;

use crate::{
    host::{Inbox, Intent, Screen, Stage, Town, View, clock, money, person},
    landscape::{Atlas, Frame, Modal, Roof},
};
use Choice::*;
use bevy::prelude::*;
use rustcity::{
    Activity, BIKE_PRICE, MAX_TICK, Phase, TICKS_PER_DAY,
    play::{Action, Day, Session, Trip},
};
use style::*;

type GameView<'w> = (Res<'w, Town>, Res<'w, View>, Res<'w, Atlas>);

pub struct Hud;

#[cfg(test)]
pub(crate) fn test_keyboard(app: &mut App) {
    app.init_resource::<Book>()
        .init_resource::<controls::Input>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, controls::input.in_set(Stage::Input));
}

impl Plugin for Hud {
    fn build(&self, app: &mut App) {
        app.init_resource::<Book>()
            .init_resource::<controls::Input>()
            .add_systems(Startup, style::fonts)
            .add_observer(controls::press)
            .add_observer(residents::pick)
            .add_systems(
                Update,
                (controls::input, residents::sync, style::scale)
                    .chain()
                    .in_set(Stage::Input),
            )
            .add_systems(
                Update,
                (present, style::feedback).chain().in_set(Stage::Hud),
            );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Live,
    Directory(usize),
    Building(usize),
    People(usize),
    Journal(usize, Leaf),
    Morning(usize, usize),
    Menu,
    Jump,
    Confirm(Intent),
    Help,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Leaf {
    Day,
    Workplace(usize, Queue, Option<usize>),
    Compare(Comparison),
    Orders(usize),
    Minutes,
}

// Visiting a desk focuses that job. Paging holds a stable resident across
// changes of reference, even if the order of relevant workers changes.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Comparison {
    job: Option<usize>,
    worker: Option<usize>,
    last_only: bool,
}

#[derive(PartialEq, Eq)]
struct ReferenceKey {
    generation: u64,
    tick: u32,
    day: usize,
    omitted: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Queue {
    Played,
    NoOrders { return_page: usize },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Choice {
    Send(Intent),
    MoveReview(i32),
    FromRoof(usize),
    Open(Page),
    TextSize,
    Disabled,
}

#[derive(Resource, Default)]
struct Book {
    page: Page,
    preview: Option<crate::storage::Preview>,
    larger: bool,
    proof: Option<(ReferenceKey, Result<Day, String>)>,
}

#[derive(Component)]
struct HudRoot;

#[derive(Clone, PartialEq)]
struct Printed {
    carrying: bool,
    generation: u64,
    tick: u32,
    sequence: usize,
    screen: Screen,
    member: usize,
    focus: u64,
    marker: usize,
    pace: u8,
    shown: usize,
    review: Option<u64>,
    replay_to: Option<u64>,
    reduced: bool,
    notice: String,
    roof: Option<String>,
    ready: bool,
    error: Option<String>,
    size: Vec2,
    page: Page,
    larger: bool,
}

struct Reading<'a> {
    carrying: bool,
    session: &'a Session,
    view: &'a View,
    atlas: &'a Atlas,
    roof: Option<&'a Roof>,
    entered: bool,
}

impl Reading<'_> {
    fn h(&self) -> usize {
        self.session.active()
    }
    fn id(&self) -> usize {
        2 * self.h() + self.view.member
    }
    fn today(&self) -> &Day {
        self.session
            .day(self.session.today())
            .expect("current receipt")
    }
    fn minute(&self) -> u16 {
        (self.session.world().tick * 15 - self.session.today() as u32 * 1440) as u16
    }
    fn back(&self) -> Option<usize> {
        self.session
            .orders()
            .iter()
            .rev()
            .find_map(|o| match o.action() {
                Action::Select(h) if h != self.h() => Some(h),
                _ => None,
            })
    }
    fn world(&self) -> &rustcity::World {
        self.session.world()
    }
    fn diary(&self) -> Choice {
        Open(Page::Journal(self.session.today(), Leaf::Day))
    }
    fn directory(&self) -> Choice {
        Open(Page::Directory(self.view.marker / menus::ROWS))
    }
    fn title(&self) -> &'static str {
        if self.view.valley {
            "LongyearCity"
        } else {
            "RustCity"
        }
    }
}

fn present(
    mut commands: Commands,
    (window, scale): (Single<&Window>, Res<UiScale>),
    fonts: Res<Fonts>,
    (town, view, atlas): GameView,
    (pictures, frame): (Res<crate::landscape::roster::Roster>, Res<Frame>),
    mut book: ResMut<Book>,
    mut last: Local<Option<(Printed, Entity)>>,
) {
    let size = window.size() / scale.0;
    if last
        .as_ref()
        .is_some_and(|(key, _)| key.generation != view.generation)
    {
        book.page = Page::Live;
        book.proof = None;
        book.preview = None;
    }
    let roof = atlas
        .picked
        .as_ref()
        .filter(|p| p.generation == view.generation && view.screen == Screen::Fly && atlas.loaded);
    if matches!(book.page, Page::Building(_)) && roof.is_none() {
        book.page = Page::Live;
    }
    let next = Printed {
        carrying: frame.carrying_bike(),
        generation: view.generation,
        tick: town.0.world().tick,
        sequence: town.0.orders().len(),
        screen: view.screen,
        member: view.member,
        focus: view.focus,
        marker: view.marker,
        pace: view.pace,
        shown: view.shown,
        review: if view.replay_to.is_some() {
            view.review.map(|d| d / 1000 * 1000)
        } else {
            view.review
        },
        replay_to: view.replay_to,
        reduced: view.reduced,
        notice: view.notice.clone(),
        roof: roof.map(|r| r.key.clone()),
        ready: atlas.loaded,
        error: atlas.error.clone(),
        size,
        page: book.page,
        larger: book.larger,
    };
    if last.as_ref().is_some_and(|(key, _)| key == &next) {
        return;
    }
    if let Some((_, old)) = last.take() {
        commands.entity(old).despawn();
    }
    let r = Reading {
        carrying: next.carrying,
        session: &town.0,
        view: &view,
        atlas: &atlas,
        roof,
        entered: town.entered(),
    };
    let mut ui = Sheet::new(&mut commands, &fonts, size, &next);
    if atlas.error.is_some() || !atlas.loaded {
        flight::loading(&mut ui, &r);
    } else {
        menus::header(&mut ui, &r);
        match book.page {
            Page::Live => live(&mut ui, &r),
            page => {
                ui.modal();
                match page {
                    Page::Building(p) => flight::chooser(&mut ui, &r, p),
                    Page::People(h) => residents::show(&mut ui, &r, h, &pictures),
                    Page::Journal(d, leaf) => journal::show(&mut ui, &r, &mut book, d, leaf),
                    Page::Morning(d, row) => morning::show(&mut ui, &r, d, row),
                    _ => menus::show(&mut ui, &r, page, &book),
                }
            }
        }
    }
    menus::credits(&mut ui, &r);
    *last = Some((next, ui.root));
}

fn live(ui: &mut Sheet, r: &Reading) {
    match r.view.screen {
        Screen::Fly => flight::fly(ui, r),
        Screen::Inside => home::inside(ui, r),
        Screen::Follow => home::follow(ui, r),
    }
    menus::notice(ui, r);
}

fn activity(task: Activity) -> &'static str {
    match task {
        Activity::Free => "Free",
        Activity::Pack => "Packing",
        Activity::Shower => "Shower",
        Activity::Breakfast => "Breakfast",
        Activity::Talk => "Talking",
        Activity::Door => "At the door",
        Activity::Finished => "Home",
    }
}

fn moment(value: Option<u16>) -> String {
    value.map_or_else(|| "–".to_owned(), clock)
}

fn difference(actual: i64, reference: i64) -> String {
    let change = actual - reference;
    if change > 0 {
        format!("+{}", money(change))
    } else {
        money(change)
    }
}

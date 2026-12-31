//! Pointer presses are resolved in the ordered input stage. A target belongs to
//! one printed quarter and (for a picked household) one typed roof.
use super::*;

#[derive(Resource, Default)]
pub(super) struct Input {
    pub(super) tab: Option<Focus>,
    pub(super) down: Option<Entity>,
    click: Option<Entity>,
}

pub(super) fn press(event: On<PointerPress>, buttons: Query<&Control>, mut input: ResMut<Input>) {
    if event.button == PointerButton::Primary && buttons.contains(event.entity) {
        input.click = Some(event.entity);
        input.down = input.click;
        input.tab = None;
    }
}

fn keyboard(keys: &ButtonInput<KeyCode>, view: &View, town: &Town, page: Page) -> Option<Choice> {
    use KeyCode::{
        Digit1, Digit2, Escape, KeyB, KeyF, KeyG, KeyH, KeyJ, KeyK, KeyL, KeyT, KeyU, KeyV, Period,
        Space,
    };
    if keys.just_pressed(Escape) {
        return Some(if page == Page::Live && view.review.is_some() {
            Send(Intent::Follow(view.member))
        } else if page == Page::Live {
            Send(Intent::Fly)
        } else {
            Open(Page::Live)
        });
    }
    if let Page::People(h) = page {
        return residents::shortcuts(keys, h, town.0.world().households.len(), view.pace);
    }
    if page != Page::Live {
        return None;
    }
    let game = &town.0;
    if view.screen == Screen::Inside && keys.just_pressed(KeyCode::KeyY) {
        return Some(morning::open(game));
    }
    if view.review.is_some() && keys.just_pressed(Space) {
        return Some(MoveReview(0));
    }
    let basics = [
        (Space, Send(Intent::Pace(u8::from(view.pace == 0)))),
        (Period, Send(Intent::Step(1))),
        (KeyT, Send(Intent::Switch)),
        (KeyG, Send(Intent::Focus(view.marker))),
        (KeyU, Open(Page::Directory(view.marker / menus::ROWS))),
        (KeyCode::KeyP, Open(Page::People(game.active()))),
        (KeyK, Open(Page::Menu)),
        (
            KeyJ,
            if town.entered() {
                Open(Page::Journal(game.today(), Leaf::Day))
            } else {
                Open(Page::Directory(view.marker / menus::ROWS))
            },
        ),
        (KeyL, Open(Page::Confirm(Intent::Load(1)))),
        (KeyV, Open(Page::Confirm(Intent::Save))),
    ];
    let first = basics
        .iter()
        .find_map(|(k, a)| keys.just_pressed(*k).then_some(*a));
    if first.is_some() {
        return first;
    }
    if keys.just_pressed(KeyH) && town.entered() {
        return Some(Send(Intent::Enter(game.active())));
    }
    if view.screen == Screen::Fly {
        return None;
    }
    let home = [
        (KeyB, Intent::Order(Action::Bike)),
        (KeyF, Intent::Follow(view.member)),
        (Digit1, Intent::Member(0)),
        (Digit2, Intent::Member(1)),
    ];
    home.iter()
        .find_map(|(k, a)| keys.just_pressed(*k).then_some(Send(*a)))
}

// A page can be redrawn at midnight, on a new pick or while the clock
// advances. An old tab stop cannot silently focus a different request.
pub(super) struct Focus {
    index: usize,
    choice: Choice,
    page: Page,
    generation: u64,
    sequence: usize,
    roof: Option<String>,
}

impl From<&Control> for Focus {
    fn from(b: &Control) -> Self {
        Self {
            index: b.index,
            choice: b.action,
            page: b.page,
            generation: b.revision.0,
            sequence: b.revision.2,
            roof: b.roof.clone(),
        }
    }
}
impl Input {
    pub(super) fn focused(&self, b: &Control) -> bool {
        self.tab.as_ref().is_some_and(|mark| {
            mark.index == b.index
                && mark.choice == b.action
                && mark.page == b.page
                && mark.generation == b.revision.0
                && mark.sequence == b.revision.2
                && mark.roof == b.roof
        })
    }
}

fn focus(input: &mut Input, keys: &ButtonInput<KeyCode>, buttons: &Query<&Control>) -> bool {
    if !keys.just_pressed(KeyCode::Tab) {
        return false;
    }
    let count = buttons.iter().count();
    if count == 0 {
        return true;
    }
    let reverse = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let main = buttons
        .iter()
        .filter(|b| b.primary)
        .map(|b| b.index)
        .min()
        .unwrap_or(0);
    let current = buttons.iter().find(|b| input.focused(b)).map(|b| b.index);
    let next = match current {
        None => main,
        Some(i) if reverse => (i + count - 1) % count,
        Some(i) => (i + 1) % count,
    };
    input.tab = buttons.iter().find(|b| b.index == next).map(Focus::from);
    true
}

fn selected<'a>(
    state: &mut Input,
    keys: &ButtonInput<KeyCode>,
    buttons: &'a Query<&Control>,
) -> Option<&'a Control> {
    if let Some(id) = state.click.take() {
        return buttons.get(id).ok();
    }
    if !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return None;
    }
    if state.tab.is_some() {
        return buttons.iter().find(|b| state.focused(b));
    }
    buttons.iter().filter(|b| b.primary).min_by_key(|b| b.index)
}

pub(super) fn input(
    mut state: ResMut<Input>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<&Control>,
    mut book: ResMut<Book>,
    mut inbox: ResMut<Inbox>,
    (town, view, atlas): GameView,
) {
    if focus(&mut state, &keys, &buttons) {
        return;
    }
    let choice = if let Some(control) = selected(&mut state, &keys, &buttons) {
        if control.page != book.page
            || control.revision != (view.generation, town.0.world().tick, town.0.orders().len())
        {
            return;
        }
        if let FromRoof(h) = control.action {
            if let Some(roof) = atlas
                .picked
                .as_ref()
                .filter(|r| Some(&r.key) == control.roof.as_ref())
            {
                inbox.send_roof(&view, &town, roof, h);
                book.page = Page::Live;
            }
            state.tab = None;
            return;
        }
        control.action
    } else if atlas.loaded && atlas.error.is_none() {
        let Some(key) = keyboard(&keys, &view, &town, book.page) else {
            return;
        };
        key
    } else {
        return;
    };
    state.tab = None;
    apply(choice, &mut book, &mut inbox, &town, &view);
}

fn apply(choice: Choice, book: &mut Book, inbox: &mut Inbox, town: &Town, view: &View) {
    match choice {
        MoveReview(metres) => {
            let resident = town.0.active() * 2 + view.member;
            if let (Some(cursor), Some(end)) =
                (view.review, crate::host::travelled(&town.0, resident))
            {
                let distance = offset(cursor, end, metres);
                inbox.send(view, town, Intent::Inspect { resident, distance });
            }
        }
        Send(intent) => {
            if matches!(intent, Intent::Save | Intent::Load(_))
                && let Some(snapshot) = book.preview.take()
            {
                inbox.confirm(view, town, intent, snapshot);
            } else {
                inbox.send(view, town, intent);
            }
            if matches!(book.page, Page::People(_))
                && matches!(intent, Intent::Pace(_) | Intent::Step(_))
            {
                return;
            }
            if !matches!(intent, Intent::Shown(_) | Intent::Reduced) {
                book.page = Page::Live;
            }
        }
        Open(page) => {
            if let Some(distance) = view.review.filter(|_| view.replay_to.is_some()) {
                inbox.send(
                    view,
                    town,
                    Intent::Inspect {
                        resident: town.0.active() * 2 + view.member,
                        distance,
                    },
                );
            }
            // Costly reference replay is explicit and through a fixed instant.
            // Pausing here freezes both receipts, never just the viewed home.
            if view.pace != 0
                && matches!(
                    page,
                    Page::Journal(..) | Page::Morning(..) | Page::Confirm(_) | Page::Jump
                )
            {
                inbox.send(view, town, Intent::Pace(0));
            }
            book.preview = matches!(page, Page::Confirm(_))
                .then(|| crate::storage::Preview::read(view.valley));
            book.page = page;
        }
        TextSize => book.larger = !book.larger,
        FromRoof(_) | Disabled => {}
    }
}

// Locate the target from the current cursor only on activation. A moving
// replay keeps the same tab stop while a player considers where to stop.
fn offset(cursor: u64, end: u64, metres: i32) -> u64 {
    cursor
        .saturating_add_signed(i64::from(metres) * i64::from(rustcity::PER_METRE))
        .min(end)
}

#[test]
fn stop_and_step_apply_at_activation_and_clamp_to_actual_travel() {
    let m = rustcity::PER_METRE as u64;
    for cursor in [m, 17 * m, 58 * m] {
        assert_eq!(offset(cursor, 60 * m, 0), cursor);
        assert_eq!(offset(cursor, 60 * m, 2), cursor + 2 * m);
        assert_eq!(offset(cursor, 60 * m, -2), cursor.saturating_sub(2 * m));
    }
    assert_eq!(offset(55 * m, 60 * m, 50), 60 * m);
}

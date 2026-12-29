//! A live town directory. Every pair is a home. Choosing one only reads
//! the two records. Visiting a home uses the same validated command as the journal.
use super::*;
use crate::landscape::roster::{COLUMNS, HEIGHT, ROWS, Roster, WIDTH};

#[derive(Component)]
pub(super) struct Pair {
    pub h: usize,
    pub generation: u64,
}

pub(super) fn pick(
    event: On<PointerPress>,
    pairs: Query<&Pair>,
    mut book: ResMut<Book>,
    mut input: ResMut<controls::Input>,
    view: Res<View>,
) {
    if event.button == PointerButton::Primary
        && matches!(book.page, Page::People(_))
        && let Ok(pair) = pairs.get(event.entity)
        && pair.generation == view.generation
    {
        book.page = Page::People(pair.h);
        input.tab = None;
    }
}

pub(super) fn sync(book: Res<Book>, mut roster: ResMut<Roster>) {
    let open = matches!(book.page, Page::People(_));
    if roster.open != open {
        roster.open = open;
    }
}

pub(super) fn shortcuts(
    keys: &ButtonInput<KeyCode>,
    h: usize,
    count: usize,
    pace: u8,
) -> Option<Choice> {
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Digit0, Digit2, KeyA, KeyP, Period, Space,
    };
    if count < COLUMNS {
        return None;
    }
    let shifted = |delta: usize| Open(Page::People((h + delta) % count));
    [
        (ArrowLeft, shifted(count - 1)),
        (ArrowRight, shifted(1)),
        (ArrowUp, shifted(count - COLUMNS)),
        (ArrowDown, shifted(COLUMNS)),
        (KeyP, Open(Page::Live)),
        (Digit0, Send(Intent::Shown(0))),
        (Digit2, Send(Intent::Shown(2))),
        (KeyA, Send(Intent::Shown(count * 2))),
        (Period, Send(Intent::Step(1))),
        (Space, Send(Intent::Pace(u8::from(pace == 0)))),
    ]
    .into_iter()
    .find_map(|(k, c)| keys.just_pressed(k).then_some(c))
}

pub(super) fn show(ui: &mut Sheet, r: &Reading, h: usize, pictures: &Roster) {
    let homes = &r.world().households;
    let people = &r.world().residents;
    if h >= homes.len() || homes.len() != COLUMNS * ROWS || people.len() != homes.len() * 2 {
        menus::paper(ui, 556., 170., "Town directory");
        ui.line(
            [24., 88.],
            Body,
            INK,
            "This town needs a different directory size.",
        );
        return;
    }
    let mut totals = [0; 3];
    for person in people {
        totals[match person.phase {
            Phase::Home => 0,
            Phase::Working(_) => 1,
            _ => 2,
        }] += 1;
    }
    let small = ui.compact();
    let (paper, grid, rows, increment, actions, button) = if small {
        (724., 650., 250., 229., 488., 212.)
    } else {
        (990., WIDTH, HEIGHT, 304., 646., 318.)
    };
    let title = if small {
        "Day"
    } else {
        "Residents    /    Day"
    };
    menus::paper(
        ui,
        paper,
        594.,
        format!(
            "{title} {}   {}",
            r.session.today() + 1,
            crate::host::display_tick(r.world().tick)
        ),
    );
    for (i, (n, text)) in [
        (0, "None    0"),
        (2, "My home    2"),
        (people.len(), "All    A"),
    ]
    .into_iter()
    .enumerate()
    {
        ui.button(
            [paper - 524. + 136. * i as f32, 16., 126., 36.],
            if r.view.shown == n { ActiveTab } else { Sand },
            text,
            Send(Intent::Shown(n)),
        );
    }
    let groups = [
        ("Home", Color::srgb_u8(41, 137, 142)),
        ("Working", Color::srgb_u8(255, 176, 26)),
        ("Travelling", Color::srgb_u8(225, 65, 34)),
    ];
    for (i, (name, colour)) in groups.into_iter().enumerate() {
        let x = 24. + if small { 149. } else { 177. } * i as f32;
        ui.bar([x, 76., 14., 14.], colour);
        ui.line(
            [x + 22., 71.],
            Strong,
            INK,
            format!("{name}  {}", totals[i]),
        );
    }
    ui.line(
        [if small { 469. } else { 568. }, 72.],
        Body,
        OCEAN,
        format!("Showing {} of {} portraits", r.view.shown, people.len()),
    );
    ui.portraits(
        [if small { 50. } else { 65. }, 108., grid, rows],
        pictures.image.clone(),
        h,
    );
    for row in 0..ROWS {
        ui.line(
            [
                if small { 14. } else { 23. },
                113. + rows / ROWS as f32 * row as f32,
            ],
            Small,
            OCEAN,
            format!("{:03}", row * COLUMNS),
        );
    }
    if small {
        ui.line(
            [24., 372.],
            Strong,
            INK,
            "Residents    /    Each pair shares a home.",
        );
    }
    ui.line(
        [24., if small { 404. } else { 418. }],
        Small,
        OCEAN,
        "Click a pair or use the arrow keys. The number at left is the row’s first home.",
    );
    ui.bar([24., 449., paper - 48., 1.], THREAD);
    ui.line(
        [24., 461.],
        Heading,
        INK,
        format!("Home {h:03}   /   {}", money(homes[h].cash)),
    );
    for k in 0..2 {
        let id = h * 2 + k;
        let trip = r.today().trips[id];
        let x = 24. + increment * k as f32;
        ui.line(
            [x, 499.],
            Strong,
            INK,
            format!("{}   ·   Job {}", person(id), people[id].job),
        );
        ui.line([x, 526.], Body, OCEAN, home::activity_at(trip, r.minute()));
        ui.line(
            [x, 552.],
            Small,
            OCEAN,
            format!("Meals {}    Earned {}", trip.meals, money(trip.wage)),
        );
    }
    let go = if r.entered {
        Intent::Enter(h)
    } else {
        Intent::Focus(h)
    };
    let label = if r.entered {
        format!("Visit home {h:03}")
    } else {
        format!("Find roof {h:03}")
    };
    ui.button([actions, 463., button, 43.], Primary, label, Send(go));
    let mutable = r.world().tick != MAX_TICK;
    ui.button(
        [actions, 521., button / 2. - 6., 43.],
        Dark,
        if r.view.pace == 0 { "Play" } else { "Pause" },
        if mutable {
            Send(Intent::Pace(u8::from(r.view.pace == 0)))
        } else {
            Disabled
        },
    );
    ui.button(
        [actions + button / 2. + 5., 521., button / 2. - 5., 43.],
        Dark,
        "+15 min",
        if mutable {
            Send(Intent::Step(1))
        } else {
            Disabled
        },
    );
}

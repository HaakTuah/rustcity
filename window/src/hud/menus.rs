use super::*;
pub(super) const ROWS: usize = 7;

pub(super) fn header(ui: &mut Sheet, r: &Reading) {
    let view = r.view;
    let valley = view.valley;
    if !ui.compact() {
        ui.box_at(
            [MARGIN, MARGIN, if valley { 304. } else { 220. }, 54.],
            NIGHT,
        );
        ui.bar([11., 11., 4., 32.], WARM);
        ui.line(
            [22., 5.],
            if valley { ClockFace } else { Brand },
            PAPER,
            r.title(),
        );
        ui.line(
            [if valley { 183. } else { 147. }, 18.],
            Strong,
            WARM,
            crate::landscape::place_label(valley).unwrap_or("Map error"),
        );
    }
    let x = if ui.compact() {
        8.
    } else {
        (ui.w * 0.5 - 237.).max(if valley { 331. } else { 246. })
    };
    ui.box_at([x, MARGIN, 476., 54.], NIGHT);
    ui.line(
        [14., 8.],
        Small,
        MIST,
        format!("DAY {}", r.session.today() + 1),
    );
    let finished = r.world().tick == MAX_TICK;
    let mode = match view.pace {
        1 => "Play",
        2 => "Fast",
        _ if finished => "End",
        _ => "Paused",
    };
    ui.line([14., 28.], Small, WARM, mode);
    ui.line(
        [85., 6.],
        ClockFace,
        PAPER,
        crate::host::display_tick(r.world().tick),
    );
    let playing = view.pace != 0;
    ui.button(
        [174., 7., 75., 40.],
        if playing { ActiveTab } else { Dark },
        if playing { "Pause" } else { "Play" },
        if finished {
            Disabled
        } else {
            Send(Intent::Pace(u8::from(!playing)))
        },
    );
    ui.button(
        [255., 7., 62., 40.],
        if view.pace == 2 { ActiveTab } else { Dark },
        "Fast",
        if finished {
            Disabled
        } else {
            Send(Intent::Pace(2))
        },
    );
    ui.button(
        [323., 7., 77., 40.],
        Dark,
        "+15 min",
        if finished {
            Disabled
        } else {
            Send(Intent::Step(1))
        },
    );
    ui.button(
        [406., 7., 63., 40.],
        Dark,
        "Skip",
        if finished { Disabled } else { Open(Page::Jump) },
    );
    ui.box_at(
        [
            ui.w - if ui.compact() { 257. } else { 265. },
            MARGIN,
            249.,
            54.,
        ],
        NIGHT,
    );
    for (i, (name, choice)) in [
        ("Save", Open(Page::Confirm(Intent::Save))),
        ("Load", Open(Page::Confirm(Intent::Load(1)))),
        ("Menu", Open(Page::Menu)),
    ]
    .into_iter()
    .enumerate()
    {
        ui.button([7. + 80. * i as f32, 7., 75., 40.], Dark, name, choice);
    }
}

pub(super) fn credits(ui: &mut Sheet, r: &Reading) {
    let text = match r.atlas.credits() {
        Some(source) if ui.w < 844. => source.to_string(),
        Some(source) => format!("{source}  ·  Fictional residents"),
        None => "Fictional residents".into(),
    };
    ui.box_at(
        [
            MARGIN,
            ui.h - 35.,
            (if r.view.valley { 792_f32 } else { 646. }).min(ui.w - 2. * MARGIN),
            26.,
        ],
        NIGHT,
    );
    ui.line([11., 4.], Small, MIST, text);
}

pub(super) fn has_notice(r: &Reading) -> bool {
    let note = r.view.notice.as_str();
    !matches!(
        note,
        "" | "Paused" | "Playing" | "Fast forward" | "Free flight"
    ) && !note.starts_with("Household ")
        && !note.starts_with("Look for household ")
        && note != person(r.id())
}

pub(super) fn notice(ui: &mut Sheet, r: &Reading) {
    let note = &r.view.notice;
    let compact = ui.compact() && r.view.screen == Screen::Fly;
    if compact {
        ui.box_at([MARGIN, 81., 302., 40.], NIGHT);
        ui.line(
            [14., 8.],
            Strong,
            PAPER,
            format!(
                "{}   ·   {}",
                r.title(),
                crate::landscape::place_label(r.view.valley).unwrap_or("Map error")
            ),
        );
    }
    if !has_notice(r) {
        return;
    }
    let x = if compact { 326. } else { MARGIN };
    let right = if r.view.screen == Screen::Inside {
        424.
    } else {
        MARGIN
    };
    let w = (ui.w - x - right).min(650.);
    let height = if (note.chars().count() as f32 * 8.6) < w - 35. {
        38.
    } else if w < 415. {
        81.
    } else if w < 625. {
        59.
    } else {
        38.
    };
    ui.box_at([x, 81., w, height], NIGHT);
    ui.paragraph([14., 8., w - 28.], WARM, note);
}

pub(super) fn show(ui: &mut Sheet, r: &Reading, page: Page, book: &Book) {
    match page {
        Page::Directory(p) => directory(ui, r, p),
        Page::Menu => menu(ui, r, book.larger),
        Page::Help => help(ui),
        Page::Jump => jump(ui, r),
        Page::Confirm(action) => {
            if let Some(preview) = book.preview.as_ref() {
                confirm(ui, r, action, preview)
            }
        }
        _ => {}
    }
}

pub(super) fn paper(ui: &mut Sheet, w: f32, h: f32, title: impl Into<String>) {
    ui.box_at([(ui.w - w) / 2., (ui.h - h) / 2. + 6., w, h], PAPER);
    ui.line([22., 11.], Title, INK, title);
    ui.button([w - 102., 16., 80., 36.], Sand, "Close", Open(Page::Live));
}

fn directory(ui: &mut Sheet, r: &Reading, p: usize) {
    paper(ui, 688., 548., "Households");
    let homes = &r.world().households;
    let pages = homes.len().div_ceil(ROWS);
    let p = p.min(pages - 1);
    ui.line(
        [24., 67.],
        Body,
        OCEAN,
        if r.entered {
            "Visit another family or find its roof. The clock keeps its current pace."
        } else {
            "Find a home, then click its roof to choose a household."
        },
    );
    let first = p * ROWS;
    for (i, home) in homes.iter().skip(first).take(ROWS).enumerate() {
        let h = first + i;
        let y = 102. + i as f32 * 51.;
        ui.bar([24., y - 5., 640., 1.], THREAD);
        ui.line([24., y + 9.], Strong, INK, format!("{h:03}"));
        ui.line(
            [82., y + 9.],
            Body,
            INK,
            format!("{}  &  {}", person(2 * h), person(2 * h + 1)),
        );
        if homes
            .iter()
            .filter(|other| other.home.id == home.home.id)
            .count()
            > 1
        {
            ui.line([326., y + 11.], Small, OCEAN, "Shared roof");
        }
        ui.button(
            [438., y, 114., 39.],
            if h == r.view.marker { Primary } else { Sand },
            "Find roof",
            Send(Intent::Focus(h)),
        );
        if r.entered {
            ui.button(
                [558., y, 106., 39.],
                Dark,
                if h == r.h() { "Return" } else { "Visit" },
                Send(Intent::Enter(h)),
            );
        }
    }
    ui.button(
        [24., 480., 112., 39.],
        Sand,
        "Previous",
        Open(Page::Directory((p + pages - 1) % pages)),
    );
    ui.line([158., 490.], Strong, INK, format!("{} / {pages}", p + 1));
    ui.button(
        [248., 480., 91., 39.],
        Sand,
        "Next",
        Open(Page::Directory((p + 1) % pages)),
    );
    ui.button(
        [348., 480., 103., 39.],
        Sand,
        "+ 5 pages",
        Open(Page::Directory((p + 5) % pages)),
    );
    if let Some(h) = homes.iter().position(|home| {
        homes
            .iter()
            .filter(|p| p.home.id == home.home.id)
            .nth(1)
            .is_some()
    }) {
        ui.button(
            [463., 480., 201., 39.],
            Dark,
            "Find a shared roof",
            Send(Intent::Focus(h)),
        );
    }
}

fn menu(ui: &mut Sheet, r: &Reading, large: bool) {
    paper(ui, 556., 524., "Game menu");
    let name = if r.view.valley {
        "RustCity"
    } else {
        "LongyearCity"
    };
    let place = crate::landscape::place_label(!r.view.valley).unwrap_or("Map error");
    let city = format!("{name}  ·  {place}");
    ui.line([24., 71.], Strong, INK, "Switch settlement");
    ui.button([24., 99., 508., 41.], Primary, city, Send(Intent::Switch));
    ui.line(
        [24., 150.],
        Small,
        OCEAN,
        "Each city keeps its place until you quit. Save to keep it longer.",
    );
    ui.bar([24., 188., 508., 1.], THREAD);
    ui.line([24., 202.], Strong, INK, "Residents shown");
    for (i, (label, n)) in [
        ("None", 0),
        ("Household", 2),
        ("All", r.world().residents.len()),
    ]
    .into_iter()
    .enumerate()
    {
        ui.button(
            [24. + 171. * i as f32, 231., 165., 38.],
            if r.view.shown == n { ActiveTab } else { Sand },
            label,
            Send(Intent::Shown(n)),
        );
    }
    ui.line(
        [24., 279.],
        Small,
        OCEAN,
        "The whole town keeps living at every display setting.",
    );
    ui.button(
        [24., 316., 248., 39.],
        Dark,
        if r.view.reduced {
            "Use full motion"
        } else {
            "Reduce motion"
        },
        Send(Intent::Reduced),
    );
    ui.button(
        [284., 316., 248., 39.],
        Dark,
        if large {
            "Standard text"
        } else {
            "Larger text"
        },
        TextSize,
    );
    ui.button(
        [24., 371., 248., 39.],
        Dark,
        "Controls & rules",
        Open(Page::Help),
    );
    ui.button(
        [284., 371., 248., 39.],
        Sand,
        "Start over…",
        Open(Page::Confirm(Intent::Reset)),
    );
    ui.button(
        [24., 423., 508., 39.],
        Dark,
        "View residents   ·   P",
        Open(Page::People(r.h())),
    );
    ui.line(
        [24., 478.],
        Small,
        OCEAN,
        "Homes, interiors and jobs are fictional. Map data is for play only.",
    );
}

fn help(ui: &mut Sheet) {
    paper(ui, 716., 550., "Controls & rules");
    let lines = [
        (
            "Explore",
            "WASD fly    Q / E height    Shift fast    Arrows or drag turn",
        ),
        (
            "Pick",
            "Click a roof or use R at the pin. G finds the marked home.",
        ),
        (
            "People",
            "1 / 2 select    F follow    H return    U homes    P residents    J journal",
        ),
        (
            "Clock",
            "Space play or pause    Period adds 15 min    T switch city",
        ),
        (
            "Keys",
            "Tab focus    Enter choose    Esc close or fly    Y household plans",
        ),
        (
            "Storage",
            "V save    L load    K open menu    One local save per city",
        ),
        (
            "Requests",
            "One per home. A new request replaces the pending one.",
        ),
        (
            "Routine",
            "Talk 6 min, meal 11, shower 12. Add time to walk there.",
        ),
        (
            "Departure",
            "Leave on time may cut off tasks. Missed doors cost 15 min.",
        ),
        (
            "Work",
            "Earlier arrivals take places first. Ties use a seeded rotation.",
        ),
        ("Bikes", "Both ride from the next leg, even on later days."),
        (
            "Maps",
            "Game routes do not establish public or cycling access.",
        ),
    ];
    for (i, (name, body)) in lines.into_iter().enumerate() {
        let y = 72. + i as f32 * 38.;
        ui.line([24., y], Strong, OCEAN, name);
        ui.line([156., y], Body, INK, body);
    }
}

fn confirm(ui: &mut Sheet, r: &Reading, action: Intent, preview: &crate::storage::Preview) {
    let (title, detail, name) = match action {
        Intent::Load(_) => (
            "Load saved town?",
            "This replaces unsaved play in this city with its last local save.",
            "Load town",
        ),
        Intent::Reset => (
            "Start a new morning?",
            "This replaces unsaved play in this city. Your local save stays intact.",
            "Start over",
        ),
        _ => (
            "Save this town?",
            "This writes the current city to its local slot, replacing any earlier save.",
            "Save town",
        ),
    };
    paper(ui, 520., 300., title);
    let slot = &preview.text;
    let fresh = matches!(slot, Ok(None));
    let checkpoint = slot.as_ref().map_err(Clone::clone).and_then(|v| {
        v.as_ref()
            .map(|text| r.session.checkpoint(text))
            .transpose()
    });
    let available = matches!(checkpoint, Ok(Some(_)));
    let write_new = action == Intent::Save && fresh;
    let blocked = (matches!(action, Intent::Load(_)) && !available)
        || (action == Intent::Save && slot.is_err());
    ui.line(
        [24., 76.],
        Strong,
        OCEAN,
        format!(
            "Now    {}   ·   Day {}   ·   {}",
            r.title(),
            r.session.today() + 1,
            crate::host::display_tick(r.world().tick)
        ),
    );
    let previous = match checkpoint {
        Ok(Some((n, _))) if n == MAX_TICK => format!(
            "Saved    {}   ·   Day {}   ·   24:00",
            r.title(),
            n / TICKS_PER_DAY
        ),
        Ok(Some((n, _))) => format!(
            "Saved    {}   ·   Day {}   ·   {}",
            r.title(),
            1 + n / TICKS_PER_DAY,
            clock((15 * (n % TICKS_PER_DAY)) as u16)
        ),
        Ok(None) => "No save for this town yet".into(),
        Err(_) => "Could not read this checkpoint".into(),
    };
    ui.line(
        [24., 109.],
        Strong,
        if available { OCEAN } else { INK },
        previous,
    );
    let error = checkpoint.as_ref().err();
    let reopen = match (&checkpoint, action) {
        (Ok(Some((_, Some(home)))), Intent::Load(_)) => Some(*home),
        _ => None,
    };
    let warning = if let Some(home) = reopen {
        format!(
            "This replaces unsaved play in this city. Choose who to see first in home {home}. Both open the same saved town."
        )
    } else if action == Intent::Reset {
        detail.to_owned()
    } else if let Some(reason) = error {
        if action == Intent::Save && !blocked {
            format!("{reason} Overwriting deletes the old save.")
        } else {
            reason.clone()
        }
    } else if blocked {
        "Save this town first.".into()
    } else {
        detail.to_owned()
    };
    ui.paragraph(
        [24., 147., 470.],
        if error.is_some() { RUST } else { INK },
        warning,
    );
    ui.button(
        [24., 229., if reopen.is_some() { 110. } else { 198. }, 44.],
        if write_new { Sand } else { Primary },
        "Cancel",
        Open(Page::Live),
    );
    if let Some(home) = reopen {
        for member in 0..2 {
            ui.button(
                [142. + member as f32 * 181., 229., 173., 44.],
                Danger,
                format!("Load {}", person(2 * home + member)),
                Send(Intent::Load(member)),
            );
        }
        return;
    }
    ui.button(
        [238., 229., 258., 44.],
        if write_new { Primary } else { Danger },
        if action == Intent::Save && !fresh {
            "Overwrite save"
        } else {
            name
        },
        if blocked { Disabled } else { Send(action) },
    );
}

fn until(r: &Reading, minute: u32) -> Choice {
    let slot = r.world().tick % TICKS_PER_DAY;
    let destination = minute / 15;
    let n = if destination > slot {
        destination - slot
    } else {
        TICKS_PER_DAY + destination - slot
    };
    if r.world().tick + n > MAX_TICK {
        Disabled
    } else {
        Send(Intent::Step(n))
    }
}
pub(super) fn next_landmark(r: &Reading) -> (&'static str, Choice) {
    if r.minute() < 1200 {
        ("Evening", until(r, 1200))
    } else {
        ("Morning", until(r, 405))
    }
}
fn jump(ui: &mut Sheet, r: &Reading) {
    paper(ui, 532., 303., "Skip ahead");
    ui.line(
        [24., 76.],
        Body,
        INK,
        "The whole settlement advances, then pauses.",
    );
    for (i, (when, name)) in [(405, "Morning"), (720, "Noon"), (1200, "Evening")]
        .into_iter()
        .enumerate()
    {
        let y = 114. + i as f32 * 56.;
        let day = if u32::from(r.minute()) >= when {
            "Tomorrow"
        } else {
            "Today"
        };
        ui.button(
            [24., y, 484., 44.],
            Dark,
            format!("{name}    /    {day} at {}", clock(when as u16)),
            until(r, when),
        );
    }
}

//! A dated account of jobs, spending and relationships. The alternative day
//! belongs to the same geography and clock, with every player order removed.
use super::*;
use rustcity::play::PlanOutcome;

mod shift;
mod workplace;
pub(super) use shift::at_work;

fn width(ui: &Sheet) -> f32 {
    if ui.compact() { 724. } else { 924. }
}

pub(super) fn show(ui: &mut Sheet, r: &Reading, book: &mut Book, d: usize, leaf: Leaf) {
    let Some(day) = r.session.day(d) else {
        return;
    };
    let w = width(ui);
    let small = ui.compact();
    let title = if small {
        format!("Home {} / Day {}", r.h(), d + 1)
    } else {
        format!("Home {}   /   Day {}", r.h(), d + 1)
    };
    menus::paper(ui, w, 582., title);
    let open = |tab| Open(Page::Journal(d, tab));
    let ago = if d == r.session.today() && r.world().tick < MAX_TICK {
        format!("Through {}", clock(r.minute()))
    } else {
        "End of day".to_owned()
    };
    ui.line([if small { 286. } else { 346. }, 26.], Strong, OCEAN, ago);
    ui.button(
        [
            if small { 410. } else { 530. },
            16.,
            if small { 97. } else { 138. },
            36.,
        ],
        Sand,
        if small { "Earlier" } else { "Earlier day" },
        if d == 0 {
            Disabled
        } else {
            Open(Page::Journal(d - 1, Leaf::Day))
        },
    );
    ui.button(
        [
            if small { 514. } else { 677. },
            16.,
            if small { 96. } else { 128. },
            36.,
        ],
        Sand,
        if small { "Later" } else { "Later day" },
        if d == r.session.today() {
            Disabled
        } else {
            Open(Page::Journal(d + 1, Leaf::Day))
        },
    );
    let tabs = [
        ("Day record", Leaf::Day),
        (
            if small {
                "No orders"
            } else {
                "Compare · no orders"
            },
            Leaf::Compare(0),
        ),
        ("Orders", Leaf::Orders(0)),
        ("Latest 15 min", Leaf::Minutes),
    ];
    for (i, (title, tab)) in tabs.into_iter().enumerate() {
        let style = if std::mem::discriminant(&leaf) == std::mem::discriminant(&tab) {
            ActiveTab
        } else {
            Sand
        };
        let choice = if tab == Leaf::Minutes && d != r.session.today() {
            Disabled
        } else {
            open(tab)
        };
        let step = (w - 40.) / 4.;
        ui.button(
            [24. + i as f32 * step, 69., step - 8., 40.],
            style,
            title,
            choice,
        );
    }
    match leaf {
        Leaf::Day => record(ui, r, day, d),
        Leaf::Workplace(member, source, page) => {
            let receipt = match source {
                Queue::Played => day,
                Queue::NoOrders => {
                    let Some(reference) = without_orders(ui, r, book, d) else {
                        return;
                    };
                    reference
                }
            };
            workplace::show(ui, r, receipt, d, member, source, page);
        }
        Leaf::Compare(index) => {
            if let Some(reference) = without_orders(ui, r, book, d) {
                comparison(ui, r, d, day, reference, index);
            }
        }
        Leaf::Orders(page) => orders(ui, r, d, page),
        Leaf::Minutes => minutes(ui, r),
    }
}

fn record(ui: &mut Sheet, r: &Reading, day: &Day, d: usize) {
    let small = ui.compact();
    let col = if small { 344. } else { 448. };
    for k in 0..2 {
        let x = 24. + k as f32 * col;
        let id = 2 * r.h() + k;
        let t = day.trips[id];
        let job = r.world().residents[id].job;
        let bond = t.mind.bond;
        let lines = [
            format!(
                "Wake {}   Due {}   Left {}",
                clock(t.wake),
                clock(t.due),
                moment(t.departed)
            ),
            travel(t),
            appointment(t),
            competition(r, day, id),
            format!(
                "Earned {}  ·  Paid {}  ·  Home {}",
                money(t.wage),
                moment(t.paid),
                moment(t.returned)
            ),
            format!(
                "Meals {}    Hunger {}    Fatigue {}",
                t.meals, t.hunger, t.fatigue
            ),
            format!(
                "Warmth {}    Trust {}    Talks {}",
                bond.warmth, bond.trust, bond.meetings
            ),
        ];
        ui.line(
            [x, 129.],
            if small { Strong } else { Heading },
            INK,
            format!("{}   /   Job {job}", person(id)),
        );
        ui.button(
            [
                x + if small { 206. } else { 251. },
                119.,
                if small { 126. } else { 177. },
                36.,
            ],
            Sand,
            "Who got in?",
            Open(Page::Journal(d, Leaf::Workplace(k, Queue::Played, None))),
        );
        for (i, line) in lines.into_iter().enumerate() {
            ui.line(
                [x, 165. + i as f32 * 30.],
                Body,
                if i == 2 { OCEAN } else { INK },
                line,
            );
        }
    }
    let h = day.homes[r.h()];
    ui.bar([24., 381., width(ui) - 48., 1.], THREAD);
    ui.line(
        [24., 396.],
        Strong,
        OCEAN,
        format!(
            "Opening {}   /   Bikes {}   /   Meals {}   /   Wallet {}",
            money(h.opening),
            money(h.bike_cost),
            money(h.meal_cost),
            money(h.cash)
        ),
    );
    ui.line(
        [24., 430.],
        Body,
        INK,
        format!(
            "Talk completed {}    ·    A job pays {} at the end of the shift.",
            moment(h.talked),
            money(rustcity::WAGE)
        ),
    );
    ui.line(
        [24., 463.],
        Body,
        INK,
        "Earlier arrivals go first. For ties, count up from the start ID and wrap to zero.",
    );
    ui.button(
        [24., 512., if small { 234. } else { 328. }, 43.],
        Primary,
        "Compare with no orders",
        Open(Page::Journal(d, Leaf::Compare(0))),
    );
    if let Some(h) = r.back() {
        ui.button(
            [if small { 268. } else { 364. }, 512., 213., 43.],
            Dark,
            format!("Back to home {h}"),
            Send(Intent::Enter(h)),
        );
    }
    ui.button(
        [width(ui) - 232., 512., 208., 43.],
        Dark,
        "Browse homes",
        r.directory(),
    );
}

fn travel(t: Trip) -> String {
    if let Some(at) = t.missed {
        return format!("Missed departure at {}", clock(at));
    }
    if t.departed.is_none() {
        return if t.mind.delay == 0 {
            "No departure yet".into()
        } else {
            format!("Late · next attempt {}", clock(t.due + 15))
        };
    }
    let out = if t.rode_out { "Bike" } else { "Walk" };
    let back = if t.return_duration > 0 {
        format!("  /  Back {} min", t.return_duration)
    } else {
        String::new()
    };
    format!(
        "{out} {} min  ·  In {}{back}",
        t.duration,
        moment(t.arrived)
    )
}

fn appointment(t: Trip) -> String {
    match t.arrived {
        Some(at) if t.won() => format!(
            "Hired at {}   ·   {}",
            clock(at),
            if t.paid.is_some() {
                "Shift complete"
            } else {
                "Pay pending"
            }
        ),
        Some(at) => format!("Turned away at {}   ·   No place", clock(at)),
        None if t.missed.is_some() => "Missed the trip".into(),
        None => "No arrival yet".into(),
    }
}

fn competition(r: &Reading, day: &Day, id: usize) -> String {
    let t = day.trips[id];
    let Some(at) = t.arrived else {
        return "Places decided on arrival".into();
    };
    let role = r.world().residents[id].job;
    let mut tied = 0;
    for (who, p) in day.trips.iter().enumerate() {
        if r.world().residents[who].job != role {
            continue;
        }
        if p.arrived == Some(at) {
            tied += 1;
        }
    }
    if t.places == 0
        && let Some((time, who)) = shift::earlier(r.world(), day, id)
    {
        return format!("Already full · {} hired {}", person(who), clock(time));
    }
    if tied > 1 {
        format!(
            "{} open · rank {} of {tied} · start ID {}",
            t.places, t.rank, t.start
        )
    } else {
        format!("{} open · no tie", t.places)
    }
}

// Both views use the very same receipt. Orders (including a new selection
// at the same tick) have no bearing on a replay that excludes all of them.
fn without_orders<'a>(
    ui: &mut Sheet,
    r: &Reading,
    book: &'a mut Book,
    d: usize,
) -> Option<&'a Day> {
    let key = (r.view.generation, r.world().tick, d);
    if book
        .proof
        .as_ref()
        .is_none_or(|(g, t, i, _)| (*g, *t, *i) != key)
    {
        book.proof = Some((key.0, key.1, d, r.session.comparison(d)));
    }
    match &book.proof.as_ref().expect("requested receipt").3 {
        Ok(out) => Some(out),
        Err(message) => {
            ui.paragraph([24., 151., width(ui) - 48.], RUST, message);
            None
        }
    }
}

fn comparison(ui: &mut Sheet, r: &Reading, d: usize, day: &Day, baseline: &Day, index: usize) {
    let (left, right) = if ui.compact() {
        (177., 445.)
    } else {
        (222., 546.)
    };
    let h = r.h();
    let a = day.homes[h];
    let b = baseline.homes[h];
    ui.line(
        [24., 127.],
        Strong,
        OCEAN,
        "Same day and time. The right side removes all your orders since day one.",
    );
    for (x, name) in [(24., "Resident"), (left, "Your town"), (right, "No orders")] {
        ui.line([x, 165.], Heading, INK, name);
    }
    let others = others(r, day, baseline);
    let mut residents = vec![h * 2, h * 2 + 1];
    if let Some(&other) = others.get(index) {
        residents.push(other);
    }
    for (i, id) in residents.into_iter().enumerate() {
        let y = 204. + i as f32 * 74.;
        ui.bar([24., y - 6., width(ui) - 48., 1.], THREAD);
        ui.line([24., y + 2.], Strong, INK, person(id));
        ui.line(
            [24., y + 28.],
            Small,
            OCEAN,
            format!("Home {} / Job {}", id / 2, r.world().residents[id].job),
        );
        for (x, t) in [(left, day.trips[id]), (right, baseline.trips[id])] {
            ui.line([x, y + 2.], Body, INK, summary(t));
            let bond = t.mind.bond;
            ui.line(
                [x, y + 29.],
                Small,
                OCEAN,
                format!(
                    "Hunger {}   Warmth {}   Trust {}",
                    t.hunger, bond.warmth, bond.trust
                ),
            );
        }
    }
    ui.line(
        [24., 429.],
        Strong,
        INK,
        format!("Wallet {}", difference(a.cash, b.cash)),
    );
    ui.line(
        [left, 429.],
        Strong,
        INK,
        format!("{}  ·  Talk {}", money(a.cash), moment(a.talked)),
    );
    ui.line(
        [right, 429.],
        Strong,
        INK,
        format!("{}  ·  Talk {}", money(b.cash), moment(b.talked)),
    );
    if let Some(&id) = others.get(index) {
        let changed = changed_job(day.trips[id], baseline.trips[id]);
        let why = shift::changed(r.world(), day, baseline, id).unwrap_or_else(|| {
            if changed {
                format!("{} has a different result by this time.", person(id))
            } else {
                format!("{} also works at one of your household’s jobs.", person(id))
            }
        });
        ui.paragraph(
            [24., 460., width(ui) - 48.],
            if changed { RUST } else { OCEAN },
            why,
        );
        ui.button(
            [24., 510., if ui.compact() { 186. } else { 264. }, 43.],
            Primary,
            format!("Visit home {}", id / 2),
            Send(Intent::Visit(id)),
        );
        ui.button(
            [if ui.compact() { 218. } else { 300. }, 510., 198., 43.],
            Dark,
            format!("Next worker  {}/{}", index + 1, others.len()),
            Open(Page::Journal(d, Leaf::Compare((index + 1) % others.len()))),
        );
    }
    if let Some(back) = r.back() {
        ui.button(
            [width(ui) - 266., 510., 242., 43.],
            Dark,
            format!("Back to home {back}"),
            Send(Intent::Enter(back)),
        );
    }
}

fn summary(t: Trip) -> String {
    let result = if t.won() {
        "Hired"
    } else if t.arrived.is_some() {
        "Full"
    } else if t.missed.is_some() {
        "Missed"
    } else {
        "No arrival"
    };
    format!(
        "{result} {}  ·  {}",
        moment(t.arrived.or(t.missed)),
        money(t.wage)
    )
}

fn changed_job(a: Trip, b: Trip) -> bool {
    a.won() != b.won() || a.wage != b.wage || a.missed != b.missed
}

// Prefer the selected resident's workplace, then the other member's.
// Keep unchanged colleagues visible without calling them consequences.
fn others(r: &Reading, day: &Day, baseline: &Day) -> Vec<usize> {
    let people = &r.world().residents;
    let target = people[r.id()].job;
    let second = people[r.id() ^ 1].job;
    let mut ids: Vec<_> = people
        .iter()
        .enumerate()
        .filter_map(|(id, p)| {
            (p.household != r.h() && (p.job == target || p.job == second)).then_some(id)
        })
        .collect();
    ids.sort_by_key(|&id| {
        (
            !changed_job(day.trips[id], baseline.trips[id]),
            people[id].job != target,
            id,
        )
    });
    ids
}

fn orders(ui: &mut Sheet, r: &Reading, d: usize, page: usize) {
    let entries: Vec<_> = r
        .session
        .orders()
        .iter()
        .filter(|o| {
            o.household() == r.h()
                && o.tick() / TICKS_PER_DAY == d as u32
                && !matches!(o.action(), Action::Select(_))
        })
        .rev()
        .collect();
    ui.line(
        [24., 140.],
        Heading,
        INK,
        "Accepted orders   /   Newest first",
    );
    if entries.is_empty() {
        ui.line(
            [24., 192.],
            Body,
            OCEAN,
            "No orders for this household on this day.",
        );
        return;
    }
    for (i, o) in entries.iter().skip(page * 9).take(9).enumerate() {
        let y = 187. + i as f32 * 35.;
        let label = match o.action() {
            Action::Bike => "Bikes for both".into(),
            Action::OnTime(k) => format!("{} · Leave on time", person(2 * r.h() + k)),
            Action::Plan(k, a) => format!("{} · {}", person(2 * r.h() + k), activity(a)),
            Action::Cancel => "Cancel request".into(),
            Action::Select(_) => continue,
        };
        let outcome = match o.outcome() {
            Some(PlanOutcome::Started(at)) => format!("Started {}", clock(at)),
            Some(PlanOutcome::Expired(at)) => format!("Expired {}", clock(at)),
            Some(PlanOutcome::Cancelled(at)) => format!("Cancelled {}", clock(at)),
            Some(PlanOutcome::Replaced(at)) => format!("Replaced {}", clock(at)),
            Some(PlanOutcome::Pending) => "Pending".to_string(),
            None => "Accepted".to_owned(),
        };
        ui.line([24., y], Strong, INK, clock((o.tick() * 15) as u16));
        ui.line([154., y], Body, INK, label);
        ui.line([521., y], Strong, OCEAN, outcome);
    }
    ui.line(
        [24., 526.],
        Small,
        OCEAN,
        "Started tasks may still be interrupted.",
    );
    if page > 0 {
        ui.button(
            [width(ui) - 392., 516., 165., 39.],
            Dark,
            "Newer",
            Open(Page::Journal(d, Leaf::Orders(page - 1))),
        );
    }
    if entries.len() > 9 * (page + 1) {
        ui.button(
            [width(ui) - 216., 516., 167., 39.],
            Dark,
            "Older",
            Open(Page::Journal(d, Leaf::Orders(page + 1))),
        );
    }
}

fn minutes(ui: &mut Sheet, r: &Reading) {
    let slices = r.session.minutes(r.h());
    if slices.is_empty() {
        ui.line(
            [24., 156.],
            Body,
            INK,
            "No morning minutes recorded for this household in the latest quarter hour.",
        );
        return;
    }
    for (x, name) in [
        (24., "Time".to_owned()),
        (151., person(2 * r.h())),
        (398., person(2 * r.h() + 1)),
        (width(ui) - 152., "Contested".to_owned()),
    ] {
        ui.line([x, 133.], Strong, OCEAN, name);
    }
    for (i, record) in slices.iter().enumerate() {
        let y = 164. + i as f32 * 24.;
        ui.line([24., y], Body, INK, clock(record.minute));
        for (k, x) in [151., 398.].into_iter().enumerate() {
            let a = record.minds[k].activity;
            let label = if a == Activity::Finished {
                "Routine over"
            } else if record.minute % 1440 <= r.today().trips[2 * r.h() + k].wake {
                "Sleeping"
            } else {
                activity(a)
            };
            ui.line([x, y], Body, INK, label);
        }
        if let Some(task) = record.contested {
            ui.line([width(ui) - 152., y], Body, RUST, activity(task));
        }
    }
    ui.line(
        [24., 538.],
        Small,
        OCEAN,
        "Completed routine minutes. Departures settle at the end of the quarter hour.",
    );
}

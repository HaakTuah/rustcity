//! Dated accounts of jobs, spending and relationships, with comparisons
//! against the same geography, population and clock.
use super::*;
use rustcity::play::PlanOutcome;

mod compare;
use compare::{comparison, reference};
mod shift;
mod workplace;
pub(super) use shift::{at_work, counterpart, yesterday_full};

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
    let compare = match leaf {
        Leaf::Compare(view) => view,
        Leaf::Workplace(member, ..) => Comparison {
            job: Some(r.world().residents[2 * r.h() + member].job),
            ..default()
        },
        _ => Comparison::default(),
    };
    let tabs = [
        ("Day record", Leaf::Day),
        ("Compare", Leaf::Compare(compare)),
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
                Queue::NoOrders { .. } => {
                    let Some(reference) = reference(ui, r, book, d, false) else {
                        return;
                    };
                    reference
                }
            };
            workplace::show(ui, r, receipt, d, member, source, page);
        }
        Leaf::Compare(view) => {
            if let Some(other) = reference(ui, r, book, d, view.last_only) {
                comparison(ui, r, d, day, other, view);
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
                "Warmth {}   Trust {}   Total talks {}",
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
            "Talk on day {}   {}    ·    A job pays {} at the end of the shift.",
            d + 1,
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
        Open(Page::Journal(d, Leaf::Compare(default()))),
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

fn order_label(action: Action, home: usize) -> String {
    match action {
        Action::Priority(p) => crate::host::priority_label(p).to_string(),
        Action::Bike => "Bikes for both".into(),
        Action::OnTime(k) => format!("{} · Leave on time", person(2 * home + k)),
        Action::Plan(k, a) => format!("{} · {}", person(2 * home + k), activity(a)),
        Action::Cancel => "Cancel request".into(),
        Action::Select(_) => unreachable!("only decisions have a label"),
    }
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
        let label = order_label(o.action(), o.household());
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

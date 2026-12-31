//! A household's dated choices and their consequences, even when it had no camera.
use super::*;
use crate::host::{display_tick, priority_label};
use rustcity::{
    MEAL_PRICE, Priority,
    play::{Absence, Event, Moment},
};

const ROWS: usize = 7;

pub(super) fn talk_button(day: &Day, s: &Session, k: usize) -> (&'static str, Choice) {
    let h = s.active();
    if day.homes[h].talked.is_some() {
        ("Talk finished", open(s))
    } else if day.trips[2 * h + k].mind.activity == Activity::Talk {
        ("Talking now", open(s))
    } else if day
        .morning(h)
        .iter()
        .any(|m| matches!(m.event, Event::Declined(_)))
    {
        ("Talk declined", open(s))
    } else {
        (
            "Talk  ·  6+ min",
            Send(Intent::Order(Action::Plan(k, Activity::Talk))),
        )
    }
}

// Returning at a running pace must leave time to read the card. It stays
// until another order or a new day. The dated marks remain in the history.
fn recent(s: &Session) -> Option<Absence> {
    let gap = s.last_absence(s.active())?;
    if gap.returned.min(MAX_TICK - 1) / TICKS_PER_DAY != s.today() as u32 {
        return None;
    }
    s.orders()
        .last()
        .and_then(|o| matches!(o.action(), Action::Select(_)).then_some(gap))
}

pub(super) fn open(s: &Session) -> Choice {
    let h = s.active();
    let mut d = s.today();
    let mut first = 0;
    if let Some(gap) = recent(s) {
        if let Some(summary) = card::several_days(s, gap) {
            return Open(Page::Morning(summary.day, summary.first));
        }
        // A midnight return can cover an earlier day's entire morning.
        for day in (gap.left as usize / TICKS_PER_DAY as usize..=d).rev() {
            let events = s.day(day).unwrap().morning(h);
            if let Some(row) = events.iter().position(|m| m.during(gap)) {
                d = day;
                first = row.min(events.len().saturating_sub(ROWS));
                break;
            }
        }
    }
    Open(Page::Morning(d, first))
}

fn noun(a: Activity) -> &'static str {
    match a {
        Activity::Shower => "a shower",
        Activity::Talk => "a talk",
        Activity::Breakfast => "breakfast",
        Activity::Pack => "packing",
        Activity::Door | Activity::Finished => "leaving",
        Activity::Free => "waiting",
    }
}

fn name(id: usize) -> String {
    person(id).split_whitespace().next().unwrap().to_string()
}

fn description(m: Moment) -> String {
    let who = person(m.resident);
    let other = person(m.resident ^ 1);
    match m.event {
        Event::Preferred { task, over } => format!(
            "{} led {who} to favour {} over {}.",
            priority_label(m.priority),
            noun(task),
            noun(over)
        ),
        Event::Declined(a) => format!("{who} asked to talk. {other} preferred {}.", noun(a)),
        Event::Contested(a) => {
            let shared = if a == Activity::Shower {
                "shower"
            } else {
                "stove"
            };
            format!("Both wanted the {shared}. {who} got the first turn.")
        }
        Event::Started {
            task: Activity::Talk,
            requested,
            ..
        } => {
            if requested {
                "They took your suggestion. A talk takes 6 min once seated.".into()
            } else {
                "Both chose to talk. It takes 6 min once they sit down.".into()
            }
        }
        Event::Started {
            task,
            requested,
            need,
        } => {
            let why = if requested {
                "at your request".into()
            } else {
                match task {
                    Activity::Breakfast => format!("hunger {need}"),
                    Activity::Shower => format!("hygiene need {need}"),
                    _ => "getting ready for work".into(),
                }
            };
            format!("{who} started {}  ·  {why}", noun(task))
        }
        Event::Talked {
            warmth: [a, b],
            trust: [c, d],
        } => format!(
            "They talked. {} +{a} warmth, +{c} trust. {} +{b} warmth, +{d} trust.",
            name(m.resident),
            name(m.resident ^ 1)
        ),
        Event::Ate { hunger } => format!(
            "{who} ate  ·  spent {}  ·  hunger fell to {hunger}",
            money(MEAL_PRICE)
        ),
        Event::Finished(a) => format!("{who} finished {}.", noun(a)),
        Event::Interrupted {
            task,
            leaving,
            by_order,
        } => {
            if by_order {
                return format!("{who} promised to leave on time. The talk ended without a gain.");
            }
            let reason = if leaving {
                " to get ready to leave"
            } else {
                " before finishing"
            };
            if task == Activity::Talk {
                format!("They stopped talking{reason}. No change in trust.")
            } else {
                format!("{who} stopped {}{reason}.", noun(task))
            }
        }
        Event::Delayed(a) => match a {
            Activity::Door | Activity::Free | Activity::Finished => {
                format!("{who} missed the door. Departure moved back 15 min.")
            }
            _ => format!(
                "{who} was busy with {}. Departure moved back 15 min.",
                noun(a)
            ),
        },
    }
}

fn outcome(t: Trip) -> String {
    if t.paid.is_some() {
        return format!("paid {}", money(t.wage));
    }
    if t.won() {
        return "working".into();
    }
    if t.arrived.is_some() {
        return "full, no pay".into();
    }
    if t.missed.is_some() {
        return "missed work".into();
    }
    if t.departed.is_some() {
        return "travelling".into();
    }
    if t.mind.delay > 0 {
        return "15 min late".into();
    }
    "at home".into()
}

mod card;
pub(super) use card::card;
mod work;

fn priorities(ui: &mut Sheet, r: &Reading, w: f32) {
    let current = r.today().homes[r.h()].priority;
    let width = (w - 64.) / 3.;
    for (i, p) in [Priority::Personal, Priority::Together, Priority::Breakfast]
        .into_iter()
        .enumerate()
    {
        let x = 24. + i as f32 * (width + 8.);
        let active = p == current;
        ui.button(
            [x, 75., width, 37.],
            if active { ActiveTab } else { Sand },
            priority_label(p),
            if active || r.world().tick == MAX_TICK {
                Disabled
            } else {
                Send(Intent::Order(Action::Priority(p)))
            },
        );
        if active {
            ui.bar([x, 112., width, 4.], RUST);
        }
    }
    ui.line(
        [24., 126.],
        Body,
        INK,
        "Goals carry over. Each person can decline. A change only affects future choices.",
    );
}

pub(super) fn show(ui: &mut Sheet, r: &Reading, d: usize, offset: usize) {
    let Some(day) = r.session.day(d) else { return };
    let h = r.h();
    let w = if ui.compact() { 724. } else { 924. };
    let go = |date, row| Open(Page::Morning(date, row));
    menus::paper(ui, w, 582., format!("Home {h}  /  Plans"));
    ui.line([24., 51.], Small, OCEAN, "HOUSEHOLD PRIORITY NOW");
    priorities(ui, r, w);
    let gaps = r.session.absences_on(h, d);
    let list = day.morning(h);
    let first = offset.min(list.len().saturating_sub(ROWS));
    let end = (first + ROWS).min(list.len());
    ui.bar([24., 158., w - 48., 1.], THREAD);
    ui.line(
        [24., 168.],
        Heading,
        INK,
        format!("Day {}  /  Morning choices", d + 1),
    );
    let date = |d: usize| {
        let events = r.session.day(d).unwrap().morning(h);
        let gaps = r.session.absences_on(h, d);
        let first = events
            .iter()
            .position(|m| gaps.iter().any(|&g| m.during(g)))
            .unwrap_or(0);
        go(d, first)
    };
    let earlier = if d > 0 { date(d - 1) } else { Disabled };
    let later = if d < r.session.today() {
        date(d + 1)
    } else {
        Disabled
    };
    ui.button([w - 233., 164., 101., 34.], Sand, "Earlier day", earlier);
    ui.button([w - 124., 164., 100., 34.], Sand, "Later day", later);
    let mut note = String::from("Recorded in every home");
    if let [g] = &gaps[..] {
        note = format!(
            "Away   D{} {} – D{} {}",
            g.left / TICKS_PER_DAY + 1,
            display_tick(g.left),
            (g.returned.min(MAX_TICK - 1)) / TICKS_PER_DAY + 1,
            display_tick(g.returned)
        );
    } else if gaps.len() > 1 {
        note = format!("Away {} times on this day", gaps.len());
    }
    ui.line([24., 192.], Small, OCEAN, note);
    let through = if d < r.session.today() {
        1440
    } else {
        r.minute()
    };
    if let Some((what, why)) = card::missed_talk(day, h, through) {
        ui.line([24., 212.], Small, RUST, format!("{what}  ·  {why}"));
    }
    if !list.is_empty() {
        ui.line(
            [w - 352., 184.],
            Small,
            OCEAN,
            format!("{}–{} of {}", first + 1, end, list.len()),
        );
    }
    ui.button(
        [w - 233., 202., 101., 32.],
        Sand,
        "Earlier",
        if first > 0 {
            go(d, first.saturating_sub(ROWS))
        } else {
            Disabled
        },
    );
    ui.button(
        [w - 124., 202., 100., 32.],
        Sand,
        "Later",
        if end < list.len() {
            go(d, end)
        } else {
            Disabled
        },
    );
    if list.is_empty() {
        ui.line([24., 271.], Heading, OCEAN, "No morning choices yet");
        ui.line(
            [24., 302.],
            Body,
            INK,
            "Visit another home and let time pass. Come back to read their decisions.",
        );
    }
    for (i, m) in list[first..end].iter().enumerate() {
        let y = 238. + i as f32 * 24.;
        let away = gaps.iter().any(|&g| m.during(g));
        if away {
            ui.bar([24., y + 1., 4., 19.], RUST);
            ui.line([84., y + 1.], Small, RUST, "Away");
        }
        ui.line([33., y], Strong, OCEAN, clock(m.minute));
        ui.line([133., y], Body, INK, description(*m));
    }
    ui.bar([24., 407., w - 48., 1.], THREAD);
    for k in 0..2 {
        let id = 2 * h + k;
        let t = day.trips[id];
        let y = 411. + k as f32 * 23.;
        ui.line([24., y], Strong, INK, person(id));
        ui.line(
            [139., y],
            Body,
            OCEAN,
            format!(
                "Due {}    Left {}    Arrived {}",
                clock(t.due),
                moment(t.departed),
                moment(t.arrived)
            ),
        );
        ui.line(
            [w - 242., y],
            Strong,
            if t.arrived.is_some() && !t.won() {
                RUST
            } else {
                INK
            },
            format!("Job {}  ·  {}", r.world().residents[id].job, outcome(t)),
        );
    }
    work::next_step(ui, r, day, d, w);
    let view = Comparison::default();
    ui.line(
        [24., 519.],
        Strong,
        INK,
        format!(
            "Breakfast {}    Cash {}",
            money(day.breakfast_cost(h)),
            money(day.homes[h].cash)
        ),
    );
    ui.line(
        [24., 543.],
        Small,
        OCEAN,
        format!("All meals that day  {}", money(day.homes[h].meal_cost)),
    );
    ui.button(
        [w - 360., 524., 136., 40.],
        Sand,
        "Day journal",
        Open(Page::Journal(d, Leaf::Day)),
    );
    ui.button(
        [w - 215., 524., 191., 40.],
        Dark,
        "What if?  Compare",
        Open(Page::Journal(d, Leaf::Compare(view))),
    );
}

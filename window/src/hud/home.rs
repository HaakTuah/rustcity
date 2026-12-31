use super::*;
use crate::room::SIDEBAR;
use rustcity::{MEAL_PRICE, PER_METRE, WAGE};
mod route_review;

pub(super) fn inside(ui: &mut Sheet, r: &Reading) {
    let h = r.h();
    let id = r.id();
    let now = r.minute();
    let t = r.today().trips[id];
    let wallet = &r.world().households[h];
    ui.box_at([ui.w - SIDEBAR - MARGIN, 87., SIDEBAR, 560.], NIGHT);
    ui.line([19., 7.], Title, PAPER, format!("Home {h}"));
    ui.line([235., 20.], Heading, WARM, money(wallet.cash));
    for k in 0..2 {
        let x = 18. + 180. * k as f32;
        let p = 2 * h + k;
        let trip = r.today().trips[p];
        let selected = k == r.view.member;
        let caption = format!("{}   {}", k + 1, person(p));
        ui.button(
            [x, 60., 170., 38.],
            if selected { ActiveTab } else { Dark },
            caption,
            Send(Intent::Member(k)),
        );
        if selected {
            ui.bar([x + 8., 95., 154., 3.], WARM);
        }
        ui.line(
            [x, 106.],
            Strong,
            if selected { WARM } else { PAPER },
            activity_at(trip, now),
        );
        ui.line(
            [x, 131.],
            Small,
            MIST,
            format!("Up {}  Leave {}", clock(trip.wake), clock(trip.due)),
        );
    }
    ui.bar([18., 161., 350., 1.], DIVIDER);
    let p = &r.world().residents[id];
    let job = p.job;
    let capacity = r.world().workplaces[job].capacity;
    let waiting = t.departed.is_none() && t.missed.is_none();
    let prior = if waiting {
        journal::yesterday_full(r.session, job)
    } else {
        None
    };
    ui.line(
        [18., 172.],
        if prior.is_some() { Strong } else { Heading },
        PAPER,
        format!("{}  /  Job {job}", person(id)),
    );
    if let Some(at) = prior {
        ui.line(
            [208., 173.],
            Small,
            WARM,
            format!("Full at {} yesterday", clock(at)),
        );
    }
    ui.line(
        [18., 202.],
        Body,
        MIST,
        format!(
            "Capacity {capacity}   ·   {} after a full shift",
            money(WAGE)
        ),
    );
    ui.line([18., 227.], Body, PAPER, route(r));
    ui.line(
        [18., 252.],
        Body,
        MIST,
        format!(
            "Hunger {}    Fatigue {}    Social need {}",
            t.hunger, t.fatigue, t.mind.social_need
        ),
    );
    let ride = if waiting {
        let leave = t.due + if t.mind.delay > 0 { 15 } else { 0 };
        let eta = |bike| clock(leave + u16::from(p.commute(bike)) * 15);
        format!("Work ETA    Walk {}    Bike {}", eta(false), eta(true))
    } else {
        format!(
            "Walk {} min    /    Ride {} min",
            u16::from(p.commute(false)) * 15,
            u16::from(p.commute(true)) * 15
        )
    };
    if r.minute() >= 1200 {
        ui.line([18., 277.], Body, PAPER, requests(r));
    } else {
        ui.line([18., 277.], Body, PAPER, ride);
    }
    if wallet.bike {
        ui.line(
            [18., 309.],
            Strong,
            WARM,
            "Both have bikes from the next leg",
        );
    } else {
        ui.button(
            [18., 304., 350., 36.],
            Dark,
            format!("Bikes for both  ·  {}  ·  next leg", money(BIKE_PRICE)),
            Send(Intent::Order(Action::Bike)),
        );
    }
    ui.bar([18., 351., 350., 1.], DIVIDER);
    if now < t.due {
        morning(ui, r, t);
    } else {
        outcome(ui, r, t);
    }
    ui.button(
        [18., 501., 205., 42.],
        Primary,
        format!("Follow {}", person(id)),
        Send(Intent::Follow(r.view.member)),
    );
    ui.button([233., 501., 135., 42.], Dark, "Journal", r.diary());
    navigation(ui, r);
    super::morning::card(ui, r);
}

fn morning(ui: &mut Sheet, r: &Reading, t: Trip) {
    let k = r.view.member;
    if t.mind.priority {
        ui.line([18., 364.], Heading, WARM, "Leaving on time comes first");
        ui.line(
            [18., 397.],
            Body,
            PAPER,
            "This resident will skip conversations.",
        );
        ui.line(
            [18., 426.],
            Body,
            MIST,
            "Set for this morning. Cannot be undone.",
        );
    } else {
        ui.line(
            [18., 361.],
            Small,
            MIST,
            "LET THEM DECIDE OR REQUEST ONE TASK",
        );
        ui.button(
            [18., 384., 170., 36.],
            Dark,
            "Leave on time",
            Send(Intent::Order(Action::OnTime(k))),
        );
        ui.button(
            [198., 384., 170., 36.],
            Dark,
            "Shower  ·  12+ min",
            Send(Intent::Order(Action::Plan(k, Activity::Shower))),
        );
        ui.button(
            [18., 427., 170., 36.],
            Dark,
            format!("Meal  ·  {}", money(MEAL_PRICE)),
            Send(Intent::Order(Action::Plan(k, Activity::Breakfast))),
        );
        let (caption, action) = super::morning::talk_button(r.today(), r.session, k);
        ui.button([198., 427., 170., 36.], Dark, caption, action);
    }
    if let Some(p) = r.session.pending(r.h()) {
        let label = format!(
            "{} · {} from {}",
            person(r.h() * 2 + p.member()),
            if p.action() == Activity::Talk {
                "Talk"
            } else {
                activity(p.action())
            },
            clock(p.opens()),
        );
        ui.line([18., 473.], Small, WARM, label);
        ui.button(
            [292., 467., 76., 29.],
            Dark,
            "Cancel",
            Send(Intent::Order(Action::Cancel)),
        );
    } else if let Some(done) = completed(r.session, k) {
        ui.line(
            [18., 473.],
            Small,
            WARM,
            format!("{done} finished. Now · {}", activity(t.mind.activity)),
        );
    } else if !t.mind.priority {
        ui.line(
            [18., 473.],
            Small,
            MIST,
            "On time locks in. Tasks may delay departure.",
        );
    }
}

/// Use changes on the actual minute receipts. A started task or a failed
/// payment by itself is not evidence that the resident has eaten.
fn completed(session: &Session, k: usize) -> Option<&'static str> {
    session
        .minutes(session.active())
        .iter()
        .rev()
        .find_map(|minute| {
            minute.completed[k].map(|done| {
                if done == Activity::Talk {
                    "Talk"
                } else {
                    activity(done)
                }
            })
        })
}

fn requests(r: &Reading) -> &'static str {
    if r.session.today() + 1 < (MAX_TICK / TICKS_PER_DAY) as usize {
        "Give new requests tomorrow morning."
    } else {
        "Final evening · see the journal."
    }
}

#[test]
fn the_latest_task_must_have_finished_in_this_quarter() -> Result<(), String> {
    let (plan, streets) = crate::sample::track(rustcity::Map::MappedRustCity);
    for (h, should_eat) in [(0, false), (1, true)] {
        let mut s = Session::new(&plan, &streets, crate::sample::SEED)?;
        s.order(s.request(Action::Select(h)))?;
        s.order(s.request(Action::Plan(0, Activity::Breakfast)))?;
        assert_eq!(completed(&s, 0), None);
        let mut ate = false;
        for _ in 0..52 {
            let before = s.world().residents[2 * h].meals;
            s.tick()?;
            if completed(&s, 0) == Some("Breakfast") {
                assert_eq!(s.world().residents[2 * h].meals, before + 1);
                assert_eq!(
                    s.minutes(h).last().unwrap().minds[0].activity,
                    Activity::Shower
                );
                ate = true;
            }
        }
        assert_eq!(ate, should_eat);
        let trip = s.day(0).unwrap().trips[2 * h];
        // Both ate once automatically before their morning routine.
        assert_eq!(trip.meals, 1 + u32::from(should_eat));
        assert_eq!(trip.mind.breakfasts, u16::from(should_eat));
        assert_eq!(completed(&s, 0), None);
    }
    Ok(())
}

fn evening(r: &Reading) -> (String, String) {
    let day = r.today();
    let wallet = day.homes[r.h()];
    let change = format!("Net today   {}", difference(wallet.cash, wallet.opening));
    let news = journal::at_work(r.world(), day, r.id()).unwrap_or_else(|| {
        let pay = day.trips[r.id()].wage + day.trips[r.id() ^ 1].wage;
        format!("Household wages so far   {}", money(pay))
    });
    (news, change)
}

fn outcome(ui: &mut Sheet, r: &Reading, t: Trip) {
    ui.line([18., 363.], Strong, WARM, status(t, r.minute()));
    if r.minute() >= 1200 {
        let (news, change) = evening(r);
        ui.line([18., 393.], Small, PAPER, news);
        ui.line([18., 418.], Body, MIST, change);
    } else {
        ui.line(
            [18., 393.],
            Body,
            PAPER,
            format!(
                "Departed {}   ·   Arrived {}",
                moment(t.departed),
                moment(t.arrived)
            ),
        );
        let bond = t.mind.bond;
        ui.line(
            [18., 418.],
            Body,
            MIST,
            format!(
                "Warmth {}   Trust {}   Total talks {}",
                bond.warmth, bond.trust, bond.meetings
            ),
        );
    }
    ui.button(
        [18., 452., 350., 36.],
        Dark,
        "Compare with no orders",
        Open(Page::Journal(r.session.today(), Leaf::Compare(default()))),
    );
}

pub(super) fn follow(ui: &mut Sheet, r: &Reading) {
    if route_review::show(ui, r) {
        return;
    }
    let t = r.today().trips[r.id()];
    let other = 1 - r.view.member;
    let k = r.view.member;
    let job = r.world().residents[r.id()].job;
    let late = r.minute() >= 1200 && r.view.pace == 0;
    if late {
        let (news, change) = evening(r);
        ui.box_at(
            [MARGIN, ui.h - 462. - ui.bottom_clearance(), 462., 91.],
            NIGHT,
        );
        ui.line([18., 10.], Strong, PAPER, news);
        ui.line([18., 49.], Body, WARM, change);
        ui.button(
            [202., 38., 242., 40.],
            Primary,
            "Compare with no orders",
            Open(Page::Journal(r.session.today(), Leaf::Compare(default()))),
        );
    }
    ui.box_at(
        [MARGIN, ui.h - 304. - ui.bottom_clearance(), 462., 256.],
        NIGHT,
    );
    ui.line(
        [18., 14.],
        Small,
        WARM,
        format!(
            "FOLLOWING    /    HOME {}    /    MEMBER {}    /    JOB {job}",
            r.h(),
            k + 1
        ),
    );
    ui.line([18., 32.], Title, PAPER, person(r.id()));
    ui.line([216., 51.], Strong, MIST, activity_at(t, r.minute()));
    ui.line([18., 86.], Body, PAPER, route(r));
    ui.line([18., 114.], Strong, WARM, status(t, r.minute()));
    let hint = if let Some(elapsed) = t.elapsed() {
        let total = if matches!(t.phase, Phase::Outbound(_)) {
            t.duration
        } else {
            t.return_duration
        };
        format!(
            "{} min of {total}   ·   {}",
            elapsed,
            if r.view.pace == 0 {
                "Play to watch this leg"
            } else {
                "Current leg"
            }
        )
    } else if t.arrived.is_some() || t.missed.is_some() {
        format!(
            "Earned {}   ·   Wallet {}",
            money(t.wage),
            money(r.today().homes[r.h()].cash)
        )
    } else {
        let bike = r.world().households[r.h()].bike;
        let leave = t.due + if t.mind.delay > 0 { 15 } else { 0 };
        let eta = leave + u16::from(r.world().residents[r.id()].commute(bike)) * 15;
        let mode = if bike { "by bike" } else { "on foot" };
        format!(
            "Work ETA {} {mode}   ·   If leaving at {}",
            clock(eta),
            clock(leave)
        )
    };
    ui.line([18., 141.], Body, MIST, hint);
    let note = if r.carrying && r.view.pace > 0 && !r.view.reduced {
        "Carrying the bike · replay of the last 15 min."
    } else if r.carrying {
        "Carrying the bike past steps or cycling limits."
    } else if r.view.pace > 0 && !r.view.reduced {
        "Motion replays the last 15 min. Results are current."
    } else if r.atlas.caution(r.id()) {
        "Route includes steps or cycling restrictions."
    } else if r.view.shown == 0 {
        "People are hidden. Change this in Menu."
    } else if late {
        requests(r)
    } else {
        "Journal shows arrivals, wages and other homes."
    };
    ui.line([18., 169.], Small, MIST, note);
    ui.button(
        [18., 201., 114., 39.],
        Dark,
        "Go inside",
        Send(Intent::Enter(r.h())),
    );
    ui.button(
        [140., 201., 155., 39.],
        Dark,
        person(2 * r.h() + other),
        Send(Intent::Follow(other)),
    );
    ui.button(
        [303., 201., 141., 39.],
        if late { Dark } else { Primary },
        "Journal",
        r.diary(),
    );
    navigation(ui, r);
}

fn route(r: &Reading) -> String {
    let Some(path) = r.world().road_trip(r.id()) else {
        return "Missing route".to_owned();
    };
    let km = path.distance_100um as f64 / PER_METRE as f64 / 1000.;
    let via = if r.atlas.bridge(r.id()) {
        "via bridge"
    } else {
        "street route"
    };
    if r.atlas.caution(r.id()) {
        format!("{km:.3} km  ·  {via}  ·  access limits")
    } else {
        format!("{km:.3} km  ·  {via}  ·  incl. access")
    }
}

pub(super) fn activity_at(t: Trip, now: u16) -> String {
    match t.phase {
        Phase::Outbound(_) | Phase::Inbound(_) => {
            let how = if t.cycling() == Some(true) {
                "Bike trip"
            } else {
                "Walking"
            };
            format!(
                "{how} {}",
                if matches!(t.phase, Phase::Outbound(_)) {
                    "to work"
                } else {
                    "home"
                }
            )
        }
        Phase::Working(_) => "At work".into(),
        Phase::Home if t.missed.is_some() => "Missed departure".into(),
        Phase::Home if now < t.wake => "Sleeping".into(),
        Phase::Home if t.mind.remaining > 0 => {
            format!("{} · {} min", activity(t.mind.activity), t.mind.remaining)
        }
        Phase::Home => activity(t.mind.activity).into(),
    }
}

fn status(t: Trip, now: u16) -> String {
    if let Some(when) = t.missed {
        return format!("Missed the departure at {}", clock(when));
    }
    if let Some(when) = t.paid {
        return format!("Paid {} at {}", money(t.wage), clock(when));
    }
    if let Some(when) = t.arrived {
        if let Phase::Working(left) = t.phase {
            return format!(
                "Hired {}   ·   Pay due {}",
                clock(when),
                clock(now + 15 * u16::from(left))
            );
        }
        return format!("Turned away at {}   ·   No wage", clock(when));
    }
    if let Some(when) = t.departed {
        return format!(
            "Left {}   ·   Work ETA {}",
            clock(when),
            clock(when + t.duration)
        );
    }
    if t.mind.delay != 0 {
        return format!("Running late   ·   Next try {}", clock(t.due + 15));
    }
    format!("Wake {}   ·   Leave by {}", clock(t.wake), clock(t.due))
}

fn navigation(ui: &mut Sheet, r: &Reading) {
    let x = if r.view.screen == Screen::Inside {
        MARGIN
    } else {
        ui.w - 484.
    };
    let two_rows = r.view.screen == Screen::Inside && ui.w < 896. && ui.h < 758.;
    let (w, h, second, y) = if two_rows {
        (255., 99., 7., 53.)
    } else {
        (468., 53., 220., 7.)
    };
    ui.box_at([x, ui.h - 48. - h, w, h], NIGHT);
    ui.button([7., 7., 94., 39.], Dark, "Fly", Send(Intent::Fly));
    ui.button([108., 7., 105., 39.], Dark, "Homes", r.directory());
    if let Some(back) = r.back() {
        ui.button(
            [second, y, 114., 39.],
            Dark,
            format!("Back {back}"),
            Send(Intent::Enter(back)),
        );
    } else {
        ui.button([second, y, 114., 39.], Dark, "Controls", Open(Page::Help));
    }
    let (label, action) = menus::next_landmark(r);
    ui.button([second + 121., y, 120., 39.], Dark, label, action);
}

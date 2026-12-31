//! Summarise the latest visit, with the whole day available from the room.
use super::*;

fn overlap(r: &Reading) -> String {
    let [a, b] = [r.today().trips[r.h() * 2], r.today().trips[r.h() * 2 + 1]];
    let start = a.wake.max(b.wake).max(r.minute());
    let end = a.due.min(b.due);
    if r.world().tick == MAX_TICK {
        "The last morning is over".into()
    } else if r.minute() >= a.due.max(b.due) {
        "Set a goal for tomorrow".into()
    } else if start >= end {
        "No shared time before work".into()
    } else if let Some(time) = r.today().homes[r.h()].talked {
        format!("They finished talking at {}", clock(time))
    } else if a.mind.priority || b.mind.priority {
        "Leaving on time rules out a talk".into()
    } else {
        format!(
            "Both awake {}–{}  ·  {} min",
            clock(start),
            clock(end),
            end - start
        )
    }
}

// Distinguish a scheduling conflict from choosing something else. Two
// wake times are insufficient if someone was still cooking or packing.
pub(super) fn missed_talk(day: &Day, h: usize, through: u16) -> Option<(String, String)> {
    let home = day.homes[h];
    let [a, b] = [day.trips[h * 2], day.trips[h * 2 + 1]];
    let due = a.due.min(b.due);
    if through < due
        || home.talked.is_some()
        || !day
            .morning(h)
            .iter()
            .any(|m| m.priority == Priority::Together)
        || day.morning(h).iter().any(|m| {
            matches!(
                m.event,
                Event::Started {
                    task: Activity::Talk,
                    ..
                }
            )
        })
    {
        return None;
    }
    let wake = a.wake.max(b.wake);
    if wake >= due {
        return Some((
            "No talk before work".into(),
            format!("First exit due {}  ·  Both up {}", clock(due), clock(wake)),
        ));
    }
    if a.mind.priority || b.mind.priority {
        let id = 2 * h + usize::from(!a.mind.priority);
        return Some((
            "No talk before work".into(),
            format!("{} promised to leave on time", name(id)),
        ));
    }
    if day
        .morning(h)
        .iter()
        .any(|m| matches!(m.event, Event::Declined(_)))
    {
        return None;
    }
    if let Some(time) = home.free_together {
        let left = due.saturating_sub(time);
        if left <= 6 {
            return Some((
                format!("Only {left} min free together"),
                "A talk needs 6 min once seated".into(),
            ));
        }
        return Some((
            "No talk before work".into(),
            format!("Other plans came first at {}", clock(time)),
        ));
    }
    Some((
        "No talk before work".into(),
        "They were never both free".into(),
    ))
}

/// A later missed morning must not hide a meeting on an earlier day.
/// The card and the history button always refer to the same meeting.
pub(super) struct Recap {
    pub day: usize,
    pub first: usize,
    count: usize,
    time: u16,
    trust: [u8; 2],
}

pub(super) fn several_days(s: &Session, gap: Absence) -> Option<Recap> {
    let start = gap.left / TICKS_PER_DAY;
    let end = (gap.returned - 1) / TICKS_PER_DAY;
    if start == end {
        return None;
    }
    let mut result = None;
    let mut count = 0;
    for d in start..=end {
        let day = d as usize;
        let events = s.day(day)?.morning(s.active());
        for (i, m) in events.iter().enumerate() {
            if let Event::Talked { trust, .. } = m.event
                && m.during(gap)
            {
                count += 1;
                result = Some(Recap {
                    day,
                    first: i.saturating_sub(ROWS / 2),
                    count,
                    time: m.minute,
                    trust,
                });
            }
        }
    }
    result
}

fn takeaway(r: &Reading, gap: Absence) -> (String, String, String) {
    let h = r.h();
    if let Some(last) = several_days(r.session, gap) {
        let talks = if last.count == 1 {
            "1 talk".into()
        } else {
            format!("{} talks  ·  last", last.count)
        };
        return (
            format!(
                "Away  ·  Days {}–{}",
                gap.left / TICKS_PER_DAY + 1,
                (gap.returned - 1) / TICKS_PER_DAY + 1
            ),
            format!("{talks}  ·  Day {} at {}", last.day + 1, clock(last.time)),
            format!(
                "Trust   {} +{}   {} +{}",
                name(h * 2),
                last.trust[0],
                name(h * 2 + 1),
                last.trust[1]
            ),
        );
    }
    let title_for = |d| {
        if gap.left / TICKS_PER_DAY != gap.returned / TICKS_PER_DAY {
            format!("While away  ·  Day {}", d + 1)
        } else {
            "While you were away".into()
        }
    };
    for d in (gap.left as usize / TICKS_PER_DAY as usize..=r.session.today()).rev() {
        let day = r.session.day(d).unwrap();
        let begin = d as u32 * TICKS_PER_DAY;
        let through = ((gap.returned - begin) * 15).min(1440) as u16;
        let left = (gap.left.saturating_sub(begin) * 15) as u16;
        if left < day.trips[2 * h].due.min(day.trips[2 * h + 1].due)
            && let Some((what, why)) = missed_talk(day, h, through)
        {
            return (title_for(d), what, why);
        }
        let mut away = day
            .morning(h)
            .iter()
            .filter(|m| m.during(gap))
            .rev()
            .peekable();
        let Some(latest) = away.peek().copied() else {
            continue;
        };
        let important = away
            .clone()
            .find(|m| {
                matches!(
                    m.event,
                    Event::Talked { .. }
                        | Event::Declined(_)
                        | Event::Interrupted {
                            task: Activity::Talk,
                            ..
                        }
                )
            })
            .unwrap_or(latest);
        let title = match important.event {
            Event::Talked { .. } => "They finished talking".into(),
            Event::Declined(a) => format!("{} chose {}", name(important.resident ^ 1), noun(a)),
            Event::Started {
                task: Activity::Talk,
                ..
            } => "They started a talk".into(),
            Event::Started { task, .. } | Event::Contested(task) => {
                format!("{} started {}", name(important.resident), noun(task))
            }
            Event::Finished(task) => {
                format!("{} finished {}", name(important.resident), noun(task))
            }
            Event::Ate { .. } => {
                format!("{} ate for {}", name(important.resident), money(MEAL_PRICE))
            }
            Event::Delayed(_) => format!("{} was delayed", name(important.resident)),
            Event::Interrupted {
                task: Activity::Talk,
                ..
            } => "They cut the talk short".into(),
            Event::Interrupted { task, .. } => {
                format!("{} stopped {}", name(important.resident), noun(task))
            }
            Event::Preferred { .. } => "Their priorities changed".into(),
        };
        let detail = if let Some(m) = away.find(|m| matches!(m.event, Event::Delayed(_))) {
            let t = day.trips[m.resident];
            if t.arrived.is_some() && !t.won() {
                format!("{}  ·  15 min late, no shift", person(m.resident))
            } else if t.departed.is_some() {
                format!("{} left late  ·  {}", name(m.resident), outcome(t))
            } else {
                format!("{} delayed 15 min", name(m.resident))
            }
        } else if let Event::Talked { trust, .. } = important.event {
            format!(
                "Trust   {} +{}   {} +{}",
                name(h * 2),
                trust[0],
                name(h * 2 + 1),
                trust[1]
            )
        } else if matches!(important.event, Event::Declined(_)) {
            format!("{} wanted to talk", name(important.resident))
        } else {
            format!(
                "Day {}   ·   Breakfast {}",
                d + 1,
                money(day.breakfast_cost(h))
            )
        };
        return (
            title_for(d),
            format!("{}  {title}", clock(important.minute)),
            detail,
        );
    }
    let id = r.id();
    (
        title_for(r.session.today()),
        format!("{}  ·  {}", name(id), outcome(r.today().trips[id])),
        "No new morning choices".into(),
    )
}

pub(in crate::hud) fn card(ui: &mut Sheet, r: &Reading) {
    let gap = recent(r.session);
    let w = (ui.w - 440.).min(326.);
    let (header, line, detail) = if let Some(gap) = gap {
        takeaway(r, gap)
    } else {
        (
            "Household plans".into(),
            priority_label(r.today().homes[r.h()].priority).to_owned(),
            overlap(r),
        )
    };
    let y = if menus::has_notice(r) { 170. } else { 87. };
    ui.box_at([MARGIN, y, w, 141.], NIGHT);
    ui.bar([0., 15., 4., 57.], WARM);
    ui.line([16., 10.], Heading, WARM, header);
    ui.line([16., 39.], Strong, PAPER, line);
    ui.line([16., 63.], Body, MIST, detail);
    ui.button(
        [12., 91., w - 24., 38.],
        Dark,
        "Plans & morning history    Y",
        open(r.session),
    );
}

#[test]
fn a_missed_morning_keeps_the_earlier_meeting_in_view() -> Result<(), String> {
    use crate::sample;
    let (plan, streets) = sample::track(rustcity::Map::MappedRustCity);
    let mut session = Session::new(&plan, &streets, sample::SEED)?;
    for _ in 0..2 * TICKS_PER_DAY {
        session.tick()?;
    }
    let morning = |d, h: usize| session.day(d).unwrap().homes[h].talked;
    let h = (0..250)
        .find(|&h| morning(0, h).is_some() && morning(1, h).is_none())
        .unwrap();
    let time = morning(0, h).unwrap();
    let mut s = Session::new(&plan, &streets, sample::SEED)?;
    s.order(s.request(Action::Select(h)))?;
    s.order(s.request(Action::Select(h ^ 1)))?;
    for _ in 0..2 * TICKS_PER_DAY {
        s.tick()?;
    }
    s.order(s.request(Action::Select(h)))?;
    for state in [&s, &Session::load(&plan, &streets, &s.save())?] {
        let recap = several_days(state, recent(state).unwrap()).unwrap();
        assert_eq!((recap.day, recap.time, recap.count), (0, time, 1));
        let events = state.day(recap.day).unwrap().morning(h);
        assert!(
            events
                .iter()
                .skip(recap.first)
                .take(ROWS)
                .any(|m| { m.minute == time && matches!(m.event, Event::Talked { .. }) })
        );
        assert!(matches!(open(state), Open(Page::Morning(0, _))));
    }
    Ok(())
}

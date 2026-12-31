//! A workplace in the order the shift desk actually processed it.
use super::*;

const ROWS: usize = 6;

fn queue(world: &rustcity::World, day: &Day, job: usize) -> Vec<usize> {
    let mut people: Vec<_> = world
        .residents
        .iter()
        .enumerate()
        .filter_map(|(id, p)| (p.job == job).then_some(id))
        .collect();
    people.sort_by_key(|&id| {
        let t = day.trips[id];
        (t.arrived.unwrap_or(u16::MAX), t.rank, id)
    });
    people
}

// Keep a group of simultaneous arrivals on one page wherever it fits.
fn pages<'a>(day: &Day, mut waiting: &'a [usize]) -> Vec<&'a [usize]> {
    let mut pages = Vec::new();
    while !waiting.is_empty() {
        let mut n = ROWS.min(waiting.len());
        if n < waiting.len()
            && let Some(at) = day.trips[waiting[n]].arrived
        {
            let split = waiting[..n].partition_point(|&id| day.trips[id].arrived != Some(at));
            if split > 0 {
                n = split;
            }
        }
        let (here, rest) = waiting.split_at(n);
        pages.push(here);
        waiting = rest;
    }
    pages
}

// Opening a desk finds the same worker even when their arrival moves.
// Turning a page or returning to the played queue restores that page.
fn focus(groups: &[&[usize]], id: usize, page: Option<usize>) -> usize {
    page.unwrap_or_else(|| {
        groups
            .iter()
            .position(|g| g.contains(&id))
            .expect("worker in own job")
    })
    .min(groups.len() - 1)
}

fn decision(t: Trip) -> String {
    match (t.paid, t.arrived) {
        (Some(at), _) => format!("{} paid {}", money(t.wage), clock(at)),
        (_, Some(_)) if t.won() => "Hired · pay pending".into(),
        (_, Some(_)) => "Turned away".into(),
        _ if t.missed.is_some() => "Missed the trip".into(),
        _ if t.departed.is_some() => "On the way".into(),
        _ => "No arrival yet".into(),
    }
}

fn columns(ui: &Sheet) -> [f32; 7] {
    if ui.compact() {
        [24., 131., 201., 255., 328., 382., 562.]
    } else {
        [24., 165., 260., 342., 427., 510., 729.]
    }
}

fn line(ui: &mut Sheet, r: &Reading, day: &Day, who: usize, y: f32, source: Queue) {
    let [worker, arrival, open, start, rank, result, visit] = columns(ui);
    let t = day.trips[who];
    let home = r.world().residents[who].household;
    ui.bar([24., y - 6., width(ui) - 48., 1.], THREAD);
    ui.line([worker, y], Strong, INK, person(who));
    ui.line([arrival, y], Body, INK, moment(t.arrived));
    if t.arrived.is_some() {
        for (x, v) in [(open, t.places), (start, t.start), (rank, t.rank)] {
            ui.line([x, y], Body, INK, v.to_string());
        }
    }
    let colour = if t.won() {
        OCEAN
    } else if t.arrived.is_some() {
        RUST
    } else {
        INK
    };
    ui.line([result, y], Body, colour, decision(t));
    if home == r.h() {
        ui.line([visit + 6., y], Strong, OCEAN, "Your household");
    } else if source != Queue::Played {
        ui.line([visit + 6., y], Body, INK, format!("Home {home}"));
    } else {
        ui.button(
            [visit, y - 3., width(ui) - 24. - visit, 35.],
            Sand,
            format!("Visit home {home}"),
            Send(Intent::Visit(who)),
        );
    }
}

pub(super) fn show(
    ui: &mut Sheet,
    r: &Reading,
    day: &Day,
    d: usize,
    member: usize,
    source: Queue,
    page: Option<usize>,
) {
    let id = 2 * r.h() + member;
    let job = r.world().residents[id].job;
    let people = queue(r.world(), day, job);
    let capacity = r.world().workplaces[job].capacity;
    let groups = pages(day, &people);
    let pages = groups.len();
    let page = focus(&groups, id, page);
    let open = |p| Open(Page::Journal(d, Leaf::Workplace(member, source, Some(p))));
    let arrival = day.trips[id]
        .arrived
        .map(|at| format!(" at {}", clock(at)))
        .unwrap_or_default();
    let here = groups[page].contains(&id);
    let detail = if here {
        competition(r, day, id)
    } else {
        format!("on page {}", focus(&groups, id, None) + 1)
    };
    ui.line(
        [24., 124.],
        if ui.compact() { Strong } else { Heading },
        INK,
        format!(
            "Job {job}  /  Capacity {capacity}  /  {}{arrival}  ·  {detail}",
            person(id)
        ),
    );
    let note = shift::cutoff(r.world(), day, id)
        .filter(|_| here)
        .or_else(|| {
            let trip = day.trips[id];
            if source != Queue::Played
                || d != r.session.today()
                || trip.arrived.is_some()
                || trip.missed.is_some()
            {
                return None;
            }
            let at = yesterday_full(r.session, job)?;
            Some(format!(
                "This job first filled at {} yesterday. Today's arrivals may differ.",
                clock(at)
            ))
        });
    ui.paragraph(
        [24., 153., width(ui) - 48.],
        OCEAN,
        note.as_deref().unwrap_or(
            "Earlier hires keep their place until their shift ends. A full shift pays at the end.",
        ),
    );
    let (label, colour, other, switch) = match source {
        Queue::Played => (
            "Your town",
            OCEAN,
            Leaf::Workplace(member, Queue::NoOrders { return_page: page }, None),
            "Queue with no orders",
        ),
        Queue::NoOrders { return_page } => (
            "No orders since day 1",
            RUST,
            Leaf::Workplace(member, Queue::Played, Some(return_page)),
            "Back to your queue",
        ),
    };
    ui.line([24., 197.], Strong, colour, label);
    ui.line(
        [210., 197.],
        Body,
        INK,
        "Open = places left. Ties count up from Start ID, then wrap to 0.",
    );
    for (x, s) in columns(ui).into_iter().zip([
        "Worker",
        "Arrived",
        "Open",
        "Start ID",
        "Rank",
        "Result",
        "Household",
    ]) {
        ui.line([x, 225.], Small, OCEAN, s);
    }
    for (i, &who) in groups[page].iter().enumerate() {
        line(ui, r, day, who, 254. + i as f32 * 43., source);
    }
    ui.button(
        [24., 516., 243., 41.],
        Primary,
        switch,
        Open(Page::Journal(d, other)),
    );
    ui.button(
        [278., 516., if ui.compact() { 123. } else { 170. }, 41.],
        Dark,
        "Compare pay",
        Open(Page::Journal(
            d,
            Leaf::Compare(Comparison {
                job: Some(job),
                ..default()
            }),
        )),
    );
    ui.button(
        [
            if ui.compact() { 410. } else { 538. },
            516.,
            if ui.compact() { 94. } else { 119. },
            41.,
        ],
        Sand,
        "Earlier",
        if page > 0 { open(page - 1) } else { Disabled },
    );
    ui.line(
        [if ui.compact() { 517. } else { 680. }, 526.],
        Strong,
        INK,
        format!("{} / {pages}", page + 1),
    );
    ui.button(
        [
            if ui.compact() { 608. } else { 767. },
            516.,
            if ui.compact() { 92. } else { 133. },
            41.,
        ],
        Sand,
        "Next",
        if page + 1 < pages {
            open(page + 1)
        } else {
            Disabled
        },
    );
}

#[cfg(test)]
mod keyboard;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use rustcity::Map;

    #[test]
    fn same_desk_shows_the_actual_hire_in_each_run() -> Result<(), String> {
        let (plan, streets) = sample::track(Map::MappedRustCity);
        let mut played = Session::new(&plan, &streets, sample::SEED)?;
        for order in [Action::Select(sample::BUYER), Action::Bike] {
            played.order(played.request(order))?;
        }
        for _ in 0..80 {
            played.tick()?;
        }
        let saved = played.save();
        let control = played.comparison(0)?;
        let actual = played.day(0).unwrap();
        let w = played.world();
        let job = w.residents[199].job;
        for (day, paid, rejected) in [(actual, 199, 32), (&control, 32, 199)] {
            let ids = queue(w, day, job);
            let groups = pages(day, &ids);
            let pos = |id| ids.iter().position(|&who| who == id).unwrap();
            assert!(pos(paid) < pos(rejected));
            assert!(decision(day.trips[paid]).starts_with("63.00 kr paid"));
            assert_eq!(decision(day.trips[rejected]), "Turned away");
            // The last person in the door can be paid in both runs.
            assert!(decision(day.trips[332]).starts_with("63.00 kr paid"));
            for &id in &ids {
                assert!(groups[focus(&groups, id, None)].contains(&id));
            }
        }
        assert_eq!(played.save(), saved);
        Ok(())
    }

    #[test]
    fn changing_the_queue_refocuses_the_worker_even_after_a_page_turn() {
        let first = [&[11, 12, 13][..], &[8, 1][..]];
        let second = [&[8, 11, 12][..], &[13, 1][..]];
        assert_eq!(focus(&first, 8, None), 1);
        assert_eq!(focus(&first, 8, Some(0)), 0);
        assert_eq!(focus(&second, 8, None), 0);
        assert_eq!(focus(&second, 8, Some(1)), 1);
    }
}

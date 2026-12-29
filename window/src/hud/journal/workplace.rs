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

pub(super) fn focus(world: &rustcity::World, day: &Day, id: usize) -> usize {
    let people = queue(world, day, world.residents[id].job);
    pages(day, &people)
        .iter()
        .position(|group| group.contains(&id))
        .unwrap_or(0)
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

fn line(ui: &mut Sheet, r: &Reading, day: &Day, who: usize, y: f32) {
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
    } else {
        ui.button(
            [visit, y - 3., width(ui) - 24. - visit, 35.],
            Sand,
            format!("Visit home {home}"),
            Send(Intent::Visit(who)),
        );
    }
}

pub(super) fn show(ui: &mut Sheet, r: &Reading, day: &Day, d: usize, member: usize, page: usize) {
    let id = 2 * r.h() + member;
    let job = r.world().residents[id].job;
    let people = queue(r.world(), day, job);
    let capacity = r.world().workplaces[job].capacity;
    let groups = pages(day, &people);
    let pages = groups.len();
    let page = page.min(pages - 1);
    let open = |p| Open(Page::Journal(d, Leaf::Workplace(member, p)));
    ui.line(
        [24., 124.],
        if ui.compact() { Strong } else { Heading },
        INK,
        format!(
            "Job {job}   /   Capacity {capacity}   /   {}   ·   {}",
            person(id),
            competition(r, day, id)
        ),
    );
    let note = shift::cutoff(r.world(), day, id);
    ui.paragraph(
        [24., 153., width(ui) - 48.],
        OCEAN,
        note.as_deref().unwrap_or(
            "Earlier hires keep their place until their shift ends. A full shift pays at the end.",
        ),
    );
    ui.line(
        [24., 197.],
        Body,
        INK,
        "Open = places left. Ties count up from a seeded start ID for that time, then wrap to 0.",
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
        line(ui, r, day, who, 254. + i as f32 * 43.);
    }
    ui.button(
        [24., 516., 243., 41.],
        Primary,
        "Compare with no orders",
        Open(Page::Journal(d, Leaf::Compare(0))),
    );
    ui.button(
        [278., 516., if ui.compact() { 123. } else { 170. }, 41.],
        Dark,
        "Day record",
        Open(Page::Journal(d, Leaf::Day)),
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

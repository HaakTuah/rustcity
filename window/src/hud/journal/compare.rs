//! Compare household outcomes at the same time. Reuse one dated receipt.
use super::*;

// A further decision at the same tick changes the single-order comparison.
// Merely visiting another household changes neither reference.
pub(super) fn reference<'a>(
    ui: &mut Sheet,
    r: &Reading,
    book: &'a mut Book,
    d: usize,
    last_only: bool,
) -> Option<&'a Day> {
    let omitted = if last_only {
        let Some(order) = r.session.last_decision(d) else {
            ui.line([24., 151.], Body, INK, "No decisions by this time.");
            return None;
        };
        Some(order.sequence())
    } else {
        None
    };
    let key = ReferenceKey {
        generation: r.view.generation,
        tick: r.world().tick,
        day: d,
        omitted,
    };
    if book.proof.as_ref().is_none_or(|(k, _)| *k != key) {
        let other = if last_only {
            r.session.without_last_decision(d)
        } else {
            r.session.comparison(d)
        };
        book.proof = Some((key, other));
    }
    match &book.proof.as_ref().expect("requested receipt").1 {
        Ok(out) => Some(out),
        Err(message) => {
            ui.paragraph([24., 151., width(ui) - 48.], RUST, message);
            None
        }
    }
}

pub(super) fn comparison(
    ui: &mut Sheet,
    r: &Reading,
    d: usize,
    day: &Day,
    baseline: &Day,
    view: Comparison,
) {
    let (left, right) = if ui.compact() {
        (177., 445.)
    } else {
        (222., 546.)
    };
    let h = r.h();
    let a = day.homes[h];
    let b = baseline.homes[h];
    let open = |next| Open(Page::Journal(d, Leaf::Compare(next)));
    let others = others(r, day, baseline, view.job);
    let index = others
        .iter()
        .position(|&id| Some(id) == view.worker)
        .unwrap_or(0);
    let last = r.session.last_decision(d);
    let (note, other, swap) = if view.last_only {
        let order = last.expect("dated reference exists");
        let home = order.household();
        (
            format!(
                "Without D{} {}  ·  Home {home}  ·  {}",
                (order.tick() / TICKS_PER_DAY + 1).min(d as u32 + 1),
                clock((order.tick() * 15) as u16),
                order_label(order.action(), home)
            ),
            "Without last order",
            "Compare all orders",
        )
    } else {
        (
            "Same time, with all player orders removed since day 1.".to_string(),
            "No orders",
            "Compare last order",
        )
    };
    ui.line([24., 127.], Strong, OCEAN, note);
    ui.button(
        [width(ui) - 208., 117., 184., 38.],
        Dark,
        swap,
        if last.is_some() {
            open(Comparison {
                last_only: !view.last_only,
                worker: others.get(index).copied(),
                ..view
            })
        } else {
            Disabled
        },
    );
    for (x, name) in [(24., "Resident"), (left, "Your town"), (right, other)] {
        ui.line([x, 165.], Heading, INK, name);
    }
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
    // The next columns give the actual and reference balances.
    let delta = difference(a.cash, b.cash);
    if ui.compact() {
        ui.line([24., 429.], Small, INK, format!("Change {delta}"));
    } else {
        ui.line([24., 429.], Strong, INK, format!("Cash change {delta}"));
    }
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
                let job = r.world().residents[id].job;
                let colleague = if r.world().residents[r.id()].job == job {
                    r.id()
                } else {
                    r.id() ^ 1
                };
                format!(
                    "{} and {} both apply at job {job}. Same hiring and pay so far for {}.",
                    person(id),
                    person(colleague),
                    person(id)
                )
            }
        });
        ui.paragraph(
            [24., 460., width(ui) - 48.],
            if changed { RUST } else { OCEAN },
            why,
        );
        ui.button(
            [24., 510., if ui.compact() { 165. } else { 216. }, 43.],
            Primary,
            format!("Visit home {}", id / 2),
            Send(Intent::Visit(id)),
        );
        let next = |offset| {
            if others.len() < 2 {
                return Disabled;
            }
            open(Comparison {
                worker: Some(others[(index + offset) % others.len()]),
                ..view
            })
        };
        let small = ui.compact();
        let x = if small { 198. } else { 252. };
        let step = if small { 108. } else { 143. };
        ui.button(
            [x, 510., step, 43.],
            Dark,
            "Previous",
            next(others.len() - 1),
        );
        let pair = &r.world().residents[2 * h..2 * h + 2];
        let scope = match view.job {
            Some(job) => format!("Job {job}"),
            None if pair[0].job == pair[1].job => format!("Job {}", pair[0].job),
            None => "Both jobs".into(),
        };
        ui.counter(
            [x + step, 513., 76., 40.],
            format!("{scope}\n{} / {}", index + 1, others.len()),
        );
        ui.button([x + step + 76., 510., step, 43.], Dark, "Next", next(1));
    } else {
        let notice = match view.job {
            Some(job) => format!("Job {job} has no other applicants."),
            None => "No other applicants at this household's workplaces.".into(),
        };
        ui.line([24., 460.], Body, OCEAN, notice);
    }
    if let Some(back) = r.back() {
        ui.button(
            [width(ui) - 220., 510., 196., 43.],
            Dark,
            format!("Back to home {back}"),
            Send(Intent::Enter(back)),
        );
    }
}

fn summary(t: Trip) -> String {
    match (t.arrived, t.missed) {
        (Some(at), _) if t.won() && t.paid.is_none() => {
            let end = at + 15 * u16::from(rustcity::SHIFT_TICKS);
            format!("Hired {} · Pay due {}", clock(at), clock(end))
        }
        (Some(at), _) if t.won() => format!("Hired {} · Paid {}", clock(at), money(t.wage)),
        (Some(at), _) => format!("Full {} · No wage", clock(at)),
        (_, Some(at)) => format!("Missed {} · No wage", clock(at)),
        _ if t.departed.is_some() => "Travelling · No result yet".into(),
        _ => "No arrival yet".into(),
    }
}

fn changed_job(a: Trip, b: Trip) -> bool {
    a.won() != b.won() || a.wage != b.wage || a.missed != b.missed
}

// On the desk, stick to that job. From the household, prefer outcomes
// that changed and follow the person named in the evening headline.
fn others(r: &Reading, day: &Day, baseline: &Day, job: Option<usize>) -> Vec<usize> {
    let people = &r.world().residents;
    let target = people[r.id()].job;
    let second = people[r.id() ^ 1].job;
    let headline = shift::headline(r.world(), day, r.id()).map(|(id, _)| id);
    let mut ids: Vec<_> = people
        .iter()
        .enumerate()
        .filter_map(|(id, p)| {
            let include = job.map_or(p.job == target || p.job == second, |desk| p.job == desk);
            (p.household != r.h() && include).then_some(id)
        })
        .collect();
    ids.sort_by_key(|&id| {
        (
            !changed_job(day.trips[id], baseline.trips[id]),
            Some(id) != headline,
            people[id].job != target,
            id,
        )
    });
    ids
}

//! Read a real arrival and payroll before offering a hypothetical replay.
use super::*;

pub(super) fn next_step(ui: &mut Sheet, r: &Reading, day: &Day, d: usize, w: f32) {
    let pair = [r.id(), r.id() ^ 1];
    let id = pair
        .into_iter()
        .find(|&p| day.trips[p].mind.delay > 0)
        .or_else(|| {
            pair.into_iter()
                .find(|&p| day.trips[p].arrived.is_some() && !day.trips[p].won())
        })
        .unwrap_or(r.id());
    let t = day.trips[id];
    let job = r.world().residents[id].job;
    let queue = Open(Page::Journal(
        d,
        Leaf::Workplace(id % 2, Queue::Played, None),
    ));
    ui.bar([24., 460., w - 48., 1.], THREAD);
    ui.bar([24., 513., w - 48., 1.], THREAD);
    if let Some(who) = journal::counterpart(r.world(), day, id) {
        let p = day.trips[who];
        let verb = if p.won() {
            "took the last place"
        } else {
            "was turned away"
        };
        ui.line(
            [24., 464.],
            Strong,
            INK,
            format!(
                "Job {job}  ·  {} {verb} at {}",
                person(who),
                moment(p.arrived)
            ),
        );
        let pay = if let Some(time) = p.paid {
            format!("earned {} at {}", money(p.wage), clock(time))
        } else if p.won() {
            "still working, pay due after the shift".into()
        } else {
            "no wage for this shift".into()
        };
        ui.line(
            [24., 487.],
            Body,
            OCEAN,
            format!("Home {}  ·  {pay}", who / 2),
        );
        if who / 2 != r.h() && d == r.session.today() {
            ui.button(
                [w - 192., 468., 168., 37.],
                Dark,
                format!("Visit home {}", who / 2),
                Send(Intent::Visit(who)),
            );
        } else {
            ui.button([w - 192., 468., 168., 37.], Sand, "See arrivals", queue);
        }
    } else if t.arrived.is_some() {
        ui.line(
            [24., 464.],
            Strong,
            INK,
            format!(
                "Job {job}  ·  {} arrived at {}",
                person(id),
                moment(t.arrived)
            ),
        );
        ui.line(
            [24., 487.],
            Body,
            OCEAN,
            format!(
                "{} places open   ·   Rank {} in this group",
                t.places, t.rank
            ),
        );
        ui.button([w - 192., 468., 168., 37.], Sand, "See arrivals", queue);
    } else {
        let first = pair
            .into_iter()
            .filter_map(|id| day.trips[id].departed.map(|time| (time, id)))
            .min();
        if let Some((left, who)) = first
            && day.homes[r.h()].talked.is_none()
        {
            ui.line(
                [24., 464.],
                Strong,
                INK,
                "No more time together before work",
            );
            ui.line(
                [24., 487.],
                Body,
                OCEAN,
                format!(
                    "{} left at {}. A new goal can help on a later morning.",
                    person(who),
                    clock(left)
                ),
            );
            return;
        }
        ui.line([24., 464.], Strong, INK, "Before work");
        let tips = if day.homes[r.h()].talked.is_some() {
            "They made time for each other. Follow either resident to see when they get to work."
        } else if day.trips[id].mind.priority || day.trips[id ^ 1].mind.priority {
            "The promise to leave on time rules out talking together this morning."
        } else if day.trips[id].wake.max(day.trips[id ^ 1].wake)
            >= day.trips[id].due.min(day.trips[id ^ 1].due)
        {
            "Their schedules do not overlap today. The goal carries over to the next morning."
        } else if day.homes[r.h()].priority != Priority::Personal {
            "Their goal is set. Each resident decides what to do when free."
        } else {
            "You can set a goal or let them decide for themselves."
        };
        ui.line([24., 487.], Body, OCEAN, tips);
    }
}

//! Inspect an outward leg, bounded by actual travel. A stop is a camera
//! position on the original measured street. No new route or clock runs.
use super::*;

const M: u64 = PER_METRE as u64;
fn middle(&(start, end): &(u64, u64)) -> u64 {
    start + (end - start) / 2
}

pub(super) fn show(ui: &mut Sheet, r: &Reading) -> bool {
    let id = r.id();
    let Some(end) = crate::host::travelled(r.session, id) else {
        return false;
    };
    let Some(road) = r.world().road_trip(id) else {
        return false;
    };
    let Ok(bridges) = r.atlas.spans(road, end) else {
        ui.box_at(
            [MARGIN, ui.h - 370. - ui.bottom_clearance(), 462., 53.],
            NIGHT,
        );
        ui.line(
            [16., 15.],
            Strong,
            WARN,
            "Cannot read the street tags for this route.",
        );
        return false;
    };
    let inspect = |distance| {
        Send(Intent::Inspect {
            resident: id,
            distance,
        })
    };
    let Some(d) = r.view.review else {
        ui.box_at(
            [MARGIN, ui.h - 364. - ui.bottom_clearance(), 462., 53.],
            NIGHT,
        );
        if let Some(span) = bridges.first() {
            ui.button([7., 7., 220., 39.], Dark, "Review outward trip", inspect(0));
            ui.button(
                [235., 7., 220., 39.],
                Dark,
                "See outward crossing",
                inspect(middle(span)),
            );
        } else {
            ui.button(
                [7., 7., 448., 39.],
                Dark,
                "Review outward trip so far",
                inspect(0),
            );
        }
        return false;
    };
    let t = r.today().trips[id];
    ui.box_at([MARGIN, ui.h - 311., 493., 263.], NIGHT);
    ui.line(
        [18., 13.],
        Small,
        WARM,
        if r.view.replay_to.is_some() {
            "OUTWARD TRIP    /    REPLAY    /    TOWN PAUSED"
        } else {
            "OUTWARD TRIP    /    REVIEW    /    TOWN PAUSED"
        },
    );
    let at = bridges.iter().position(|&(a, b)| d > a && d <= b);
    let tag = if let Some(n) = at {
        format!("Bridge {} of {}", n + 1, bridges.len())
    } else {
        "On the route".into()
    };
    ui.line([18., 38.], Title, PAPER, person(id));
    ui.line([185., 52.], Strong, WARM, tag);
    let playing = r.view.replay_to.is_some();
    let (first, last) = if let Some(n) = at {
        let (a, b) = bridges[n];
        (a.saturating_sub(7 * M), (b + 7 * M).min(end))
    } else {
        (d, end)
    };
    ui.button(
        [321., 39., 154., 38.],
        if playing { ActiveTab } else { Dark },
        if playing {
            "Stop replay"
        } else if at.is_some() {
            "Play crossing"
        } else {
            "Play route"
        },
        if playing {
            MoveReview(0)
        } else if first < last {
            Send(Intent::Replay {
                resident: id,
                first,
                last,
            })
        } else {
            Disabled
        },
    );
    let how = if r.carrying {
        "Carrying bike"
    } else if t.rode_out {
        "Biked"
    } else {
        "Walked"
    };
    let metres = |n: u64| n as f64 / M as f64;
    ui.line(
        [18., 90.],
        Body,
        PAPER,
        format!(
            "{how}   ·   {:.1} m from home   /   {:.1} m travelled",
            metres(d),
            metres(end)
        ),
    );
    ui.line(
        [18., 117.],
        Small,
        MIST,
        if r.view.shown == 0 {
            "People are hidden in Menu."
        } else if r.carrying && at.is_some() {
            "Steps or cycling limits on this crossing. Bike timing kept."
        } else if r.carrying {
            "Steps or cycling limits here. Bike timing kept."
        } else if r.atlas.caution(id) {
            "Route includes steps or cycling restrictions. Game use only."
        } else {
            "Only this traveller is shown. Step along the measured route."
        },
    );
    for (i, (label, delta)) in [("−50 m", -50), ("−2 m", -2), ("+2 m", 2), ("+50 m", 50)]
        .into_iter()
        .enumerate()
    {
        ui.button(
            [18. + 116. * i as f32, 151., 109., 40.],
            Dark,
            label,
            if (delta < 0 && d == 0) || (delta > 0 && d == end) {
                Disabled
            } else {
                MoveReview(delta)
            },
        );
    }
    let next = bridges
        .iter()
        .map(middle)
        .find(|&p| p > d)
        .or_else(|| bridges.first().map(middle));
    ui.button(
        [18., 203., 225., 41.],
        Dark,
        "Next bridge",
        next.filter(|&to| !playing && to != d)
            .map_or(Disabled, inspect),
    );
    ui.button(
        [251., 203., 224., 41.],
        Primary,
        "Back to now",
        Send(Intent::Follow(r.view.member)),
    );
    true
}

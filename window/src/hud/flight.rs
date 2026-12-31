//! A marker moves the camera. Entry still requires a live pick.
use super::*;

pub(super) fn loading(ui: &mut Sheet, r: &Reading) {
    let x = (ui.w - 522.) / 2.;
    let y = (ui.h - 230.) / 2.;
    ui.box_at([x, y, 522., 230.], NIGHT);
    ui.line([24., 14.], Title, WARM, r.title());
    if let Some(error) = &r.atlas.error {
        ui.line([24., 70.], Strong, WARN, "This map could not be opened");
        ui.paragraph([24., 98., 474.], PAPER, error);
        ui.button(
            [24., 170., 222., 40.],
            Dark,
            "Try the other city",
            Send(Intent::Switch),
        );
    } else {
        ui.line([24., 78.], Heading, PAPER, "Opening the settlement");
        ui.paragraph([24.,116.,467.],MIST,"Loading the terrain and checking building assignments. The game uses fictional residents and homes.");
        ui.line(
            [24., 183.],
            Small,
            WARM,
            format!(
                "DAY {}    /    {}",
                r.session.today() + 1,
                crate::host::display_tick(r.world().tick)
            ),
        );
    }
}

pub(super) fn fly(ui: &mut Sheet, r: &Reading) {
    if let Some(roof) = r.roof {
        selection(ui, r, roof);
    } else {
        invitation(ui, r);
    }
    navigation(ui, r);
}

fn invitation(ui: &mut Sheet, r: &Reading) {
    let h = r.view.marker;
    let focused = r.view.notice.starts_with("Look for household ");
    ui.box_at(
        [MARGIN, ui.h - 222. - ui.bottom_clearance(), 444., 174.],
        NIGHT,
    );
    ui.line(
        [20., 14.],
        Small,
        WARM,
        format!(
            "{} FICTIONAL HOMES    /    {} RESIDENTS",
            r.world().households.len(),
            r.world().residents.len()
        ),
    );
    let title = if focused {
        "Pick the marked roof"
    } else if r.entered {
        "Continue your day"
    } else {
        "Choose a household"
    };
    ui.line([20., 29.], Title, PAPER, title);
    let prompt = if focused {
        "Press R now, or click the roof once the view stops.".to_owned()
    } else if r.entered {
        format!(
            "Home {}   /   {}  &  {}   /   {}",
            r.h(),
            person(2 * r.h()),
            person(2 * r.h() + 1),
            money(r.world().households[r.h()].cash)
        )
    } else {
        format!("Find home {h}, then click the roof below the pin.")
    };
    ui.line([20., 81.], Body, MIST, prompt);
    if r.entered && !focused {
        ui.button(
            [20., 113., 191., 43.],
            Primary,
            format!("Return to {}", r.h()),
            Send(Intent::Enter(r.h())),
        );
        ui.button(
            [221., 113., 203., 43.],
            Dark,
            format!("Find home {h}"),
            Send(Intent::Focus(h)),
        );
        return;
    }
    ui.button(
        [20., 113., 191., 43.],
        Primary,
        format!("Find home {h}"),
        Send(Intent::Focus(h)),
    );
    if r.entered {
        ui.button(
            [221., 113., 203., 43.],
            Dark,
            format!("Return to {}", r.h()),
            Send(Intent::Enter(r.h())),
        );
    } else {
        ui.button([221., 113., 203., 43.], Dark, "Browse homes", r.directory());
    }
}

fn selection(ui: &mut Sheet, r: &Reading, roof: &Roof) {
    let count = roof.homes.len();
    let height = if count == 0 {
        198.
    } else {
        122. + if count > INLINE {
            44.
        } else {
            count as f32 * 44.
        }
    };
    ui.box_at(
        [
            MARGIN,
            ui.h - height - 48. - ui.bottom_clearance(),
            444.,
            height,
        ],
        NIGHT,
    );
    let tag = if roof.tag == "yes" || roof.tag.is_empty() {
        "Building".to_string()
    } else {
        roof.tag.replace('_', " ")
    };
    ui.line(
        [20., 14.],
        Small,
        WARM,
        format!("{tag}    /    {}", roof.key),
    );
    if count == 0 {
        ui.line([20., 34.], ClockFace, PAPER, "No fictional households here");
        let explanation = if let Some(id) = roof.job {
            let used = r
                .world()
                .residents
                .iter()
                .filter(|p| p.job == id && matches!(p.phase, Phase::Working(_)))
                .count();
            format!(
                "Workplace {id}   ·   {} of {} places filled",
                used,
                r.world().workplaces[id].capacity
            )
        } else {
            "Try the marked home or pick another roof.".to_string()
        };
        ui.line([20., 83.], Body, MIST, explanation);
        ui.button(
            [20., 136., 192., 42.],
            Primary,
            format!("Find home {}", r.view.marker),
            Send(Intent::Focus(r.view.marker)),
        );
        ui.button([222., 136., 202., 42.], Dark, "Browse homes", r.directory());
        return;
    }
    let title = if count == 1 {
        "One fictional household".to_owned()
    } else {
        format!("{count} fictional households")
    };
    ui.line([20., 31.], ClockFace, PAPER, title);
    ui.line(
        [20., 75.],
        Body,
        MIST,
        "Choose who to play. Everyone shares the clock.",
    );
    if count > INLINE {
        let start = roof
            .homes
            .iter()
            .position(|&h| h == r.view.marker)
            .unwrap_or_default()
            / menus::ROWS;
        ui.button(
            [20., 103., 404., 38.],
            Primary,
            "Choose a household",
            Open(Page::Building(start)),
        );
        return;
    }
    for (i, &h) in roof.homes.iter().enumerate() {
        let label = format!(
            "Enter {h}     /     {}  &  {}",
            person(2 * h),
            person(2 * h + 1)
        );
        let style = if count == 1 || h == r.view.marker {
            Primary
        } else {
            Dark
        };
        ui.button(
            [20., 103. + 44. * i as f32, 404., 38.],
            style,
            label,
            FromRoof(h),
        );
    }
}

// Longer lists must never spill over the camera controls, even when
// all the households on a custom map share a single building.
const INLINE: usize = 4;

fn group(homes: &[usize], page: usize) -> (usize, usize, &[usize]) {
    let pages = homes.len().div_ceil(menus::ROWS).max(1);
    let page = page.min(pages - 1);
    let start = page * menus::ROWS;
    (
        page,
        pages,
        &homes[start..homes.len().min(start + menus::ROWS)],
    )
}

pub(super) fn chooser(ui: &mut Sheet, r: &Reading, p: usize) {
    let Some(roof) = r.roof else {
        return;
    };
    let (p, pages, homes) = group(&roof.homes, p);
    menus::paper(ui, 556., 544., "Shared building");
    ui.line(
        [24., 66.],
        Body,
        OCEAN,
        format!("{} fictional homes   /   {}", roof.homes.len(), roof.key),
    );
    for (i, &h) in homes.iter().enumerate() {
        let label = format!(
            "Enter {h}     /     {}  &  {}",
            person(h * 2),
            person(h * 2 + 1)
        );
        ui.button(
            [24., 102. + i as f32 * 51., 508., 42.],
            if h == r.view.marker { Primary } else { Dark },
            label,
            FromRoof(h),
        );
    }
    ui.button(
        [24., 470., 145., 43.],
        Sand,
        "Previous",
        Open(Page::Building((p + pages - 1) % pages)),
    );
    ui.line([232., 480.], Strong, INK, format!("{} / {pages}", p + 1));
    ui.button(
        [387., 470., 145., 43.],
        Sand,
        "Next",
        Open(Page::Building((p + 1) % pages)),
    );
}

#[test]
fn one_address_can_offer_every_home_once() {
    for count in [0, 1, 4, 5, 7, 8, 16, 250] {
        let homes = (0..count).rev().collect::<Vec<_>>();
        let (last, pages, _) = group(&homes, usize::MAX);
        assert_eq!(last + 1, pages);
        let shown: Vec<usize> = (0..pages)
            .flat_map(|p| {
                let (_, _, here) = group(&homes, p);
                assert!(here.len() <= menus::ROWS);
                here.iter().copied()
            })
            .collect();
        assert_eq!(homes, shown);
    }
}

fn navigation(ui: &mut Sheet, r: &Reading) {
    if ui.bottom_clearance() > 0. {
        ui.box_at([MARGIN, ui.h - 101., ui.w - 32., 53.], NIGHT);
        ui.line(
            [12., 16.],
            Small,
            MIST,
            "WASD fly    Q / E height    Drag to look    Shift fast",
        );
        if r.entered && r.roof.is_some() {
            ui.button(
                [ui.w - 405., 7., 117., 39.],
                Dark,
                format!("Home {}", r.h()),
                Send(Intent::Enter(r.h())),
            );
        }
        if r.entered && r.roof.is_none_or(|roof| !roof.homes.is_empty()) {
            ui.button([ui.w - 282., 7., 117., 39.], Dark, "Homes", r.directory());
        }
        ui.button(
            [ui.w - 159., 7., 119., 39.],
            Dark,
            "Overview",
            Send(Intent::Fly),
        );
        return;
    }
    let x = ui.w - 530.;
    if r.entered && r.roof.is_some() {
        let jobs_only = r.roof.is_some_and(|roof| roof.homes.is_empty());
        let w = if jobs_only { 170. } else { 344. };
        ui.box_at([ui.w - w - MARGIN, ui.h - 149., w, 51.], NIGHT);
        ui.button(
            [7., 7., 156., 37.],
            Dark,
            format!("Return to {}", r.h()),
            Send(Intent::Enter(r.h())),
        );
        if !jobs_only {
            ui.button([171., 7., 166., 37.], Dark, "Browse homes", r.directory());
        }
    } else if r.entered {
        ui.box_at([ui.w - 196., ui.h - 149., 180., 51.], NIGHT);
        ui.button([7., 7., 166., 37.], Dark, "Browse homes", r.directory());
    }
    ui.box_at([x, ui.h - 91., 514., 43.], NIGHT);
    ui.line(
        [14., 11.],
        Small,
        MIST,
        "WASD  Fly     Q / E  Height     Drag  Look     Shift  Fast",
    );
    ui.button([394., 5., 114., 33.], Dark, "Overview", Send(Intent::Fly));
}

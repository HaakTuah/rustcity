//! Exercise actual journal actions, receipt selection and visible Bevy text.
//! No fonts or renderer are needed to inspect the submitted rows.
use super::*;
use crate::{host::Play, landscape::roster::Roster, sample};
use rustcity::Map;

fn enter(app: &mut App, action: Option<Choice>) {
    let w = app.world_mut();
    if let Some(action) = action {
        let focus = w
            .query::<&Control>()
            .iter(w)
            .find(|c| c.action == action)
            .map(controls::Focus::from)
            .expect("journal link");
        w.resource_mut::<controls::Input>().tab = Some(focus);
    }
    w.resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

fn desk(source: Queue, page: Option<usize>) -> Choice {
    Open(Page::Journal(0, Leaf::Workplace(1, source, page)))
}

fn button(app: &mut App, label: &str) -> Option<Choice> {
    let w = app.world_mut();
    w.query::<(&Text, &ChildOf)>()
        .iter(w)
        .find_map(|(text, parent)| {
            if text.0 != label {
                return None;
            }
            w.get::<Control>(parent.parent()).map(|c| c.action)
        })
}

fn inspect(app: &mut App, source: Queue, paid: usize, lost: usize) {
    // Follow the enabled page buttons to read every row, even when the
    // two arrivals fall on opposite sides of a page break.
    let mut found = [false; 2];
    let mut visit = false;
    let limit = app.world().resource::<Town>().0.world().residents.len();
    for _ in 0..limit {
        let Some(earlier) = button(app, "Earlier") else {
            break;
        };
        enter(app, Some(earlier));
    }
    assert!(button(app, "Earlier").is_none());
    for _ in 0..limit {
        let w = app.world_mut();
        visit |= w
            .query::<&Control>()
            .iter(w)
            .any(|c| matches!(c.action, Send(Intent::Visit(_))));
        let mut labels = w.query::<(&Text, &Node)>();
        let heading = if source == Queue::Played {
            "Your town"
        } else {
            "No orders since day 1"
        };
        assert!(labels.iter(w).any(|(text, _)| text.0 == heading));
        for (i, id) in [paid, lost].into_iter().enumerate() {
            let Some((_, pos)) = labels.iter(w).find(|(text, _)| text.0 == person(id)) else {
                continue;
            };
            assert!(!found[i]);
            found[i] = true;
            let label = if i == 0 {
                "63.00 kr paid"
            } else {
                "Turned away"
            };
            assert!(
                labels
                    .iter(w)
                    .any(|(t, node)| node.top == pos.top && t.0.starts_with(label))
            );
        }
        let Some(next) = button(app, "Next") else {
            break;
        };
        enter(app, Some(next));
    }
    assert!(button(app, "Next").is_none());
    assert!(found.into_iter().all(|v| v));
    assert_eq!(visit, source == Queue::Played);
}

fn owner(home: usize, tick: u32) -> Result<Session, String> {
    let (plan, streets) = sample::track(Map::MappedRustCity);
    let mut town = Session::new(&plan, &streets, sample::SEED)?;
    for order in [Action::Select(home), Action::Bike] {
        town.order(town.request(order))?;
    }
    for _ in 0..tick {
        town.tick()?;
    }
    Ok(town)
}

fn journal(town: Session) -> App {
    let mut app = App::new();
    app.insert_resource(Town(town))
        .add_plugins((MinimalPlugins, Play))
        .init_resource::<Atlas>()
        .init_resource::<Frame>()
        .init_resource::<Roster>()
        .init_resource::<Fonts>()
        .init_resource::<UiScale>()
        .add_systems(Update, present.in_set(Stage::Hud));
    test_keyboard(&mut app);
    app.world_mut().spawn(Window::default());
    app.world_mut().resource_mut::<Atlas>().loaded = true;
    app.world_mut().resource_mut::<Book>().page = Page::Journal(0, Leaf::Day);
    app.update();
    app
}

fn press(app: &mut App, name: &str) {
    let action = button(app, name).expect("active button");
    enter(app, Some(action));
}

fn visit(app: &mut App) -> usize {
    let w = app.world_mut();
    w.query::<&Control>()
        .iter(w)
        .find_map(|c| match c.action {
            Send(Intent::Visit(id)) => Some(id),
            _ => None,
        })
        .expect("other worker")
}

fn says(app: &mut App, phrase: &str) -> bool {
    let w = app.world_mut();
    w.query::<&Text>()
        .iter(w)
        .any(|text| text.0.contains(phrase))
}

#[test]
fn enter_switches_both_outcomes_and_only_the_played_queue_can_visit() -> Result<(), String> {
    let town = owner(sample::BUYER, 80)?;
    let saved = town.save();
    let mut app = journal(town);
    enter(&mut app, Some(desk(Queue::Played, None)));
    inspect(&mut app, Queue::Played, 199, 32);
    enter(&mut app, None);
    inspect(&mut app, Queue::NoOrders, 32, 199);
    enter(&mut app, None);
    inspect(&mut app, Queue::Played, 199, 32);
    assert_eq!(app.world().resource::<Town>().0.save(), saved);
    Ok(())
}

#[test]
fn comparing_each_desk_visits_that_job_and_separates_a_later_payment() -> Result<(), String> {
    for (buyer, changed, worker) in [(99, 1, 32), (5, 0, 277)] {
        for tick in [65, 66, 80] {
            for member in 0..2 {
                let town = owner(buyer, tick)?;
                let job = town.world().residents[2 * buyer + member].job;
                let mut app = journal(town);
                enter(
                    &mut app,
                    Some(Open(Page::Journal(
                        0,
                        Leaf::Workplace(member, Queue::Played, None),
                    ))),
                );
                press(&mut app, "Compare pay");
                let id = visit(&mut app);
                if member == changed {
                    assert_eq!(id, worker);
                }
                assert_eq!(
                    app.world().resource::<Town>().0.world().residents[id].job,
                    job
                );
                if buyer == 99 {
                    let label = if tick == 65 {
                        "Hired 08:30 · Pay due 16:30"
                    } else {
                        "Hired 08:30 · Paid 63.00 kr"
                    };
                    assert!(says(&mut app, label));
                }
                enter(&mut app, None);
                assert_eq!(app.world().resource::<Town>().0.active(), id / 2);
                assert_eq!(app.world().resource::<View>().member, id % 2);
            }
        }
    }
    Ok(())
}

#[test]
fn switching_reference_keeps_the_first_worker_and_the_visited_job() -> Result<(), String> {
    let mut town = owner(sample::BUYER, 80)?;
    for order in [Action::Select(7), Action::Bike, Action::Select(16)] {
        town.order(town.request(order))?;
    }
    let saved = town.save();
    let mut app = journal(town);
    enter(
        &mut app,
        Some(Open(Page::Journal(
            0,
            Leaf::Workplace(0, Queue::Played, None),
        ))),
    );
    press(&mut app, "Compare pay");
    assert_eq!(visit(&mut app), 199);
    assert!(says(&mut app, "Wallet −63.00 kr"));
    press(&mut app, "Compare last order");
    assert_eq!(visit(&mut app), 199);
    assert!(says(&mut app, "Wallet 0.00 kr"));
    assert!(says(&mut app, "Home 7  ·  Bikes for both"));
    press(&mut app, "Compare");
    assert!(says(&mut app, "Without last order"));
    assert_eq!(visit(&mut app), 199);
    press(&mut app, "Next");
    assert_ne!(visit(&mut app), 199);
    press(&mut app, "Previous");
    assert_eq!(visit(&mut app), 199);
    press(&mut app, "Compare all orders");
    assert_eq!(visit(&mut app), 199);
    assert!(says(&mut app, "Wallet −63.00 kr"));
    assert_eq!(app.world().resource::<Town>().0.save(), saved);
    Ok(())
}

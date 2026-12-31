use super::*;

fn together(test: impl FnOnce(&mut Family)) {
    let mut game = Game::new(2, 20261227).unwrap();
    game.enable_routines(Stage::Social).unwrap();
    let w = &mut game.world;
    let life = w.routines.as_mut().unwrap();
    let mut family = Family {
        minds: &mut life.people[..2],
        people: &mut w.residents[..2],
        wallet: &mut w.households[0],
        shop: &mut w.external.shop,
        stats: &mut life.counts,
        clocks: [Clock {
            wake: 360,
            due: 435,
        }; 2],
        stage: Stage::Social,
        priority: Priority::Personal,
        first: 0,
    };
    for k in 0..2 {
        family.people[k].hunger = 48;
        let m = &mut family.minds[k];
        m.hygiene_need = 100;
        m.orderliness = 75;
        m.appetite = 60;
        m.social_need = 77;
        m.sociability = 25 + 18 * k as u8;
    }
    test(&mut family);
}

#[test]
fn minute_receipts_include_the_edges_but_never_an_unpaid_breakfast() {
    for (activity, cash, finish) in [
        (Shower, 0, Some(Shower)),
        (Breakfast, MEAL_PRICE, Some(Breakfast)),
        (Breakfast, MEAL_PRICE - 1, None),
    ] {
        for edge in [0, 14] {
            together(|f| {
                f.wallet.cash = cash;
                f.clocks[0].wake = 360 + edge;
                f.clocks[1].wake = 390;
                f.minds[0].start(activity, 359);
                f.minds[0].remaining = 1;
                f.minds[0].position = activity.target(0);
                let mut minutes = Vec::new();
                let mut observation = record::Observation {
                    cache: &mut IndoorCache::default(),
                    records: Some(&mut minutes),
                    plans: &mut [],
                };
                for now in 360..375 {
                    observation.advance(f, 0, now);
                }
                assert_eq!(minutes.len(), 15);
                for (i, minute) in minutes.iter().enumerate() {
                    assert_eq!(minute.minute, 361 + i as u16);
                    if i < usize::from(edge) {
                        assert_eq!(minute.completed, [None, None]);
                    }
                }
                let end = &minutes[usize::from(edge)];
                assert_eq!(end.minute, 361 + edge);
                assert_eq!(end.completed, [finish, None]);
                if activity == Breakfast && cash < MEAL_PRICE {
                    assert_eq!(f.stats.unpaid_meals, 1);
                    assert_eq!(f.people[0].meals, 0);
                }
            });
        }
    }
}

#[test]
fn simultaneous_bids_one_shower_and_one_stove_both_finish() {
    for first in 0..2 {
        together(|f| {
            f.first = first;
            let start = f.wallet.cash;
            f.minute(360, &mut IndoorCache::default());
            assert_eq!(f.stats.shower_races, 1);
            assert_eq!(f.minds[first].activity, Shower);
            assert_eq!(f.minds[1 - first].activity, Free);
            assert_eq!(f.minds[first].showers, 0);
            for t in 361..435 {
                f.minute(t, &mut IndoorCache::default());
                assert!(
                    !f.minds[0].activity.exclusive() || f.minds[0].activity != f.minds[1].activity
                );
            }
            assert_eq!(start - f.wallet.cash, 2 * MEAL_PRICE);
            assert_eq!(*f.shop, 2 * MEAL_PRICE);
            for m in &*f.minds {
                assert_eq!(
                    (m.showers, m.breakfasts, m.bond.meetings, m.activity),
                    (1, 1, 1, Door)
                );
            }
            assert_ne!(f.minds[0].bond.warmth, f.minds[1].bond.warmth);
        });
    }
}

#[test]
fn a_missing_partner_no_arrival_or_interrupted_chat_never_earns_credit() {
    together(|f| {
        for m in &mut *f.minds {
            m.start(Talk, 360);
        }
        f.minds[0].position = SEATS[0];
        f.progress(361);
        assert_eq!(f.minds[0].remaining, 6);
        f.minds[1].position = SEATS[1];
        for t in 362..367 {
            f.progress(t);
        }
        assert_eq!(f.minds[1].remaining, 1);
        assert_eq!(f.minds[1].bond, Bond::default());
        f.people[1].phase = Phase::Outbound(1);
        f.progress(367);
        assert_eq!(f.stats.cancelled_chats, 1);
        assert_eq!(f.stats.meetings, 0);
        assert!(f
            .minds
            .iter()
            .all(|m| m.bond == Bond::default() && m.activity == Free));
    });
    together(|f| {
        f.minds[0].start(Talk, 360);
        f.minds[1].start(Breakfast, 360);
        f.progress(361);
        assert_eq!(f.minds[1].activity, Breakfast);
        assert_eq!(f.minds[0].activity, Free);
        assert_eq!(f.stats.meetings, 0);
    });
}

#[test]
fn monetary_check_runs_again_at_consumption() {
    together(|f| {
        f.minds[0].start(Breakfast, 360);
        f.minds[0].position = STOVE;
        f.wallet.cash = MEAL_PRICE - 1;
        let before = f.people[0].hunger;
        for t in 361..=371 {
            f.progress(t);
        }
        assert_eq!(f.stats.unpaid_meals, 1);
        assert_eq!(f.people[0].hunger, before);
        assert_eq!(f.wallet.cash, MEAL_PRICE - 1);
        assert_eq!(*f.shop, 0);
    });
}

#[test]
fn a_valid_checksum_cannot_hide_forged_rewards_or_double_booking() {
    let mut game = Game::new(250, 20261227).unwrap();
    game.enable_routines(Stage::Social).unwrap();
    for _ in 0..26 {
        game.tick().unwrap();
    }
    let mut bad = game.clone();
    bad.world.routines.as_mut().unwrap().people[1].bond.warmth += 1;
    assert!(Game::load(&bad.save()).is_err());
    let lives = game.world.routines.as_mut().unwrap();
    for m in &mut lives.people[..2] {
        m.start(Shower, 389);
        m.position = SHOWER;
    }
    assert!(Game::load(&game.save()).is_err());
}

#[test]
fn a_resumed_conversation_requires_elapsed_joint_time() {
    let mut game = Game::new(250, 20261227).unwrap();
    game.enable_routines(Stage::Social).unwrap();
    for _ in 0..26 {
        game.tick().unwrap();
    }
    let mut fast = game.clone();
    for m in &mut fast.world.routines.as_mut().unwrap().people[262..264] {
        assert_eq!(m.activity, Talk);
        m.remaining = 1;
    }
    assert!(Game::load(&fast.save()).is_err());

    game.tick().unwrap();
    let mut dated = game.clone();
    for m in &mut dated.world.routines.as_mut().unwrap().people[262..264] {
        assert_eq!(m.bond.meetings, 1);
        m.bond.last_minute = 1;
    }
    assert!(Game::load(&dated.save()).is_err());
    for m in &mut game.world.routines.as_mut().unwrap().people[262..264] {
        m.done &= !Talk.flag();
    }
    assert!(Game::load(&game.save()).is_err());
}

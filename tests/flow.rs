//! Trips compete for real slots. Only finished shifts earn wages, including after a reload.
use rustcity::Phase::{Home, Inbound, Outbound, Working};
use rustcity::{Game, Phase, World, MEAL_PRICE, SHIFT_TICKS, TICKS_PER_DAY, WAGE};

fn check_transition(from: Phase, to: Phase) {
    match (from, to) {
        (Home, Home | Outbound(1..=u8::MAX)) | (Inbound(1), Home) => {}
        (Outbound(1), Working(SHIFT_TICKS)) => {}
        (Outbound(1) | Working(1), Inbound(1..=u8::MAX)) => {}
        (Outbound(a), Outbound(b)) | (Working(a), Working(b)) | (Inbound(a), Inbound(b)) => {
            assert!(a > 1 && b == a - 1, "{from:?} to {to:?}");
        }
        _ => panic!("invalid trip from {from:?} to {to:?}"),
    }
}

fn check_occupancy(before: &World, after: &World) {
    assert_eq!(after.workplaces.len(), before.workplaces.len());
    let mut demand = vec![0usize; before.workplaces.len()];
    let mut occupied = demand.clone();
    for r in &before.residents {
        if matches!(r.phase, Outbound(1) | Working(2..=SHIFT_TICKS)) {
            demand[r.job] += 1;
        }
    }
    for r in &after.residents {
        if matches!(r.phase, Working(_)) {
            occupied[r.job] += 1;
        }
    }
    for (i, job) in after.workplaces.iter().enumerate() {
        assert_eq!(job.capacity, before.workplaces[i].capacity);
        assert_eq!(occupied[i], demand[i].min(job.capacity), "workplace {i}");
    }
}

#[test]
fn trips_slots_and_accounts_agree_every_quarter_hour() {
    assert_eq!((TICKS_PER_DAY, SHIFT_TICKS), (24 * 4, 8 * 4));
    let mut game = Game::new(8, 17).unwrap();
    let start = game.world();
    assert_eq!(start.households.len(), 8);
    let mut members = [0; 8];
    for r in &start.residents {
        members[r.household] += 1;
        assert!(r.job < start.workplaces.len());
        assert_eq!(r.phase, Home);
        assert_eq!((r.shifts, r.denials), (0, 0));
        assert!(r.hunger <= 100 && r.fatigue <= 100);
    }
    assert_eq!(members, [2; 8]);
    let mut cash: Vec<_> = start.households.iter().map(|h| h.cash).collect();
    let mut payroll = start.external.payroll;
    let mut shop = start.external.shop;
    let total = cash.iter().sum::<i64>() + payroll + shop;
    assert_eq!(start.total_money(), total);
    let (mut departures, mut returns, mut completions, mut denials) = (0, 0, 0, 0);
    let opening_shop = shop;
    let opening_payroll = payroll;

    for _ in 0..2 * TICKS_PER_DAY {
        let before = game.world().clone();
        game.tick().unwrap();
        let now = game.world();
        assert_eq!(now.tick, before.tick + 1);
        assert_eq!(now.residents.len(), 16);
        assert_eq!(now.households.len(), 8);
        check_occupancy(&before, now);
        for (a, b) in before.residents.iter().zip(&now.residents) {
            assert_eq!((a.household, a.job), (b.household, b.job));
            assert!(b.hunger <= 100 && b.fatigue <= 100);
            check_transition(a.phase, b.phase);
            let paid = a.phase == Working(1);
            let denied = matches!((a.phase, b.phase), (Outbound(1), Inbound(_)));
            assert_eq!(b.shifts, a.shifts + u32::from(paid));
            assert_eq!(b.denials, a.denials + u32::from(denied));
            departures += usize::from(a.phase == Home && b.phase != Home);
            returns += usize::from(a.phase == Inbound(1));
            denials += usize::from(denied);
            if paid {
                completions += 1;
                payroll -= WAGE;
                cash[a.household] += WAGE;
            }
            if b.hunger < a.hunger {
                assert!(a.phase == Home || b.phase == Home);
                shop += MEAL_PRICE;
                cash[a.household] -= MEAL_PRICE;
            }
        }
        for (household, &expected) in now.households.iter().zip(&cash) {
            assert_eq!(household.cash, expected);
            assert!(household.cash >= 0);
        }
        assert_eq!(now.external.payroll, payroll);
        assert_eq!(now.external.shop, shop);
        assert_eq!(now.total_money(), total);
    }
    let residents = &game.world().residents;
    let away = residents.iter().filter(|r| r.phase != Home).count();
    let inbound = residents
        .iter()
        .filter(|r| matches!(r.phase, Inbound(_)))
        .count();
    assert_eq!(departures, returns + away);
    assert_eq!(completions + denials, returns + inbound);
    assert!(returns > 0 && completions > 0 && denials > 0);
    assert!(payroll < opening_payroll && shop > opening_shop);
}

#[test]
fn resuming_during_a_trip_or_shift_preserves_the_next_day() {
    for phase in [Outbound(1), Working(SHIFT_TICKS / 2)] {
        let mut game = Game::new(8, 17).unwrap();
        let reached = (0..TICKS_PER_DAY).any(|_| {
            game.tick().unwrap();
            game.world().residents.iter().any(|r| r.phase == phase)
        });
        assert!(reached, "no resident reached {phase:?}");
        let mut resumed = Game::load(&game.save()).unwrap();
        assert_eq!(resumed, game);
        for _ in 0..TICKS_PER_DAY {
            game.tick().unwrap();
            resumed.tick().unwrap();
            assert_eq!(resumed, game);
        }
        assert_eq!(resumed.save(), game.save());
    }
}

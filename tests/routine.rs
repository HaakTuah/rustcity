use rustcity::{Activity, Game, Stage, TICKS_PER_DAY};

#[test]
fn no_view_can_change_an_unobserved_meeting_or_its_consequences() -> Result<(), String> {
    let mut a = Game::new(250, 20261227)?;
    a.enable_routines(Stage::Social)?;
    assert!(a.enable_routines(Stage::Social).is_err());
    for _ in 0..26 {
        a.tick()?;
    }
    let m = &a.world().routines().unwrap().people[262];
    assert_eq!(
        (m.activity, m.remaining, m.bond.meetings),
        (Activity::Talk, 4, 0)
    );
    let mut b = Game::load(&a.save())?;
    let mut c = a.clone();
    let mut player = b.clone();
    player.select(131)?;
    player.on_time(0)?;
    let before = player.clone();
    assert!(player.on_time(0).is_err());
    assert!(player.on_time(2).is_err());
    assert!(player == before);
    player.select(42)?;
    let mut replay = Game::load(&player.save())?;
    for t in 26..2 * TICKS_PER_DAY {
        a.select(131)?;
        b.select(3)?;
        c.select(t as usize % 250)?;
        player.select(100)?;
        for g in [&mut a, &mut b, &mut c, &mut player, &mut replay] {
            g.tick()?;
        }
        assert!(a.world() == b.world() && b.world() == c.world());
        assert!(player.world() == replay.world());
        assert_eq!(b.world().total_money(), player.world().total_money());
        if t == 26 || t == 95 {
            assert_eq!(a.world().routines().unwrap().people[262].bond.meetings, 1);
            assert_eq!(
                player.world().routines().unwrap().people[262].bond.meetings,
                0
            );
        }
        if t == 30 {
            player = Game::load(&player.save())?;
        }
    }
    player.select(131)?;
    assert_ne!(
        player.world().routines().unwrap().people[262].bond,
        b.world().routines().unwrap().people[262].bond
    );
    Ok(())
}

#[test]
fn priority_changes_a_departure_without_selecting_the_home_again() -> Result<(), String> {
    let mut x = Game::new(250, 20261227)?;
    x.enable_routines(Stage::Social)?;
    let mut y = x.clone();
    y.select(1)?;
    y.on_time(1)?;
    y.select(7)?;
    for _ in 0..30 {
        x.tick()?;
        y.tick()?;
    }
    assert_eq!(x.world().departure(3), 31);
    assert_eq!(y.world().departure(3), 30);
    assert_ne!(x.world().residents[3].phase, y.world().residents[3].phase);
    assert_eq!(x.world().total_money(), y.world().total_money());
    Ok(())
}

#[test]
fn full_routines_keep_cached_paths_optional_through_recovery_and_day_twenty_eight(
) -> Result<(), String> {
    use rustcity::{IndoorCache, MAX_TICK};
    let mut a = Game::new(16, 7)?;
    a.enable_routines(Stage::Context)?;
    let total = a.world().total_money();
    let mut b = a.clone();
    let mut cache = IndoorCache::default();
    let mut hits = 0;
    for t in 0..MAX_TICK {
        if t % 96 == 24 {
            for g in [&mut a, &mut b] {
                g.select((t as usize / 96) % 16)?;
                g.on_time((t as usize / 96) % 2)?;
                if t == 24 {
                    g.buy_bike()?;
                }
            }
        }
        a.tick()?;
        b.select((t % 16) as usize)?;
        b.tick_with_paths(&mut cache)?;
        if t % 96 == 26 || t % 96 == 30 || t == MAX_TICK - 1 {
            b = Game::load(&b.save())?;
            hits += cache.hits();
            cache = IndoorCache::default();
        }
        assert!(a.world() == b.world(), "changed at {t}");
        assert_eq!(b.world().total_money(), total);
    }
    let c = a.world().routines().unwrap().counts;
    assert!(hits > 0 && c.replans > 0 && c.meetings > 0);
    assert_eq!((c.encroachments, c.unresolved), (0, 0));
    assert!(a.on_time(0).is_err());
    Ok(())
}

#[test]
fn full_population_finishes_the_last_morning_and_loads_the_last_save() -> Result<(), String> {
    use rustcity::{IndoorCache, MAX_HOUSEHOLDS, MAX_TICK};
    let mut game = Game::new(MAX_HOUSEHOLDS, 20261227)?;
    game.enable_routines(Stage::Context)?;
    let total = game.world().total_money();
    let mut cache = IndoorCache::default();
    for tick in 0..MAX_TICK {
        if tick % TICKS_PER_DAY == 26 {
            game.select((tick as usize * 17) % MAX_HOUSEHOLDS)?;
            game = Game::load(&game.save())?;
            cache = IndoorCache::default();
        }
        game.tick_with_paths(&mut cache)?;
    }
    let saved = game.save();
    assert!(game == Game::load(&saved)?);
    let w = game.world();
    assert_eq!(w.total_money(), total);
    assert_eq!(w.residents.len(), 2000);
    assert_eq!(w.routines().unwrap().counts.encroachments, 0);
    for r in &w.residents {
        assert_eq!(r.shifts + r.missed + r.denials, 28);
    }
    Ok(())
}

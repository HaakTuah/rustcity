//! Time initialization and whole weeks without serializing the world at each tick.
//! The untimed comparisons ensure identical end state for the same plan and actions.
use rustcity::{
    play::{Action, Session},
    Game, IndoorCache, Stage,
};
use std::{
    fs,
    hint::black_box,
    time::{Duration, Instant},
};

const DAYS: usize = 7;
const N: usize = DAYS * 96;
const SEED: u64 = 20261227;

fn simulate(game: &mut Game, samples: &mut Vec<Duration>) -> Result<Duration, String> {
    let mut cache = IndoorCache::default();
    let start = Instant::now();
    for t in 0..N {
        let tick = Instant::now();
        if t == 27 {
            game.select(106)?;
            game.buy_bike()?;
        }
        game.tick_planned(&mut cache, None, None)?;
        samples.push(tick.elapsed());
    }
    black_box(game.world().tick);
    Ok(start.elapsed())
}

fn session(s: &mut Session, samples: &mut Vec<Duration>) -> Result<Duration, String> {
    let start = Instant::now();
    for t in 0..N {
        let tick = Instant::now();
        if t == 27 {
            s.order(s.request(Action::Select(106)))?;
            s.order(s.request(Action::Bike))?;
        }
        s.tick()?;
        samples.push(tick.elapsed());
    }
    black_box(s.world().tick);
    Ok(start.elapsed())
}

fn repeat(city: &str) -> Result<(), String> {
    let plan = fs::read_to_string(format!("/maps/{city}.plan")).unwrap();
    let streets = fs::read_to_string(format!("/maps/{city}.streets")).unwrap();
    let mut results = Vec::new();
    let mut direct_samples = Vec::with_capacity(N * 5);
    let mut session_samples = Vec::with_capacity(N * 5);
    for i in 0..=5 {
        let start = Instant::now();
        let mut game = Game::routed(&plan, &streets, SEED)?;
        game.enable_routines(Stage::Context)?;
        let load = start.elapsed();
        let mut s = Session::new(&plan, &streets, SEED)?;
        assert_eq!(game.world(), s.world());
        assert_eq!(s.world().residents.len(), 500);
        assert_eq!(s.world().households.len(), 250);
        let (a, b) = if i % 2 == 0 {
            (
                simulate(&mut game, &mut direct_samples)?,
                session(&mut s, &mut session_samples)?,
            )
        } else {
            let b = session(&mut s, &mut session_samples)?;
            (simulate(&mut game, &mut direct_samples)?, b)
        };
        assert_eq!(game.world(), s.world());
        assert_eq!(game.save(), s.game_bytes());
        let save = s.save();
        let start = Instant::now();
        let restored = Session::load(&plan, &streets, &save)?;
        let reload = start.elapsed();
        assert_eq!(restored.game_bytes(), game.save());
        assert_eq!(restored.save(), save);
        let metrics = [
            load.as_secs_f64() * 1000.,
            N as f64 / a.as_secs_f64(),
            N as f64 / b.as_secs_f64(),
            reload.as_secs_f64() * 1000.,
        ];
        println!("{city} n={i} routed_ms={:.2} game_tps={:.1} session_tps={:.1} replay_ms={:.2} days={DAYS} save_bytes={}",
            metrics[0],metrics[1],metrics[2],metrics[3],save.len());
        if i != 0 {
            results.push(metrics);
        } else {
            direct_samples.clear();
            session_samples.clear();
        }
    }
    for (what, mut samples) in [("game", direct_samples), ("session", session_samples)] {
        assert_eq!(samples.len(), 5 * N);
        samples.sort_unstable();
        let ms = |percent: usize| {
            samples[(samples.len() * percent).div_ceil(100) - 1].as_secs_f64() * 1e3
        };
        println!(
            "{city} {what} tick_ms n={} median={:.5} p95={:.5} p99={:.5} max={:.5}",
            samples.len(),
            ms(50),
            ms(95),
            ms(99),
            ms(100)
        );
    }
    for (idx, label) in ["routed_ms", "game_tps", "session_tps", "replay_ms"]
        .into_iter()
        .enumerate()
    {
        let mut m: Vec<_> = results.iter().map(|r| r[idx]).collect();
        m.sort_by(f64::total_cmp);
        println!(
            "{city} {label} median={:.2} min={:.2} max={:.2}",
            m[2], m[0], m[4]
        );
    }
    Ok(())
}

fn main() -> Result<(), String> {
    for city in ["RustCity", "LongyearCity"] {
        repeat(city)?;
    }
    Ok(())
}

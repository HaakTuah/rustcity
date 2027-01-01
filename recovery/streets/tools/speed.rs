//! One process, one thread, independent Rust. No asset or window library.
use rustcity::{play::Session, Game, IndoorCache, Stage, TICKS_PER_DAY};
use std::{fs, hint::black_box, time::Instant};

const SEED: u64 = 448289;
const N: u32 = TICKS_PER_DAY * 7;

enum Job {
    Plain(Game),
    WithPaths(Game, IndoorCache),
    Recorded(Session),
}
impl Job {
    fn tick(&mut self) -> Result<(), String> {
        match self {
            Job::Plain(g) => g.tick(),
            Job::WithPaths(g, c) => g.tick_with_paths(c),
            Job::Recorded(s) => s.tick(),
        }
    }
    fn state(&self) -> &rustcity::World {
        match self {
            Job::Plain(g) | Job::WithPaths(g, _) => g.world(),
            Job::Recorded(s) => s.world(),
        }
    }
    fn bytes(&self) -> Vec<u8> {
        match self {
            Job::Plain(g) | Job::WithPaths(g, _) => g.save(),
            Job::Recorded(s) => s.game_bytes(),
        }
    }
    fn from(plan: &str, graph: &str, mode: usize) -> Result<Self, String> {
        if mode == 2 {
            return Session::new(plan, graph, SEED).map(Job::Recorded);
        }
        let mut g = Game::routed(plan, graph, SEED)?;
        g.enable_routines(Stage::Context)?;
        Ok(if mode == 0 {
            Job::Plain(g)
        } else {
            Job::WithPaths(g, IndoorCache::default())
        })
    }
}
fn run(city: &str) -> Result<(), String> {
    let p = fs::read_to_string(format!("/pack/{city}.plan")).unwrap();
    let g = fs::read_to_string(format!("/pack/{city}.streets")).unwrap();
    let mut a = Job::from(&p, &g, 0)?;
    let mut b = Job::from(&p, &g, 1)?;
    let mut c = Job::from(&p, &g, 2)?;
    // Run this proof separately so comparisons are outside the measured loops.
    for t in 1..=N {
        a.tick()?;
        b.tick()?;
        c.tick()?;
        assert!(
            a.state() == b.state() && b.state() == c.state(),
            "{city} diverged {t}"
        );
    }
    let expected = a.bytes();
    drop((a, b, c));
    for (trial, order) in [
        [0, 1, 2],
        [2, 1, 0],
        [1, 2, 0],
        [0, 2, 1],
        [2, 0, 1],
        [1, 0, 2],
    ]
    .iter()
    .enumerate()
    {
        for &mode in order {
            let name = ["plain", "paths", "receipts"][mode];
            let start = Instant::now();
            let mut job = Job::from(&p, &g, mode)?;
            let init = start.elapsed().as_nanos();
            let mut raw = [0; N as usize];
            let t0 = Instant::now();
            for v in &mut raw {
                let before = Instant::now();
                job.tick()?;
                *v = before.elapsed().as_nanos();
            }
            let step = t0.elapsed().as_nanos();
            assert!(black_box(job.bytes()) == expected);
            job.state().audit()?;
            let (hits, entries) = match job {
                Job::WithPaths(_, ref c) => (c.hits().to_string(), c.entries().to_string()),
                _ => ("-".to_owned(), "-".to_owned()),
            };
            for (i, x) in raw.iter().enumerate() {
                println!(
                    "{city}\t{trial}\t{name}\t{init}\t{step}\t{hits}\t{entries}\t{}\t{x}",
                    i + 1
                )
            }
        }
    }
    Ok(())
}
fn main() -> Result<(), String> {
    println!("town\ttrial\tmode\tinit_ns\tall_ns\thits\tentries\tend_tick\ttick_ns");
    for city in ["RustCity", "LongyearCity"] {
        run(city)?;
    }
    Ok(())
}

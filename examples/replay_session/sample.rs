//! Artificial U-shaped test track. The two protocol tags select test worlds,
//! never real locations. Keys are consecutive counters scoped to this fixture.
use rustcity::{Map, PER_METRE};
use std::fmt::Write;

pub const SEED: u64 = 41;
pub const BLOCKS: usize = 125;
pub const JOBS: usize = 50;

pub fn track(map: Map) -> (String, String) {
    let name = map.mapped_name().expect("use a mapped protocol tag");
    let mut plan = format!("rustcity-mapped\t1\t{name}\n");
    let mut streets = format!("rustcity-streets\t1\t{name}\n");
    let mut edges = String::new();
    let mut anchors = String::new();
    // All lengths are artificial. There is exactly one crossbar, at x = 0.
    // Homes and jobs are 12 units outside their respective parallel tracks.
    let unit = PER_METRE;
    for b in 0..BLOCKS {
        let x = b as i32 * 8 * unit;
        let home = format!("osm/relation/{}", b + 1);
        writeln!(streets, "N\t{x}\t0").unwrap();
        if b > 0 {
            writeln!(edges, "E\t{}\t{b}", b - 1).unwrap();
        }
        writeln!(anchors, "A\t{home}\t{b}").unwrap();
        for h in [2 * b, 2 * b + 1] {
            let job = |k| 1 + (3 * h + k) % JOBS;
            writeln!(
                plan,
                "H\t{h}\t{home}\t{x}\t{}\t4\tosm/way/{}\tosm/way/{}",
                -12 * unit,
                job(0),
                job(1)
            )
            .unwrap();
        }
    }
    for j in 0..JOBS {
        let node = BLOCKS + j;
        let x = j as i32 * 20 * unit;
        let work = format!("osm/way/{}", j + 1);
        writeln!(streets, "N\t{x}\t{}", 600 * unit).unwrap();
        let previous = if j == 0 { 0 } else { node - 1 };
        writeln!(edges, "E\t{previous}\t{node}").unwrap();
        writeln!(anchors, "A\t{work}\t{node}").unwrap();
        writeln!(plan, "W\t{work}\t{x}\t{}\t{}", 612 * unit, 4 + j % 3).unwrap();
    }
    streets.push_str(&edges);
    streets.push_str(&anchors);
    (plan, streets)
}

// In this artificial timetable a household pass changes one admission.
pub const BUYER: usize = 99;

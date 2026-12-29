//! A fictional two-person unit. One metre cells, a central hall, door openings,
//! cabinets and a table. Integer octile A* never clips the corners of obstacles.
use super::{Activity, Counts, Mind, Stage};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
type CellPair = [u8; 2];
type PairKey = (CellPair, CellPair, usize);
/// Derived paths for this single immutable floor. Never part of gameplay state.
/// A populated cache and a cold cache must produce identical trajectories.
#[derive(Default)]
pub struct IndoorCache {
    solo: BTreeMap<CellPair, Vec<u8>>,
    pair: BTreeMap<PairKey, Vec<CellPair>>,
    hits: usize,
    off: bool,
}
impl IndoorCache {
    pub(crate) fn disabled() -> Self {
        Self {
            off: true,
            ..Self::default()
        }
    }
    pub fn hits(&self) -> usize {
        self.hits
    }
    pub fn entries(&self) -> usize {
        self.solo.len() + self.pair.len()
    }
    fn single(&mut self, a: u8, b: u8) -> Vec<u8> {
        if let Some(p) = self.solo.get(&[a, b]) {
            self.hits = self.hits.saturating_add(1);
            return p.clone();
        }
        let p = route(a, b, OFF).unwrap_or_default();
        if !self.off && self.solo.len() < 1024 {
            self.solo.insert([a, b], p.clone());
        }
        p
    }
    fn joint(&mut self, a: CellPair, b: CellPair, k: usize) -> Option<Vec<CellPair>> {
        if let Some(p) = self.pair.get(&(a, b, k)) {
            self.hits = self.hits.saturating_add(1);
            return Some(p.clone());
        }
        let p = coordinated(a, b, k)?;
        if !self.off && self.pair.len() < 1024 {
            self.pair.insert((a, b, k), p.clone());
        }
        Some(p)
    }
}

const W: u8 = 13;
const ROOM: [&[u8; W as usize]; 10] = [
    b"#############",
    b"#...#..#....#",
    b"#...#..#....#",
    b"##.##..##..##",
    b"#...........#",
    b"#..#..#..#..#",
    b"#..#..#..#..#",
    b"#...........#",
    b"#..##...##..#",
    b"#############",
];
const SIZE: usize = 130;
const OFF: u8 = u8::MAX;

pub(super) fn open(i: u8) -> bool {
    (i as usize) < SIZE && ROOM[(i / W) as usize][(i % W) as usize] == b'.'
}

fn metric(a: u8, b: u8) -> u32 {
    let x = u32::from((a % W).abs_diff(b % W));
    let y = u32::from((a / W).abs_diff(b / W));
    x.min(y) * 1414 + x.abs_diff(y) * 1000
}

fn options(i: u8, blocked: u8) -> impl Iterator<Item = u8> {
    let valid = move |p| open(p) && p != blocked;
    [
        i - 1,
        i + 1,
        i - W,
        i + W,
        i - W - 1,
        i - W + 1,
        i + W - 1,
        i + W + 1,
    ]
    .into_iter()
    .filter(move |&p| valid(p) && valid(i / W * W + p % W) && valid(p / W * W + i % W))
}

// Paths are small stacks in reverse order. Transient planning data never enters a save.
fn route(start: u8, end: u8, blocked: u8) -> Option<Vec<u8>> {
    if !open(start) || !open(end) || blocked == end {
        return None;
    }
    let mut best = [u32::MAX; SIZE];
    let mut prev = [OFF; SIZE];
    let mut heap = BinaryHeap::new();
    best[start as usize] = 0;
    heap.push(Reverse((0, 0, start)));
    while let Some(Reverse((_, d, i))) = heap.pop() {
        if d != best[i as usize] {
            continue;
        }
        if i == end {
            let mut p = end;
            let mut out = Vec::with_capacity(16);
            while p != start {
                out.push(p);
                p = prev[p as usize];
            }
            return Some(out);
        }
        for j in options(i, blocked) {
            let cost = d + metric(i, j);
            if cost < best[j as usize] {
                best[j as usize] = cost;
                prev[j as usize] = i;
                heap.push(Reverse((cost + metric(j, end), cost, j)));
            }
        }
    }
    None
}

// Minimum squared separation over both linear steps. Compare the rational value
// with one square metre without floating point. Includes head-on swaps and X crossings.
fn too_close(at: [u8; 2], next: [u8; 2]) -> bool {
    let delta = |p: [u8; 2]| {
        [
            i32::from(p[0] % W) - i32::from(p[1] % W),
            i32::from(p[0] / W) - i32::from(p[1] / W),
        ]
    };
    let [x, y] = delta(at);
    let [u, v] = delta(next);
    let (a, b) = (u - x, v - y);
    let vv = a * a + b * b;
    if vv == 0 {
        return x * x + y * y < 1;
    }
    let t = (-(x * a + y * b)).clamp(0, vv);
    (vv * x + t * a).pow(2) + (vv * y + t * b).pow(2) < vv * vv
}

// Reroute only the conflicting pair. Planning both states resolves cases where
// each person's destination is currently occupied by the other. One moves at a
// time on the detour. A resident already using an object stays in place.
fn coordinated(start: [u8; 2], end: [u8; 2], first: usize) -> Option<Vec<[u8; 2]>> {
    if start[0] == start[1] || end[0] == end[1] {
        return None;
    }
    let mut states = BTreeMap::new();
    let mut frontier = BinaryHeap::new();
    let distance = |a: [u8; 2]| metric(a[0], end[0]) + metric(a[1], end[1]);
    states.insert(start, (0, start));
    frontier.push(Reverse((distance(start), 0, start)));
    while let Some(Reverse((_, cost, p))) = frontier.pop() {
        if states[&p].0 != cost {
            continue;
        }
        if p == end {
            let mut path = vec![];
            let mut x = p;
            while x != start {
                path.push(x);
                x = states[&x].1;
            }
            path.reverse();
            return Some(path);
        }
        for k in [first, 1 - first] {
            if start[k] == end[k] {
                continue;
            }
            for v in options(p[k], p[1 - k]) {
                let mut next = p;
                next[k] = v;
                if too_close(p, next) {
                    continue;
                }
                let d = cost + metric(p[k], v);
                if states.get(&next).is_none_or(|s| s.0 > d) {
                    states.insert(next, (d, p));
                    frontier.push(Reverse((d + distance(next), d, next)));
                }
            }
        }
    }
    None
}

fn walk(
    mut at: [u8; 2],
    goal: [u8; 2],
    present: [bool; 2],
    first: usize,
    avoid: bool,
    c: &mut Counts,
    cache: &mut IndoorCache,
) -> [u8; 2] {
    if at == goal {
        return at;
    }
    let mut plans: [Vec<u8>; 2] = std::array::from_fn(|k| {
        if at[k] == goal[k] {
            return vec![];
        }
        c.paths += 1;
        cache.single(at[k], goal[k])
    });
    for turn in 0..60 {
        if at == goal {
            break;
        }
        let next = std::array::from_fn(|k| plans[k].last().copied().unwrap_or(at[k]));
        if present == [true, true] && too_close(at, next) {
            c.conflicts += 1;
            if avoid {
                c.replans += 1;
                if let Some(path) = cache.joint(at, goal, first) {
                    for step in path.into_iter().take(60 - turn) {
                        assert!(!too_close(at, step));
                        at = step;
                        c.steps += 1;
                    }
                }
                break;
            } else {
                c.encroachments += 1;
            }
        }
        if next == at {
            break;
        }
        for k in 0..2 {
            if next[k] != at[k] {
                assert_eq!(plans[k].pop(), Some(next[k]));
                c.steps += 1;
            }
        }
        at = next;
    }
    if at != goal {
        c.unresolved += 1;
    }
    at
}

pub(super) fn move_together(
    pair: &mut [Mind],
    first: usize,
    stage: Stage,
    c: &mut Counts,
    cache: &mut IndoorCache,
) {
    let at = [pair[0].position, pair[1].position];
    let present = std::array::from_fn(|k| pair[k].activity != Activity::Finished);
    let goal = std::array::from_fn(|k| {
        if present[k] {
            pair[k].activity.target(k)
        } else {
            at[k]
        }
    });
    let moved = walk(at, goal, present, first, stage >= Stage::Avoid, c, cache);
    for (k, p) in pair.iter_mut().enumerate() {
        p.position = moved[k];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routine::{BEDS, EXIT, SEATS, SHOWER, STOVE};
    #[test]
    fn every_station_reachable_and_every_cost_matches_independent_relaxation() {
        let goals = [
            SHOWER, STOVE, BEDS[0], BEDS[1], SEATS[0], SEATS[1], EXIT[0], EXIT[1],
        ];
        for &a in &goals {
            assert!(open(a));
            let mut dist = [u32::MAX / 2; SIZE];
            dist[a as usize] = 0;
            for _ in 0..SIZE {
                let old = dist;
                for i in (0..SIZE as u8).filter(|&p| open(p)) {
                    for j in (0..SIZE as u8).filter(|&p| open(p)) {
                        let x = (i % W).abs_diff(j % W);
                        let y = (i / W).abs_diff(j / W);
                        if x.max(y) != 1 || !open(i / W * W + j % W) || !open(j / W * W + i % W) {
                            continue;
                        }
                        let candidate = old[i as usize] + if x + y == 2 { 1414 } else { 1000 };
                        dist[j as usize] = dist[j as usize].min(candidate);
                    }
                }
                if old == dist {
                    break;
                }
            }
            for &b in &goals {
                let path = route(a, b, OFF).unwrap();
                let mut p = a;
                let mut d = 0;
                for q in path.into_iter().rev() {
                    assert!(options(p, OFF).any(|v| v == q));
                    d += metric(p, q);
                    p = q;
                }
                assert_eq!((p, d), (b, dist[b as usize]));
            }
        }
        assert!(route(0, SHOWER, OFF).is_none());
        assert!(route(BEDS[0], SHOWER, SHOWER).is_none());
    }
    #[test]
    fn same_cell_swap_crossing_and_parallel_paths() {
        assert!(too_close([53, 55], [54, 54]));
        assert!(too_close([53, 54], [54, 53]));
        assert!(too_close([53, 54], [67, 66]));
        assert!(!too_close([53, 54], [66, 67]));
        let mut c = Counts::default();
        let p = walk(
            [53, 55],
            [55, 53],
            [true, true],
            0,
            true,
            &mut c,
            &mut IndoorCache::default(),
        );
        assert_eq!(p, [55, 53]);
        assert!(c.conflicts > 0 && c.replans > 0);
        assert_eq!(c.encroachments, 0);
    }
}

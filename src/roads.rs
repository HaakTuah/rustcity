//! A* over a local, undirected street network. Points and lengths use 100 µm units.
//! Only explicit edges connect nodes. Coordinates alone never establish connectivity.
use crate::mapped::{canonical, source_id};
use crate::{Place, PER_METRE};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

pub const GRAPH_LIMIT: usize = 2 * 1024 * 1024;
const MAX_NODES: usize = 20_000;
const MAX_EDGES: usize = 40_000;
const MAX_ANCHORS: usize = 2_000;
const BOUND: u32 = 1_000_000_000;
const INVALID: &str = "Invalid street graph. Regenerate the local street data.";
type Point = [i32; 2];

pub struct Graph {
    world: &'static str,
    nodes: Vec<Point>,
    edges: Vec<Vec<(usize, u64)>>,
    anchors: BTreeMap<String, usize>,
    // Per-search scratch buffers, reused when planning a whole population.
    costs: Vec<u64>,
    parent: Vec<usize>,
    queue: BinaryHeap<Reverse<(u64, u64, usize)>>,
}

// Coordinates lie in ±1e9, so the sum of squares is at most 8e18.
// Rounding up preserves the triangle inequality for each integer edge cost.
pub(crate) fn segment_100um(a: Point, b: Point) -> u64 {
    let x = u64::from(a[0].abs_diff(b[0]));
    let z = u64::from(a[1].abs_diff(b[1]));
    let squared = x * x + z * z;
    let root = squared.isqrt();
    root + u64::from(root * root != squared)
}

impl Graph {
    /// Parse a bounded TSV. Nodes precede edges, then building anchors.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > GRAPH_LIMIT || !text.is_ascii() {
            return Err(INVALID.into());
        }
        let mut rows = text.lines();
        let world = match rows.next() {
            Some("rustcity-streets\t1\tRustCity") => "RustCity",
            Some("rustcity-streets\t1\tLongyearCity") => "LongyearCity",
            _ => return Err("Unknown street graph world or version.".into()),
        };
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut anchors = BTreeMap::new();
        let mut count = 0;
        for row in rows {
            if row.len() > 64 {
                return Err(INVALID.into());
            }
            let mut fields = row.split('\t');
            let kind = fields.next().ok_or(INVALID)?;
            let a = fields.next().ok_or(INVALID)?;
            let b = fields.next().ok_or(INVALID)?;
            if fields.next().is_some() {
                return Err(INVALID.into());
            }
            let index = |s| {
                canonical::<usize>(s)
                    .filter(|&i| i < nodes.len())
                    .ok_or(INVALID)
            };
            match kind {
                "N" if count == 0 && nodes.len() < MAX_NODES => {
                    let coord = |s| {
                        canonical::<i32>(s)
                            .filter(|n| n.unsigned_abs() <= BOUND)
                            .ok_or(INVALID)
                    };
                    nodes.push([coord(a)?, coord(b)?]);
                    edges.push(Vec::new());
                }
                "E" if anchors.is_empty() && count < MAX_EDGES => {
                    let (i, j) = (index(a)?, index(b)?);
                    let length = segment_100um(nodes[i], nodes[j]);
                    if length == 0 {
                        return Err("Street edge has zero length.".into());
                    }
                    edges[i].push((j, length));
                    edges[j].push((i, length));
                    count += 1;
                }
                "A" if count > 0 && anchors.len() < MAX_ANCHORS && source_id(a) => {
                    if anchors.insert(a.to_owned(), index(b)?).is_some() {
                        return Err("Duplicate street anchor.".into());
                    }
                }
                _ => return Err(INVALID.into()),
            }
        }
        if count == 0 {
            return Err(INVALID.into());
        }
        for adjacent in &mut edges {
            adjacent.sort_unstable();
            if adjacent.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                return Err("Duplicate street edge.".into());
            }
        }
        Ok(Self {
            world,
            costs: vec![u64::MAX; nodes.len()],
            parent: vec![0; nodes.len()],
            nodes,
            edges,
            anchors,
            queue: BinaryHeap::new(),
        })
    }

    pub fn world(&self) -> &str {
        self.world
    }

    pub fn point(&self, index: usize) -> Option<[i32; 2]> {
        self.nodes.get(index).copied()
    }

    /// The importer checks the approach against water. Do not snap missing anchors here.
    pub fn anchor(&self, place: &Place) -> Result<(usize, u64), String> {
        let &node = self
            .anchors
            .get(&place.id)
            .ok_or("Building has no street access.")?;
        let point = [place.east_100um, place.south_100um];
        if point.iter().any(|n| n.unsigned_abs() > BOUND) {
            return Err("Building coordinate outside street bounds.".into());
        }
        let length = segment_100um(point, self.nodes[node]);
        if length > 90 * PER_METRE as u64 {
            return Err("Street connector exceeds 90 m.".into());
        }
        Ok((node, length))
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Each undirected segment once, in node-index order. Costs use 100 µm units.
    pub fn segments(&self) -> impl Iterator<Item = (usize, usize, u64)> + '_ {
        self.edges.iter().enumerate().flat_map(|(a, row)| {
            row.iter()
                .filter(move |(b, _)| a < *b)
                .map(move |&(b, cost)| (a, b, cost))
        })
    }

    /// Return the street distance and inclusive node sequence, excluding building connectors.
    pub fn route(&mut self, start: usize, end: usize) -> Result<(u64, Vec<usize>), String> {
        self.route_avoiding(start, end, None)
    }

    /// Avoid one undirected segment for this search only. No existing trip
    /// or graph topology changes. A disconnected goal produces an error.
    pub fn route_avoiding(
        &mut self,
        start: usize,
        end: usize,
        blocked: Option<(usize, usize)>,
    ) -> Result<(u64, Vec<usize>), String> {
        if let Some((a, b)) = blocked {
            if self
                .edges
                .get(a)
                .is_none_or(|row| !row.iter().any(|&(j, _)| j == b))
            {
                return Err("Unknown street segment.".into());
            }
        }
        if start >= self.nodes.len() || end >= self.nodes.len() {
            return Err("Unknown street node.".into());
        }
        self.costs.fill(u64::MAX);
        self.costs[start] = 0;
        self.queue.clear();
        self.queue.push(Reverse((0, 0, start)));
        while let Some(Reverse((_, cost, node))) = self.queue.pop() {
            if cost != self.costs[node] {
                continue;
            }
            if node == end {
                let mut path = vec![node];
                let mut cursor = node;
                while cursor != start {
                    cursor = self.parent[cursor];
                    path.push(cursor);
                }
                path.reverse();
                return Ok((cost, path));
            }
            for &(next, length) in &self.edges[node] {
                if blocked == Some((node, next)) || blocked == Some((next, node)) {
                    continue;
                }
                // A shortest path uses fewer than MAX_NODES edges of <3e9 units each.
                let candidate = cost + length;
                if candidate < self.costs[next] {
                    self.costs[next] = candidate;
                    self.parent[next] = node;
                    let estimate = segment_100um(self.nodes[next], self.nodes[end]);
                    self.queue
                        .push(Reverse((candidate + estimate, candidate, next)));
                }
            }
        }
        Err("No connected street route between these buildings.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRAPH: &str = "rustcity-streets\t1\tRustCity\n\
        N\t0\t0\nN\t3\t4\nN\t6\t0\nN\t3\t-4\nN\t6\t1\nN\t7\t1\n\
        E\t0\t3\nE\t0\t1\nE\t3\t2\nE\t2\t1\nE\t1\t3\nE\t4\t5\n\
        A\tosm/way/1\t0\nA\tosm/relation/1\t4\n";

    // Independent O(V²) Dijkstra for all destinations, including the disconnected component.
    fn dijkstra(g: &Graph, start: usize) -> Vec<u64> {
        let mut used = vec![false; g.nodes.len()];
        let mut best = vec![u64::MAX; g.nodes.len()];
        best[start] = 0;
        while let Some(i) = (0..best.len())
            .filter(|&i| !used[i] && best[i] != u64::MAX)
            .min_by_key(|&i| best[i])
        {
            used[i] = true;
            for &(j, d) in &g.edges[i] {
                best[j] = best[j].min(best[i] + d);
            }
        }
        best
    }

    #[test]
    fn searches_reuse_scratch_and_match_dijkstra() {
        let mut g = Graph::parse(GRAPH).unwrap();
        assert_eq!(g.world(), "RustCity");
        assert_eq!(g.point(3), Some([3, -4]));
        assert_eq!(g.point(6), None);
        for start in 0..g.nodes.len() {
            for (end, expected) in dijkstra(&g, start).into_iter().enumerate() {
                if expected == u64::MAX {
                    assert!(g.route(start, end).is_err());
                    continue;
                }
                let (cost, path) = g.route(start, end).unwrap();
                assert_eq!(cost, expected);
                assert_eq!(path.first(), Some(&start));
                assert_eq!(path.last(), Some(&end));
                let walked: u64 = path
                    .windows(2)
                    .map(|p| g.edges[p[0]].iter().find(|(i, _)| *i == p[1]).unwrap().1)
                    .sum();
                assert_eq!(cost, walked);
            }
        }
        assert_eq!(g.route(0, 2).unwrap(), (10, vec![0, 1, 2]));
        assert!(g.route(2, 4).is_err());
        assert!(g.route(0, usize::MAX).is_err());
    }

    #[test]
    fn closures_are_bidirectional_checked_and_reversible() {
        let mut g = Graph::parse(GRAPH).unwrap();
        assert_eq!(g.node_count(), 6);
        let segments: Vec<_> = g.segments().collect();
        assert_eq!(segments.len(), 6);
        assert!(segments.iter().all(|(a, b, _)| a < b));
        for edge in [(0, 1), (1, 0)] {
            assert_eq!(
                g.route_avoiding(0, 2, Some(edge)).unwrap(),
                (10, vec![0, 3, 2])
            );
            assert_eq!(
                g.route_avoiding(2, 0, Some(edge)).unwrap(),
                (10, vec![2, 3, 0])
            );
        }
        assert!(g.route_avoiding(4, 5, Some((4, 5))).is_err());
        for edge in [(0, 2), (4, 4), (6, 0), (0, usize::MAX)] {
            assert!(g.route_avoiding(0, 2, Some(edge)).is_err());
        }
        assert_eq!(g.route(0, 2).unwrap(), (10, vec![0, 1, 2]));
        assert_eq!(g.route(4, 5).unwrap(), (1, vec![4, 5]));
    }

    #[test]
    fn anchors_are_explicit_and_bounded() {
        let g = Graph::parse(GRAPH).unwrap();
        let mut p = Place {
            id: "osm/way/1".into(),
            east_100um: 0,
            south_100um: 0,
            capacity: 2,
            uncertainty_m: None,
        };
        assert_eq!(g.anchor(&p), Ok((0, 0)));
        p.east_100um = 900_000;
        assert_eq!(g.anchor(&p), Ok((0, 900_000)));
        p.south_100um = 1;
        assert!(g.anchor(&p).is_err());
        p.id = "osm/relation/1".into();
        assert_eq!(g.anchor(&p), Ok((4, 899_994)));
        p.id = "osm/way/2".into();
        assert!(g.anchor(&p).is_err());
        assert_eq!(segment_100um([0, 0], [1, 1]), 2);
        assert_eq!(
            segment_100um([-1_000_000_000; 2], [1_000_000_000; 2]),
            2_828_427_125
        );
    }

    #[test]
    fn rejects_invalid_graphs() {
        for bad in [
            GRAPH.replace("RustCity", "Other"),
            GRAPH.replace("N\t3\t4", "N\t0\t0"),
            GRAPH.replace("N\t3\t4", "N\t3\t4\t5"),
            GRAPH.replace("N\t3\t4", "N\t-1000000001\t0"),
            GRAPH.replace("E\t0\t3", "E\t3\t3"),
            GRAPH.replace("E\t0\t3", "E\t2\t3"),
            GRAPH.replace("E\t0\t3", "E\t0\t6"),
            GRAPH.replace("osm/way/1", "osm/way/01"),
            GRAPH.replace("osm/relation/1", "osm/way/1"),
            GRAPH.replace("osm/relation/1\t4", "osm/relation/1\t6"),
            format!("{GRAPH}E\t0\t2\n"),
            "x".repeat(GRAPH_LIMIT + 1),
        ] {
            assert!(Graph::parse(&bad).is_err());
        }
    }
}

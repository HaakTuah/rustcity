//! The static scene and graph belong to one local coordinate frame.
//! Houses and jobs are read only from the current game at the time of a hit.
pub(super) use super::profile::Check;
use super::{
    Roof,
    profile::{BAD_DATA, BAD_JOIN, Header, Settings},
};
use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use rustcity::{Place, RoadTrip, World, roads::Graph};

type Segment = [[i32; 2]; 2];

pub(super) struct Site {
    pub origin: Vec3,
    pub peak: Vec3,
    pub radius: f32,
    pub tag: String,
    location: [i32; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Flags(u8);

impl Flags {
    pub fn bridge(self) -> bool {
        self.0 & 1 != 0
    }
    pub fn caution(self) -> bool {
        self.0 & 2 != 0
    }
}

#[derive(Default)]
pub(super) struct Catalog {
    pub settings: Option<Settings>,
    pub credits: String,
    pub sites: HashMap<String, Site>,
    pub routes: Vec<Flags>,
    streets: HashMap<Segment, Flags>,
}

fn coordinate(raw: &str, extent: f32) -> Check<f64> {
    raw.parse::<f64>()
        .ok()
        .filter(|n| n.abs() <= f64::from(extent))
        .ok_or(BAD_DATA)
}

fn fixed(value: f64) -> Check<i32> {
    let point = value * f64::from(rustcity::PER_METRE);
    let exact = point.round();
    // Avoid letting conversion to a render float change which site matches.
    if (point - exact).abs() > 0.000001 {
        return Err(BAD_DATA);
    }
    Ok(exact as i32)
}

fn street(raw: &str, extent: f32) -> Check<i32> {
    raw.parse::<i32>()
        .ok()
        .filter(|n| {
            f64::from(n.unsigned_abs()) <= f64::from(extent) * f64::from(rustcity::PER_METRE)
                && n.to_string() == raw
        })
        .ok_or(BAD_DATA)
}

fn segment(a: [i32; 2], b: [i32; 2]) -> Segment {
    [a.min(b), a.max(b)]
}

impl Catalog {
    pub fn read(text: &str, streets: &str, world: &World) -> Check<Self> {
        if text.len() > 512 * 1024 {
            return Err(BAD_DATA);
        }
        let mut lines = text.lines();
        let city = world.map.mapped_name().ok_or(BAD_JOIN)?;
        let header = Header::read(lines.next().ok_or(BAD_DATA)?, city)?;
        let mut result = Self {
            settings: Some(header.settings),
            credits: header.credits.into(),
            ..default()
        };
        for line in lines {
            result.record(line, header.settings.extent)?;
        }
        if result.sites.len() != header.sites || result.streets.len() != header.edges {
            return Err(BAD_DATA);
        }
        let limits = header.settings;
        if result.sites.values().any(|site| {
            site.origin.xz().abs().max_element() > limits.radius
                || site.origin.y.abs() > limits.ceiling
        }) {
            return Err(BAD_DATA);
        }
        let graph = Graph::parse(streets).map_err(|_| BAD_JOIN)?;
        if graph.world() != city || graph.node_count() != header.nodes {
            return Err(BAD_JOIN);
        }
        result.check_edges(&graph, limits.extent)?;
        result.join(&graph, world, limits.radius)?;
        Ok(result)
    }

    fn record(&mut self, line: &str, extent: f32) -> Check<()> {
        if line.len() > 160 {
            return Err(BAD_DATA);
        }
        let row: Vec<_> = line.split('\t').collect();
        match row.as_slice() {
            ["B", key, tag, x, y, z] => {
                if !rustcity::source_id(key)
                    || !(1..=48).contains(&tag.len())
                    || !tag.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
                {
                    return Err(BAD_DATA);
                }
                let (east, south) = (coordinate(x, extent)?, coordinate(z, extent)?);
                let origin = Vec3::new(east as f32, coordinate(y, extent)? as f32, south as f32);
                let site = Site {
                    origin,
                    peak: origin,
                    radius: 0.,
                    tag: (*tag).into(),
                    location: [fixed(east)?, fixed(south)?],
                };
                if self.sites.insert((*key).into(), site).is_some() {
                    return Err(BAD_DATA);
                }
            }
            ["E", x, z, u, v, tag] => {
                let edge = [
                    [street(x, extent)?, street(z, extent)?],
                    [street(u, extent)?, street(v, extent)?],
                ];
                let mask = tag
                    .parse::<u8>()
                    .ok()
                    .filter(|m| *m <= 3 && tag.len() == 1)
                    .ok_or(BAD_DATA)?;
                if edge[0] >= edge[1] || self.streets.insert(edge, Flags(mask)).is_some() {
                    return Err(BAD_DATA);
                }
            }
            _ => return Err(BAD_DATA),
        }
        Ok(())
    }

    /// Even an edge that nobody commutes on must match the supplied graph.
    fn check_edges(&self, graph: &Graph, extent: f32) -> Check<()> {
        for index in 0..graph.node_count() {
            if metres(graph.point(index).ok_or(BAD_JOIN)?)
                .abs()
                .max_element()
                > extent
            {
                return Err(BAD_JOIN);
            }
        }
        let mut seen = HashSet::<Segment>::default();
        for (a, b, _) in graph.segments() {
            let edge = segment(
                graph.point(a).ok_or(BAD_JOIN)?,
                graph.point(b).ok_or(BAD_JOIN)?,
            );
            if !self.streets.contains_key(&edge) || !seen.insert(edge) {
                return Err(BAD_JOIN);
            }
        }
        if seen.len() != self.streets.len() {
            return Err(BAD_JOIN);
        }
        Ok(())
    }

    fn access(&self, place: &Place, graph: &Graph) -> Check<Segment> {
        let site = self.sites.get(&place.id).ok_or(BAD_JOIN)?;
        if site.location != [place.east_100um, place.south_100um] {
            return Err(BAD_JOIN);
        }
        let (id, _) = graph.anchor(place).map_err(|_| BAD_JOIN)?;
        Ok([site.location, graph.point(id).ok_or(BAD_JOIN)?])
    }

    fn join(&mut self, graph: &Graph, world: &World, radius: f32) -> Check<()> {
        let homes = world
            .households
            .iter()
            .map(|h| self.access(&h.home, graph))
            .collect::<Check<Vec<_>>>()?;
        let work = world
            .workplaces
            .iter()
            .map(|p| self.access(p, graph))
            .collect::<Check<Vec<_>>>()?;
        for (id, person) in world.residents.iter().enumerate() {
            let trip = world.road_trip(id).ok_or(BAD_JOIN)?;
            let [job, exit] = *work.get(person.job).ok_or(BAD_JOIN)?;
            let home = homes.get(person.household).ok_or(BAD_JOIN)?;
            if !trip.points.starts_with(home)
                || !trip.points.ends_with(&[exit, job])
                || trip
                    .points
                    .iter()
                    .any(|&p| metres(p).abs().max_element() > radius)
            {
                return Err(BAD_JOIN);
            }
            let mut mask = 0;
            for i in 0..trip.points.len() - 1 {
                mask |= self.segment(trip, i)?.0;
            }
            self.routes.push(Flags(mask));
        }
        Ok(())
    }

    /// The two access segments are explicitly not streets. They have no OSM tags.
    pub fn segment(&self, route: &RoadTrip, i: usize) -> Check<Flags> {
        if i == 0 || i + 2 == route.points.len() {
            return Ok(Flags(0));
        }
        self.streets
            .get(&segment(route.points[i], route.points[i + 1]))
            .copied()
            .ok_or(BAD_JOIN)
    }

    /// Draw one uninterrupted bridge as a single crossing. A cyclist who
    /// dismounts for steps does not remount between the two flights.
    pub fn passage(&self, road: &RoadTrip, distance: u64) -> Check<Flags> {
        let edges = road.points.len().saturating_sub(1);
        let i = road
            .measured_points()
            .skip(1)
            .position(|(_, end)| end >= distance)
            .ok_or(BAD_JOIN)?;
        let mut flags = self.segment(road, i)?;
        if flags.bridge() && !flags.caution() {
            for j in (0..i).rev() {
                let next = self.segment(road, j)?;
                if !next.bridge() {
                    break;
                }
                flags.0 |= next.0;
            }
            for j in i + 1..edges {
                let next = self.segment(road, j)?;
                if !next.bridge() {
                    break;
                }
                flags.0 |= next.0;
            }
        }
        Ok(flags)
    }

    pub fn roof(&self, key: &str, w: &World, generation: u64) -> Option<Roof> {
        let site = self.sites.get(key)?;
        let homes = w
            .households
            .iter()
            .enumerate()
            .filter_map(|(i, h)| (h.home.id == key).then_some(i))
            .collect();
        let job = w.workplaces.iter().position(|p| p.id == key);
        Some(Roof {
            key: key.into(),
            homes,
            job,
            generation,
            tag: site.tag.clone(),
        })
    }
}

pub(super) fn metres([east, south]: [i32; 2]) -> Vec2 {
    Vec2::new(east as f32, south as f32) / rustcity::PER_METRE as f32
}

#[cfg(test)]
pub(super) fn test_crossing() -> (Catalog, RoadTrip) {
    let mut catalog = Catalog::default();
    // Two access links flank a bridge, a street, a second bridge and a
    // separate bike restriction. The step is on one edge of the first bridge.
    for (i, mask) in [1, 3, 1, 0, 1, 2].into_iter().enumerate() {
        let (a, b) = ((i + 1) * 10000, (i + 2) * 10000);
        catalog
            .record(&format!("E\t{a}\t0\t{b}\t0\t{mask}"), 20.)
            .unwrap();
    }
    let road = RoadTrip {
        points: (0..=8).map(|i| [i * 10000, 0]).collect(),
        distance_100um: 80000,
        street_100um: 60000,
    };
    (catalog, road)
}

#[test]
fn a_dismount_covers_one_whole_crossing_but_not_its_neighbours() {
    let (mut catalog, mut road) = test_crossing();
    let mut expected = [0, 3, 3, 3, 0, 1, 2, 0];
    for _ in 0..2 {
        for (i, want) in expected.into_iter().enumerate() {
            for d in [1, 5000, 10000] {
                assert_eq!(
                    catalog.passage(&road, 10000 * i as u64 + d).unwrap().0,
                    want
                );
            }
        }
        assert_eq!(catalog.passage(&road, 0).unwrap().0, 0);
        assert!(catalog.passage(&road, 80001).is_err());
        road.points.reverse();
        expected.reverse();
    }
    catalog.streets.remove(&[[20000, 0], [30000, 0]]);
    assert!(catalog.passage(&road, 15000).is_err());
}

//! A street plan is fixed for a new game. Its distances, including the access
//! legs, feed the same outbound, admission, payroll and inbound steps as before.
use crate::{
    roads::{segment_100um, Graph},
    Game, Phase, Place, World, PER_METRE,
};
use std::sync::Arc;

const MAX_POINTS: usize = 500_000;
const STEP: u64 = 500 * PER_METRE as u64;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoadTrip {
    /// In travel order, from the home through street nodes to the job.
    pub points: Vec<[i32; 2]>,
    pub distance_100um: u64,
    pub street_100um: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct StreetPlan {
    // The frozen inputs allow identical route reconstruction without the GIS files.
    pub(crate) graph: String,
    pub(crate) roles: String,
    trips: Vec<RoadTrip>,
}

fn xy(p: &Place) -> [i32; 2] {
    [p.east_100um, p.south_100um]
}

impl RoadTrip {
    fn build(graph: &mut Graph, home: &Place, work: &Place) -> Result<Self, String> {
        let (a, access) = graph.anchor(home)?;
        let (b, exit) = graph.anchor(work)?;
        let (street, path) = graph.route(a, b)?;
        let distance = access + street + exit;
        if distance > 8 * STEP {
            return Err("Street route exceeds the 4 km shift limit. Reassign the job.".into());
        }
        let mut points = Vec::with_capacity(path.len() + 2);
        points.push(xy(home));
        for index in path {
            points.push(graph.point(index).ok_or("Invalid street node.")?);
        }
        points.push(xy(work));
        Ok(Self {
            points,
            distance_100um: distance,
            street_100um: street,
        })
    }

    pub fn walk_ticks(&self) -> u8 {
        self.distance_100um.div_ceil(STEP).max(1) as u8
    }

    /// Travel order, with cumulative distances including both access links.
    /// Use this sequence when drawing between simulation boundaries.
    pub fn measured_points(&self) -> impl Iterator<Item = ([i32; 2], u64)> + '_ {
        let mut d = 0;
        self.points
            .iter()
            .copied()
            .enumerate()
            .map(move |(i, point)| {
                if i > 0 {
                    d += segment_100um(self.points[i - 1], point);
                }
                (point, d)
            })
    }

    /// East/south position at a measured distance from home. Reject offsets
    /// beyond the job. Multiply before dividing to match integer tick positions.
    pub fn point_at_100um(&self, mut offset: u64) -> Option<[i32; 2]> {
        if offset > self.distance_100um {
            return None;
        }
        for segment in self.points.windows(2) {
            let (a, b) = (segment[0], segment[1]);
            let len = segment_100um(a, b);
            if len > 0 && offset <= len {
                return Some(std::array::from_fn(|i| {
                    let delta = i64::from(b[i]) - i64::from(a[i]);
                    a[i] + (delta * offset as i64 / len as i64) as i32
                }));
            }
            offset = offset.checked_sub(len)?;
        }
        self.points.last().copied().filter(|_| offset == 0)
    }
}

impl Game {
    /// Compile paths from a local, matching graph before starting the clock.
    /// Any bad route rejects the whole plan. Never substitute grid distance.
    pub fn routed(plan: &str, streets: &str, seed: u64) -> Result<Self, String> {
        let game = Self::mapped(plan, seed)?;
        let mut graph = Graph::parse(streets)?;
        let w = game.world();
        if w.map.mapped_name() != Some(graph.world()) {
            return Err("Street graph and plan belong to different worlds.".into());
        }
        let mut trips = Vec::with_capacity(w.residents.len());
        let mut points = 0;
        for (id, r) in w.residents.iter().enumerate() {
            let home = &w.households[r.household].home;
            let work = &w.workplaces[r.job];
            let trip = RoadTrip::build(&mut graph, home, work)
                .map_err(|e| format!("Resident {id} cannot commute. {e}"))?;
            points += trip.points.len();
            if points > MAX_POINTS {
                return Err("Street routes exceed the point budget.".into());
            }
            trips.push(trip);
        }
        let bound = Arc::new(StreetPlan {
            graph: streets.to_owned(),
            roles: w.plan().ok_or("Missing mapped roles.")?,
            trips,
        });
        game.bind_routes(bound)
    }

    /// A comparison can share immutable A* paths. Recreate every changeable
    /// value from the original roles and seed, including both external accounts.
    pub(crate) fn restart_routed(&self) -> Result<Self, String> {
        let w = self.world();
        let bound = w.streets.as_ref().ok_or("Missing street plan.")?;
        Self::mapped(&bound.roles, w.seed)?.bind_routes(Arc::clone(bound))
    }

    fn bind_routes(mut self, bound: Arc<StreetPlan>) -> Result<Self, String> {
        for (r, trip) in self.world.residents.iter_mut().zip(&bound.trips) {
            r.walk_ticks = trip.walk_ticks();
        }
        self.world.streets = Some(bound);
        self.world.audit()?;
        Ok(self)
    }
}

impl World {
    pub fn road_trip(&self, id: usize) -> Option<&RoadTrip> {
        self.streets.as_ref()?.trips.get(id)
    }

    /// Current east/south position in 0.1 mm units. A bike bought during
    /// a journey only changes the next leg. The return retraces the route.
    pub fn road_position_100um(&self, id: usize) -> Option<[i32; 2]> {
        let trip = self.road_trip(id)?;
        match self.residents.get(id)?.phase {
            Phase::Home => trip.points.first().copied(),
            Phase::Working(_) => trip.points.last().copied(),
            _ => trip.point_at_100um(self.road_offset_100um(id)?),
        }
    }

    /// Distance from home along this route, including access, even on a return journey.
    pub fn road_offset_100um(&self, id: usize) -> Option<u64> {
        let trip = self.road_trip(id)?;
        let r = self.residents.get(id)?;
        match r.phase {
            Phase::Home => Some(0),
            Phase::Working(_) => Some(trip.distance_100um),
            Phase::Outbound(n) | Phase::Inbound(n) => {
                let (_, duration) = r.last_legs(self.households.get(r.household)?.bike)?;
                let from_home = match r.phase {
                    Phase::Outbound(_) => duration.checked_sub(n.into())?,
                    _ => u32::from(n),
                };
                Some(trip.distance_100um * u64::from(from_home) / u64::from(duration))
            }
        }
    }
}

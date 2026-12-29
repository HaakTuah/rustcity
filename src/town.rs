use crate::buildings::{self, Building, Use};
use crate::seed::{opening_cash, opening_payroll, sample};
use crate::*;

impl From<Building> for Place {
    fn from(b: Building) -> Self {
        Self {
            id: b.id,
            east_100um: b.x_m * PER_METRE,
            south_100um: b.y_m * PER_METRE,
            capacity: b.capacity as usize,
            uncertainty_m: Some(b.uncertainty_m),
        }
    }
}

fn example() -> Result<(Vec<Place>, Vec<Place>), String> {
    let (homes, jobs): (Vec<_>, Vec<_>) = buildings::parse(buildings::EXAMPLE)?
        .into_iter()
        .partition(|b| b.use_kind == Use::Home);
    Ok((
        homes.into_iter().map(Place::from).collect(),
        jobs.into_iter().map(Place::from).collect(),
    ))
}

fn generated(map: Map, count: usize, seed: u64) -> (Vec<Place>, Vec<Place>) {
    // Two invented layouts. No surveyed positions or real distances.
    let (width, height) = if map == Map::LongyearCity {
        (3_500, 500)
    } else {
        (1_800, 1_800)
    };
    let place = |kind: &str, id, stream, capacity| Place {
        id: format!("{kind}-{id:04}"),
        east_100um: (sample(seed, id, stream) % width) as i32 * PER_METRE,
        south_100um: (sample(seed, id, stream + 1) % height) as i32 * PER_METRE,
        capacity,
        uncertainty_m: Some(20),
    };
    let homes = (0..count).map(|id| place("home", id, 1, 2)).collect();
    let sites = count.div_ceil(5);
    let jobs = (0..sites)
        .map(|id| {
            let applicants = (2 * count - id).div_ceil(sites);
            place("work", id, 3, (applicants * 3 / 5).max(1))
        })
        .collect();
    (homes, jobs)
}

impl Game {
    pub fn town(map: Map, count: usize, seed: u64) -> Result<Self, String> {
        if !(1..=MAX_HOUSEHOLDS).contains(&count) {
            return Err(format!("Use 1 to {MAX_HOUSEHOLDS} households."));
        }
        let (homes, workplaces) = match map {
            Map::Fixture => example()?,
            Map::RustCity | Map::LongyearCity => generated(map, count, seed),
            _ => return Err("Choose a mapped plan for this world.".into()),
        };
        if homes.len() != count || homes.iter().any(|h| h.capacity < 2) || workplaces.is_empty() {
            return Err("The fixture needs two suitable homes and workplaces.".into());
        }
        let jobs = (0..count * 2).map(|id| id % workplaces.len()).collect();
        Self::assemble(map, seed, homes, workplaces, jobs)
    }

    pub(crate) fn assemble(
        map: Map,
        seed: u64,
        homes: Vec<Place>,
        workplaces: Vec<Place>,
        jobs: Vec<usize>,
    ) -> Result<Self, String> {
        let count = homes.len();
        let households: Vec<_> = homes
            .into_iter()
            .enumerate()
            .map(|(id, home)| Household {
                home,
                cash: opening_cash(seed, id),
                bike: false,
            })
            .collect();
        let mut residents = Vec::with_capacity(count * 2);
        for (id, job) in jobs.into_iter().enumerate() {
            let household = id / 2;
            let home = &households[household].home;
            let work = &workplaces[job];
            let walk_ticks = home.walk_to(work).ok_or_else(|| {
                format!("Resident {id} has a commute over four kilometres. Reassign the job.")
            })?;
            residents.push(Resident {
                household,
                job,
                walk_ticks,
                phase: Phase::Home,
                hunger: (sample(seed, id, 5) % 50) as u8,
                fatigue: (sample(seed, id, 6) % 40) as u8,
                shifts: 0,
                denials: 0,
                meals: 0,
                travel_ticks: 0,
                missed: 0,
            });
        }
        let external = External {
            payroll: opening_payroll(residents.len()),
            shop: 0,
        };
        let world = World {
            map,
            seed,
            tick: 0,
            households,
            residents,
            workplaces,
            external,
            routines: None,
            streets: None,
        };
        world.audit()?;
        Ok(Self { world, active: 0 })
    }
}

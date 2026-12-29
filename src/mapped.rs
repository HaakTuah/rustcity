//! Bounded, data-free interchange with the optional manifest adapter.
//! A world plus a full typed source ID identifies a physical place.
//! The zero-based household ID is independent of the building it occupies.
use crate::*;
use std::collections::BTreeMap;
use std::fmt::Write;

pub const PLAN_LIMIT: usize = 65_536;
pub const PER_METRE: i32 = 10_000;
const HOMES: usize = 250;
const SITES: usize = 50;
const INVALID: &str = "Invalid mapped plan. Regenerate a complete version 1 overlay.";

impl Map {
    pub fn mapped_name(self) -> Option<&'static str> {
        match self {
            Self::MappedRustCity => Some("RustCity"),
            Self::MappedLongyearCity => Some("LongyearCity"),
            _ => None,
        }
    }
}

/// Accept the same full typed key in plans, routes, saves and scene labels.
pub fn source_id(value: &str) -> bool {
    let Some(id) = value
        .strip_prefix("osm/way/")
        .or_else(|| value.strip_prefix("osm/relation/"))
    else {
        return false;
    };
    (1..=18).contains(&id.len())
        && !id.starts_with('0')
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.parse::<u64>().is_ok()
}

pub(crate) fn canonical<T: std::str::FromStr + ToString>(text: &str) -> Option<T> {
    text.parse::<T>()
        .ok()
        .filter(|value| value.to_string() == text)
}

fn point(id: &str, x: &str, z: &str, capacity: &str) -> Result<Place, String> {
    let coordinate = |s: &str| {
        canonical::<i32>(s)
            .filter(|c| (-1_000_000_000..=1_000_000_000).contains(c))
            .ok_or(INVALID)
    };
    let capacity = canonical::<usize>(capacity)
        .filter(|n| (1..=500).contains(n))
        .ok_or(INVALID)?;
    if !source_id(id) {
        return Err(INVALID.into());
    }
    Ok(Place {
        id: id.to_owned(),
        east_100um: coordinate(x)?,
        south_100um: coordinate(z)?,
        capacity,
        uncertainty_m: None,
    })
}

impl Place {
    pub(crate) fn walk_to(&self, other: &Self) -> Option<u8> {
        let distance = self.distance_100um(other);
        (distance <= 4_000 * PER_METRE as u64)
            .then(|| distance.div_ceil(500 * PER_METRE as u64).max(1) as u8)
    }

    pub fn distance_100um(&self, other: &Self) -> u64 {
        u64::from(self.east_100um.abs_diff(other.east_100um))
            + u64::from(self.south_100um.abs_diff(other.south_100um))
    }
}

impl Game {
    pub fn mapped(text: &str, seed: u64) -> Result<Self, String> {
        if text.len() > PLAN_LIMIT || !text.is_ascii() {
            return Err(INVALID.into());
        }
        let mut rows = text.lines();
        let map = match rows.next() {
            Some("rustcity-mapped\t1\tRustCity") => Map::MappedRustCity,
            Some("rustcity-mapped\t1\tLongyearCity") => Map::MappedLongyearCity,
            _ => return Err("Unknown world or plan version. Use mapped plan version 1.".into()),
        };
        let mut work = BTreeMap::new();
        let mut households = BTreeMap::new();
        for (i, row) in rows.enumerate() {
            if i >= HOMES + SITES || row.len() > 190 {
                return Err(INVALID.into());
            }
            let fields: Vec<_> = row.split('\t').collect();
            match fields.as_slice() {
                ["W", id, x, z, cap] => {
                    if work.insert(*id, point(id, x, z, cap)?).is_some() {
                        return Err("Duplicate workplace.".into());
                    }
                }
                ["H", number, id, x, z, cap, first, second] => {
                    if first == second {
                        return Err("Use two distinct workplaces per household.".into());
                    }
                    let index = canonical::<usize>(number)
                        .filter(|n| *n < HOMES)
                        .ok_or(INVALID)?;
                    let home = point(id, x, z, cap)?;
                    if households
                        .insert(index, (home, [*first, *second]))
                        .is_some()
                    {
                        return Err("Duplicate household ID.".into());
                    }
                }
                _ => return Err(INVALID.into()),
            }
        }
        if households.len() != HOMES || work.len() != SITES {
            return Err("Use 250 households and 50 separate job sites.".into());
        }
        let indices: BTreeMap<_, _> = work
            .keys()
            .copied()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect();
        let mut homes = Vec::with_capacity(HOMES);
        let mut jobs = Vec::with_capacity(2 * HOMES);
        for (home, pair) in households.into_values() {
            homes.push(home);
            for id in pair {
                jobs.push(
                    *indices
                        .get(id)
                        .ok_or("Unknown workplace in household assignment.")?,
                );
            }
        }
        Self::assemble(map, seed, homes, work.into_values().collect(), jobs)
    }
}

impl World {
    pub(crate) fn audit_bindings(&self) -> Result<(), String> {
        let mut buildings = BTreeMap::new();
        if self.households.len() != HOMES || self.workplaces.len() != SITES {
            return Err(INVALID.into());
        }
        for w in &self.workplaces {
            if buildings.insert(w.id.as_str(), (w, w.capacity)).is_some() {
                return Err("Duplicate workplace.".into());
            }
        }
        for (i, h) in self.households.iter().enumerate() {
            let p = &h.home;
            let (place, used) = buildings.entry(p.id.as_str()).or_insert((p, 0usize));
            *used = used.checked_add(2).ok_or(INVALID)?;
            if *place != p || *used > p.capacity {
                return Err("Inconsistent or overfilled shared home.".into());
            }
            let pair = &self.residents[2 * i..2 * i + 2];
            if pair[0].job == pair[1].job {
                return Err("Use two distinct workplaces per household.".into());
            }
            for (index, r) in pair.iter().enumerate() {
                let expected = if self.streets.is_some() {
                    self.road_trip(2 * i + index).map(RoadTrip::walk_ticks)
                } else {
                    p.walk_to(&self.workplaces[r.job])
                };
                if expected != Some(r.walk_ticks) {
                    return Err(format!(
                        "Household {i} route differs from its assigned locations."
                    ));
                }
            }
        }
        for (p, _) in buildings.into_values() {
            if !source_id(&p.id)
                || !(1..=500).contains(&p.capacity)
                || p.uncertainty_m.is_some()
                || p.east_100um.unsigned_abs() > 1_000_000_000
                || p.south_100um.unsigned_abs() > 1_000_000_000
            {
                return Err(INVALID.into());
            }
        }
        if let Some(streets) = &self.streets {
            if self.plan().as_ref() != Some(&streets.roles) {
                return Err("Street routes no longer match the household plan.".into());
            }
        }
        Ok(())
    }

    /// Canonical order also makes mapped saves independent of the source file's row order.
    pub fn plan(&self) -> Option<String> {
        let mut text = format!("rustcity-mapped\t1\t{}\n", self.map.mapped_name()?);
        for p in &self.workplaces {
            writeln!(
                text,
                "W\t{}\t{}\t{}\t{}",
                p.id, p.east_100um, p.south_100um, p.capacity
            )
            .unwrap();
        }
        for (id, h) in self.households.iter().enumerate() {
            let home = &h.home;
            let work = |n: usize| &self.workplaces[self.residents[n].job].id;
            writeln!(
                text,
                "H\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",
                home.id,
                home.east_100um,
                home.south_100um,
                home.capacity,
                work(2 * id),
                work(2 * id + 1)
            )
            .unwrap();
        }
        Some(text)
    }
}

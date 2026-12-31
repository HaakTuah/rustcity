//! Preserve the original snapshot bytes unless a routed home has a standing priority.
//! Version 5 extends routed routines (v4) with one validated byte per household.
use crate::*;

const MAGIC: &[u8] = b"RCTY";
const VERSION: u8 = 1;
const ROUTED_VERSION: u8 = 2;
const PRIORITIES: u8 = 5;
const LEGACY_LIMIT: usize = 160_000;
const ROUTED_LIMIT: usize = LEGACY_LIMIT + 4 + roads::GRAPH_LIMIT;
const LIFE_LIMIT: usize = 100_000;
pub const MAX_SAVE_BYTES: usize = ROUTED_LIMIT + LIFE_LIMIT;
const DAMAGED: &str = "Invalid town save. Use an intact snapshot.";

// FNV-1a detects ordinary corruption. This is not authentication.
pub(crate) fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |s, &b| {
        (s ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn layout(w: &World) -> Vec<u8> {
    let mut bytes = Vec::new();
    for p in w.households.iter().map(|h| &h.home).chain(&w.workplaces) {
        bytes.push(p.id.len() as u8);
        bytes.extend(p.id.as_bytes());
        bytes.extend((p.east_100um / PER_METRE).to_le_bytes());
        bytes.extend((p.south_100um / PER_METRE).to_le_bytes());
        bytes.extend((p.capacity as u32).to_le_bytes());
        bytes.extend(p.uncertainty_m.unwrap_or(u32::MAX).to_le_bytes());
    }
    for r in &w.residents {
        bytes.extend((r.household as u16).to_le_bytes());
        bytes.extend((r.job as u16).to_le_bytes());
        bytes.push(r.walk_ticks);
    }
    bytes
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let (field, rest) = self.0.split_first_chunk::<N>().ok_or(DAMAGED)?;
        self.0 = rest;
        Ok(*field)
    }

    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.read::<1>()?[0])
    }
    fn index(&mut self) -> Result<usize, String> {
        Ok(usize::from(u16::from_le_bytes(self.read()?)))
    }
    fn count(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.read()?))
    }
    fn cash(&mut self) -> Result<i64, String> {
        Ok(i64::from_le_bytes(self.read()?))
    }
}

impl Game {
    pub fn save(&self) -> Vec<u8> {
        let w = self.world();
        let mut out = MAGIC.to_vec();
        out.push(
            2 * u8::from(w.routines().is_some())
                + if w.streets.is_some() {
                    ROUTED_VERSION
                } else {
                    VERSION
                },
        );
        out.push(match w.map {
            Map::Fixture => 0,
            Map::RustCity => 1,
            Map::LongyearCity => 2,
            Map::MappedRustCity => 3,
            Map::MappedLongyearCity => 4,
        });
        out.extend(w.seed.to_le_bytes());
        out.extend((w.households.len() as u16).to_le_bytes());
        out.extend((self.active as u16).to_le_bytes());
        out.extend(w.tick.to_le_bytes());
        out.extend(w.external.payroll.to_le_bytes());
        out.extend(w.external.shop.to_le_bytes());
        if let Some(plan) = w.plan() {
            out.extend((plan.len() as u32).to_le_bytes());
            out.extend(plan.as_bytes());
            if let Some(streets) = &w.streets {
                out.extend((streets.graph.len() as u32).to_le_bytes());
                out.extend(streets.graph.as_bytes());
            }
        } else {
            out.extend(layout(w));
        }
        for h in &w.households {
            out.extend(h.cash.to_le_bytes());
            out.push(u8::from(h.bike));
        }
        for r in &w.residents {
            let (phase, n) = match r.phase {
                Phase::Home => (0, 0),
                Phase::Outbound(n) => (1, n),
                Phase::Working(n) => (2, n),
                Phase::Inbound(n) => (3, n),
            };
            out.extend([phase, n, r.hunger, r.fatigue]);
            for n in [r.shifts, r.denials, r.meals, r.travel_ticks, r.missed] {
                out.extend(n.to_le_bytes());
            }
        }
        if let Some(life) = w.routines() {
            life.encode(&mut out);
            if life.has_priorities() {
                out[4] = PRIORITIES;
                out.extend(life.priorities.iter().map(|&p| p as u8));
            }
        }
        out.extend(checksum(&out).to_le_bytes());
        out
    }

    pub fn load(input: &[u8]) -> Result<Self, String> {
        if input.len() > MAX_SAVE_BYTES || !input.starts_with(MAGIC) {
            return Err(DAMAGED.into());
        }
        let street_world = matches!(input.get(5), Some(3 | 4));
        let (routed, routines) = match input.get(4) {
            Some(&VERSION) if input.len() <= LEGACY_LIMIT => (false, false),
            Some(&ROUTED_VERSION) if street_world && input.len() <= ROUTED_LIMIT => (true, false),
            Some(3) if input.len() <= LEGACY_LIMIT + LIFE_LIMIT => (false, true),
            Some(&4 | &PRIORITIES) if street_world => (true, true),
            _ => return Err("Unsupported town save version, size or world.".into()),
        };
        let (bytes, end) = input.split_last_chunk::<8>().ok_or(DAMAGED)?;
        if checksum(bytes) != u64::from_le_bytes(*end) {
            return Err(DAMAGED.into());
        }
        let mut data = Reader(bytes.get(5..).ok_or(DAMAGED)?);
        let map = match data.byte()? {
            0 => Map::Fixture,
            1 => Map::RustCity,
            2 => Map::LongyearCity,
            3 => Map::MappedRustCity,
            4 => Map::MappedLongyearCity,
            _ => return Err(DAMAGED.into()),
        };
        let seed = u64::from_le_bytes(data.read()?);
        let count = data.index()?;
        let active = data.index()?;
        let tick = data.count()?;
        let payroll = data.cash()?;
        let shop = data.cash()?;
        let mut game = if map.mapped_name().is_some() {
            let length = data.count()? as usize;
            if length > PLAN_LIMIT {
                return Err(DAMAGED.into());
            }
            let (plan, rest) = data.0.split_at_checked(length).ok_or(DAMAGED)?;
            data.0 = rest;
            let plan = std::str::from_utf8(plan).map_err(|_| DAMAGED)?;
            let linked = if routed {
                let size = data.count()? as usize;
                if size > roads::GRAPH_LIMIT {
                    return Err(DAMAGED.into());
                }
                let (graph, rest) = data.0.split_at_checked(size).ok_or(DAMAGED)?;
                data.0 = rest;
                Self::routed(plan, std::str::from_utf8(graph).map_err(|_| DAMAGED)?, seed)?
            } else {
                Self::mapped(plan, seed)?
            };
            if linked.world.map != map
                || count != linked.world.households.len()
                || linked.world.plan().as_deref() != Some(plan)
            {
                return Err(DAMAGED.into());
            }
            linked
        } else {
            let generated = Self::town(map, count, seed)?;
            data.0 = data
                .0
                .strip_prefix(layout(generated.world()).as_slice())
                .ok_or("Town layout changed. Open with the matching build.")?;
            generated
        };
        game.select(active)?;
        let w = &mut game.world;
        w.tick = tick;
        w.external = External { payroll, shop };
        for h in &mut w.households {
            h.cash = data.cash()?;
            h.bike = match data.byte()? {
                0 => false,
                1 => true,
                _ => return Err(DAMAGED.into()),
            };
        }
        for r in &mut w.residents {
            r.phase = match data.read::<2>()? {
                [0, 0] => Phase::Home,
                [1, n] => Phase::Outbound(n),
                [2, n] => Phase::Working(n),
                [3, n] => Phase::Inbound(n),
                _ => return Err(DAMAGED.into()),
            };
            r.hunger = data.byte()?;
            r.fatigue = data.byte()?;
            r.shifts = data.count()?;
            r.denials = data.count()?;
            r.meals = data.count()?;
            r.travel_ticks = data.count()?;
            r.missed = data.count()?;
        }
        if routines {
            let mut life =
                Routines::decode(&mut data.0, w.seed, w.residents.len()).ok_or(DAMAGED)?;
            if input[4] == PRIORITIES {
                for item in &mut life.priorities {
                    *item = match data.byte()? {
                        0 => Priority::Personal,
                        1 => Priority::Together,
                        2 => Priority::Breakfast,
                        _ => return Err(DAMAGED.into()),
                    };
                }
                if life.stage != Stage::Context || !life.has_priorities() {
                    return Err(DAMAGED.into());
                }
            }
            w.routines = Some(Box::new(life));
        }
        if !data.0.is_empty() {
            return Err(DAMAGED.into());
        }
        w.audit()?;
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_header_unknown_version_truncation_corruption_and_excess() {
        let save = Game::new(2, 0).unwrap().save();
        for input in [
            b"" as &[u8],
            b"../data",
            b"<script>",
            b"123",
            &vec![0; MAX_SAVE_BYTES + 1],
        ] {
            assert!(Game::load(input).is_err());
        }
        let mut future = save.clone();
        future[4] = 2;
        assert!(Game::load(&future).unwrap_err().contains("version"));
        for i in 0..save.len() {
            assert!(Game::load(&save[..i]).is_err());
            let mut corrupt = save.clone();
            corrupt[i] ^= 1;
            assert!(Game::load(&corrupt).is_err());
        }
    }

    #[test]
    fn a_valid_checksum_is_not_enough() {
        let mut game = Game::new(2, 7).unwrap();
        game.world.residents[0].phase = Phase::Outbound(0);
        assert!(Game::load(&game.save()).is_err());
        game.world.residents[0].phase = Phase::Home;
        game.world.external.shop = i64::MAX;
        assert!(Game::load(&game.save()).is_err());
        game.world.external.shop = 0;
        game.world.households[0].home.east_100um += PER_METRE;
        assert!(Game::load(&game.save()).is_err());
    }

    #[test]
    fn rejects_unearned_shifts_even_with_balanced_accounts_and_a_valid_checksum() {
        let mut game = Game::new(2, 7).unwrap();
        game.world.residents[0].phase = Phase::Working(1);
        assert!(Game::load(&game.save()).is_err());
        game.world.tick = 1;
        game.world.residents[0].missed = 1;
        assert!(Game::load(&game.save()).is_err());
        game.world.residents[0].phase = Phase::Home;
        game.world.residents[0].missed = 0;
        game.world.residents[0].shifts = 1;
        game.world.external.payroll -= WAGE;
        game.world.households[0].cash += WAGE;
        assert!(Game::load(&game.save()).is_err());
    }

    #[test]
    fn a_just_started_shift_cannot_be_one_tick_from_payday() {
        let mut game = Game::new(2, 7).unwrap();
        for _ in 0..30 {
            game.tick().unwrap();
        }
        assert_eq!(game.world.residents[2].phase, Phase::Working(32));
        game.world.residents[2].phase = Phase::Working(1);
        assert!(Game::load(&game.save()).is_err());
    }
}

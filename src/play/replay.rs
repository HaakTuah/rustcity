//! A private save carries dated orders, never executable text or an alternate
//! geography. Replaying through order() reconstructs routines and all receipts.
//! Checksums detect accidental corruption, not deliberate rewriting.
use super::{checksum, Action, Session};
use crate::{mapped::canonical, Activity, Priority, MAX_TICK};
use std::fmt::Write;

pub const MAX_ORDERS: usize = 32_768;
// Up to 32,768 lines of < 55 bytes and at most 250 pending plans.
pub const MAX_SESSION_BYTES: usize = 2 * 1024 * 1024;
const VERSION: &str = "RustCity-play 1";
const INVALID: &str = "Invalid session. Open an intact save for this town.";

impl Action {
    fn fields(self) -> (&'static str, usize) {
        match self {
            Self::Select(h) => ("select", h),
            Self::Priority(p) => ("priority", p as usize),
            Self::Bike => ("bike", 0),
            Self::OnTime(k) => ("on-time", k),
            Self::Plan(k, Activity::Talk) => ("talk", k),
            Self::Plan(k, Activity::Shower) => ("shower", k),
            Self::Plan(k, Activity::Breakfast) => ("breakfast", k),
            Self::Plan(..) => unreachable!("only validated plans enter the log"),
            Self::Cancel => ("cancel", 0),
        }
    }

    fn read(name: &str, arg: &str) -> Option<Self> {
        let n = canonical::<usize>(arg)?;
        match name {
            "select" => Some(Self::Select(n)),
            "priority" => Some(Self::Priority(match n {
                0 => Priority::Personal,
                1 => Priority::Together,
                2 => Priority::Breakfast,
                _ => return None,
            })),
            "bike" if n == 0 => Some(Self::Bike),
            "on-time" => Some(Self::OnTime(n)),
            "talk" => Some(Self::Plan(n, Activity::Talk)),
            "shower" => Some(Self::Plan(n, Activity::Shower)),
            "breakfast" => Some(Self::Plan(n, Activity::Breakfast)),
            "cancel" if n == 0 => Some(Self::Cancel),
            _ => None,
        }
    }
}

impl Session {
    pub fn save(&self) -> String {
        let o = &self.origin;
        let name = o.map.mapped_name().unwrap();
        let mut out = format!(
            "{VERSION}\n{name} {} {} {} {} {} {} {}\n",
            o.seed,
            o.plan,
            o.streets,
            self.world().tick,
            self.active(),
            self.orders.len(),
            checksum(&self.game_bytes())
        );
        for r in &self.orders {
            let (action, arg) = r.action.fields();
            writeln!(
                out,
                "{} {} {} {action} {arg}",
                r.sequence, r.tick, r.household
            )
            .unwrap();
        }
        for p in &self.pending {
            let (action, member) = Action::Plan(p.member(), p.action()).fields();
            writeln!(
                out,
                "pending {} {action} {member} {} {}",
                p.household(),
                p.opens(),
                p.closes()
            )
            .unwrap();
        }
        let end = checksum(out.as_bytes());
        write!(out, "check {end}").unwrap();
        out
    }

    /// Time shown before confirming a load. Checking the envelope and map
    /// cannot certify a playthrough. Only load() can accept the orders.
    pub fn checkpoint_tick(&self, text: &str) -> Result<u32, String> {
        Ok(self.checkpoint(text)?.0)
    }

    /// The time and last explicitly selected home for a confirmation.
    /// Only validated local indices are returned. No save text is displayed
    /// and a preview never stands in for loading and replaying the orders.
    pub fn checkpoint(&self, text: &str) -> Result<(u32, Option<usize>), String> {
        let header = Header::read(text)?;
        header.check_town(self)?;
        let mut selected = None;
        let mut lines = header.lines;
        for _ in 0..header.orders {
            let [_, _, _, name, arg] = fields(lines.next())?;
            if let Action::Select(home) = Action::read(name, arg).ok_or(INVALID)? {
                if home >= self.world().households.len() {
                    return Err(INVALID.into());
                }
                selected = Some(home);
            }
        }
        if selected.unwrap_or(0) != header.active {
            return Err(INVALID.into());
        }
        Ok((header.end, selected))
    }

    pub fn load(plan: &str, streets: &str, text: &str) -> Result<Self, String> {
        let header = Header::read(text)?;
        let mut session = Self::new(plan, streets, header.seed)?;
        header.check_town(&session)?;
        let mut lines = header.lines;
        let end = header.end;
        for sequence in 0..header.orders {
            let [ordinal, time, home, name, arg] = fields(lines.next())?;
            let tick = canonical::<u32>(time).ok_or(INVALID)?;
            if canonical::<usize>(ordinal) != Some(sequence)
                || canonical::<usize>(home) != Some(session.active())
                || !(session.world().tick..=end).contains(&tick)
            {
                return Err(INVALID.into());
            }
            let action = Action::read(name, arg).ok_or(INVALID)?;
            while session.world().tick < tick {
                session.tick()?;
            }
            session.order(session.request(action))?;
        }
        while session.world().tick < end {
            session.tick()?;
        }
        // This verifies the exact final town and pending requests too, without
        // ever installing a cash balance, schedule or path supplied by the file.
        if session.save() != text {
            return Err(INVALID.into());
        }
        Ok(session)
    }
}

struct Header<'a> {
    map: &'a str,
    roles: u64,
    roads: u64,
    seed: u64,
    end: u32,
    active: usize,
    orders: usize,
    lines: std::str::Lines<'a>,
}

impl<'a> Header<'a> {
    fn read(text: &'a str) -> Result<Self, String> {
        if text.len() > MAX_SESSION_BYTES || !text.is_ascii() {
            return Err(INVALID.into());
        }
        let (body, check) = text.rsplit_once("check ").ok_or(INVALID)?;
        if canonical::<u64>(check) != Some(checksum(body.as_bytes())) {
            return Err(INVALID.into());
        }
        let mut lines = body.lines();
        if lines.next() != Some(VERSION) {
            return Err("Unknown session format. Use a compatible RustCity build.".into());
        }
        let [map, seed, roles, roads, tick, active, count, _] = fields(lines.next())?;
        let seed = canonical::<u64>(seed).ok_or(INVALID)?;
        let end = canonical::<u32>(tick)
            .filter(|&t| t <= MAX_TICK)
            .ok_or(INVALID)?;
        let orders = canonical::<usize>(count)
            .filter(|&c| c <= MAX_ORDERS)
            .ok_or(INVALID)?;
        Ok(Self {
            map,
            roles: canonical(roles).ok_or(INVALID)?,
            roads: canonical(roads).ok_or(INVALID)?,
            seed,
            end,
            active: canonical(active).ok_or(INVALID)?,
            orders,
            lines,
        })
    }

    fn check_town(&self, session: &Session) -> Result<(), String> {
        let o = &session.origin;
        if Some(self.map) != o.map.mapped_name() || self.roles != o.plan || self.roads != o.streets
        {
            return Err(
                "This save uses a different town or street plan. Open its original map.".into(),
            );
        }
        Ok(())
    }
}

fn fields<const N: usize>(line: Option<&str>) -> Result<[&str; N], String> {
    let line = line.filter(|s| s.len() <= 160).ok_or(INVALID)?;
    line.split(' ')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| INVALID.into())
}

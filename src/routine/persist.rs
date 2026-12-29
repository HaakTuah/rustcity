use super::*;

fn take<const N: usize>(data: &mut &[u8]) -> Option<[u8; N]> {
    let (v, rest) = data.split_first_chunk::<N>()?;
    *data = rest;
    Some(*v)
}
const ACTIVITIES: [Activity; 7] = [Free, Pack, Shower, Breakfast, Talk, Door, Finished];
const STAGES: [Stage; 6] = [
    Stage::Personal,
    Stage::Shared,
    Stage::Social,
    Stage::Indoor,
    Stage::Avoid,
    Stage::Context,
];

impl Routines {
    // Preferences are regenerated from the immutable world seed and resident index.
    // Reservations are the current actions. No duplicate owner table can drift.
    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        out.push(self.stage as u8);
        let c = self.counts;
        for x in [
            c.decisions,
            c.shower_races,
            c.stove_races,
            c.refusals,
            c.cancelled_chats,
            c.meetings,
            c.interrupted,
            c.unpaid_meals,
        ] {
            out.extend(x.to_le_bytes());
        }
        if self.stage >= Stage::Indoor {
            for x in [
                c.paths,
                c.steps,
                c.conflicts,
                c.replans,
                c.encroachments,
                c.unresolved,
            ] {
                out.extend(x.to_le_bytes());
            }
        }
        for m in &self.people {
            out.extend([
                m.hygiene_need,
                m.social_need,
                m.bond.warmth,
                m.bond.trust,
                u8::from(m.priority),
                m.activity as u8,
                m.position,
                m.remaining,
                m.delay,
                m.done,
            ]);
            for v in [
                m.bond.meetings,
                m.bond.last_minute,
                m.showers,
                m.breakfasts,
                m.delays,
                m.since,
            ] {
                out.extend(v.to_le_bytes());
            }
        }
    }
    pub(crate) fn decode(input: &mut &[u8], seed: u64, n: usize) -> Option<Self> {
        let [tag] = take(input)?;
        let stage = *STAGES.iter().find(|&&s| s as u8 == tag)?;
        let mut r = Self::new(seed, n, stage);
        let c = &mut r.counts;
        for v in [
            &mut c.decisions,
            &mut c.shower_races,
            &mut c.stove_races,
            &mut c.refusals,
            &mut c.cancelled_chats,
            &mut c.meetings,
            &mut c.interrupted,
            &mut c.unpaid_meals,
        ] {
            *v = u32::from_le_bytes(take(input)?);
        }
        if stage >= Stage::Indoor {
            for v in [
                &mut c.paths,
                &mut c.steps,
                &mut c.conflicts,
                &mut c.replans,
                &mut c.encroachments,
                &mut c.unresolved,
            ] {
                *v = u32::from_le_bytes(take(input)?);
            }
        }
        for m in &mut r.people {
            let [dirty, lonely, warm, trust, priority, task, position, remaining, delay, done] =
                take(input)?;
            m.hygiene_need = dirty;
            m.social_need = lonely;
            m.bond.warmth = warm;
            m.bond.trust = trust;
            m.priority = match priority {
                0 => false,
                1 => true,
                _ => return None,
            };
            m.activity = *ACTIVITIES.get(usize::from(task))?;
            m.position = position;
            m.remaining = remaining;
            m.delay = delay;
            m.done = done;
            for v in [
                &mut m.bond.meetings,
                &mut m.bond.last_minute,
                &mut m.showers,
                &mut m.breakfasts,
                &mut m.delays,
                &mut m.since,
            ] {
                *v = u16::from_le_bytes(take(input)?);
            }
        }
        Some(r)
    }

    // In addition to the tick invariants, check time against the seed when
    // loading a snapshot. Only the latest meeting survives in each bond.
    pub(crate) fn validate_history(&self, w: &World) -> Result<(), String> {
        let bad = "Invalid time of household activity or interaction.";
        let day = w.tick / TICKS_PER_DAY;
        let now = (w.tick * 15) as u16;
        for (i, m) in self.people.iter().enumerate() {
            if m.since > 0 {
                let clock = Clock::for_day(w.seed, i, day);
                // A minute for approach, then one minute per unit of use.
                let spent = u16::from(m.activity.length() - m.remaining);
                if m.since < clock.wake || now - m.since < 1 + spent {
                    return Err(bad.into());
                }
            }
            let last = m.bond.last_minute;
            let met = last > 0 && u32::from(last) / 1440 == day;
            if met != (m.done & Talk.flag() != 0) {
                return Err(bad.into());
            }
            if last > 0 {
                let then = u32::from(last) / 1440;
                let c = Clock::for_day(w.seed, i, then);
                let allowance = if met { u16::from(m.delay) } else { 1 };
                if u32::from(m.bond.meetings) > then + 1
                    || last < c.wake + 1 + u16::from(Talk.length())
                    || last > c.due + 15 * allowance
                {
                    return Err(bad.into());
                }
            }
        }
        Ok(())
    }

    pub(crate) fn validate(&self, w: &World) -> Result<(), String> {
        let bad = "Invalid household routine, interaction or reservation.";
        if self.people.len() != w.residents.len() {
            return Err(bad.into());
        }
        let c = self.counts;
        // Only morning slots can add decisions or movement. Even at the time
        // and population limits this bounds the movement counters at
        // 28 days × 14 slots × 15 minutes × 2,000 residents × 60 steps.
        let slot = w.tick % TICKS_PER_DAY;
        let mornings = (w.tick / TICKS_PER_DAY) * (LAST - FIRST + 1)
            + slot.min(LAST).saturating_sub(FIRST - 1);
        let max = mornings * self.people.len() as u32 * 15;
        if [
            c.decisions,
            c.shower_races,
            c.stove_races,
            c.refusals,
            c.cancelled_chats,
            c.meetings,
            c.interrupted,
            c.unpaid_meals,
        ]
        .iter()
        .any(|x| *x > max)
        {
            return Err(bad.into());
        }
        if [
            c.paths,
            c.steps,
            c.conflicts,
            c.replans,
            c.encroachments,
            c.unresolved,
        ]
        .iter()
        .any(|&x| x > max * 60)
            || self.stage >= Stage::Avoid && c.encroachments != 0
        {
            return Err(bad.into());
        }
        let mut meetings = 0;
        let day_limit = w.tick.div_ceil(TICKS_PER_DAY) as u16;
        let mut i = 0;
        for pair in self.people.chunks_exact(2) {
            let (x, y) = (pair[0], pair[1]);
            if self.stage >= Stage::Avoid
                && x.activity != Finished
                && y.activity != Finished
                && x.position == y.position
                || (x.activity == y.activity && x.activity.exclusive())
                || (x.activity == Talk || y.activity == Talk)
                    && (x.activity != Talk
                        || y.activity != Talk
                        || x.remaining != y.remaining
                        || x.since != y.since
                        || x.priority
                        || y.priority)
                || x.bond.meetings != y.bond.meetings
                || x.bond.last_minute != y.bond.last_minute
                || (x.done ^ y.done) & Talk.flag() != 0
            {
                return Err(bad.into());
            }
            meetings += u32::from(x.bond.meetings);
            for (k, m) in pair.iter().enumerate() {
                let b = m.bond;
                let act = m.activity;
                let busy = matches!(act, Pack | Shower | Breakfast | Talk | Door);
                let due = w.planned_departure(i);
                if [m.hygiene_need, m.social_need, b.warmth, b.trust]
                    .iter()
                    .any(|&v| v > 100)
                    || m.delay > 1
                    || m.done & !30 != 0
                    || (m.delay != 0 && (slot < due || m.delays == 0))
                    || (act == Finished) != (slot >= due + u32::from(m.delay))
                    || m.remaining > act.length()
                    || (m.remaining > 0) != (act.length() > 0)
                    || m.done & act.flag() != 0
                    || u32::from(m.since) > w.tick * 15
                    || busy != (m.since > 0)
                    || busy
                        && (w.residents[i].phase != Phase::Home
                            || !(FIRST..LAST).contains(&slot)
                            || u32::from(m.since) / 1440 != w.tick / TICKS_PER_DAY)
                    || !floor::open(m.position)
                    || self.stage < Stage::Indoor
                        && ![BEDS[k], SHOWER, STOVE, SEATS[k], EXIT[k]].contains(&m.position)
                    || busy
                        && m.position != act.target(k)
                        && (self.stage < Stage::Indoor || m.remaining < act.length())
                    || [b.meetings, m.delays, m.showers, m.breakfasts]
                        .iter()
                        .any(|&v| v > day_limit)
                    || u32::from(m.breakfasts) > w.residents[i].meals
                    || u32::from(b.last_minute) > w.tick * 15
                    || (b.meetings == 0) != (b.last_minute == 0)
                    || (self.stage < Stage::Social && (b != Bond::default() || act == Talk))
                    || (self.stage < Stage::Shared
                        && (act.exclusive() || m.showers > 0 || m.breakfasts > 0))
                {
                    return Err(bad.into());
                }
                // Directional trust depends on the partner. Warmth depends on this member.
                let expected =
                    |increment: u8| (u32::from(increment) * u32::from(b.meetings)).min(100) as u8;
                if b.warmth != expected(2 + m.sociability / 15)
                    || b.trust != expected(1 + pair[1 - k].punctuality / 24)
                {
                    return Err(bad.into());
                }
                i += 1;
            }
        }
        if meetings != self.counts.meetings {
            return Err(bad.into());
        }
        Ok(())
    }
}

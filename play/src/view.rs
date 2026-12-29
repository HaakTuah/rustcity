//! Numeric wire format. No user strings cross the boundary. The public view
//! shows both schedules but never asks either town to resolve a future turn.
use super::*;
use rustcity::{Mind, Phase, PER_METRE};
use std::fmt::Write;

fn mind(m: &Mind) -> [usize; 15] {
    [
        m.activity as usize,
        m.position.into(),
        m.remaining.into(),
        m.priority as usize,
        m.hygiene_need.into(),
        m.social_need.into(),
        m.bond.warmth.into(),
        m.bond.trust.into(),
        m.bond.meetings.into(),
        m.showers.into(),
        m.breakfasts.into(),
        m.delays.into(),
        m.delay.into(),
        (m.bond.last_minute % 1440).into(),
        (m.since % 1440).into(),
    ]
}

fn phase(p: Phase) -> [u8; 2] {
    match p {
        Phase::Home => [0, 0],
        Phase::Outbound(t) => [1, t],
        Phase::Working(t) => [2, t],
        Phase::Inbound(t) => [3, t],
    }
}

impl Week {
    fn person(&self, id: usize) -> String {
        let w = self.game.world();
        let r = &w.residents[id];
        let m = &w.routines().unwrap().people[id];
        let untouched = &self.control.world().routines().unwrap().people[id];
        let day = self.days.last().unwrap();
        let [location, left] = phase(r.phase);
        let today = day.trips[id];
        let (h, b) = (r.household, w.households[r.household].bike);
        let cycling = match r.phase {
            Phase::Outbound(_) => today.rode_out,
            Phase::Inbound(_) => today.rode_home,
            _ => b,
        };
        let mut tools = [-1i32; 3];
        if h == self.home && !self.done() {
            for (i, act) in [Activity::Talk, Activity::Breakfast, Activity::Shower]
                .into_iter()
                .enumerate()
            {
                if let Ok(o) = self.game.plan(id % 2, act) {
                    tools[i] = i32::from(o.opens() % 1440);
                }
            }
        }
        format!(
            r#"{{"id":{id},"job":{},"phase":{location},"left":{left},"walk":{},"ride":{},"travel":{},"cycling":{cycling},"wake":{},"hunger":{},"tired":{},"shifts":{},"lost":{},"meals":{},"mind":{:?},"trip":{:?},"plain":{:?},"tools":{:?},"untouched":{:?}}}"#,
            r.job,
            r.walk_ticks * 15,
            r.commute(true) * 15,
            r.commute(cycling) * 15,
            day.wakes[id],
            r.hunger,
            r.fatigue,
            r.shifts,
            r.denials,
            r.meals,
            mind(m),
            today.row(),
            day.base[id].row(),
            tools,
            mind(untouched)
        )
    }
    fn household(&self, h: usize) -> String {
        let w = self.game.world();
        let home = &w.households[h];
        let mut story = Vec::new();
        for d in &self.days {
            let a = d.trips[2 * h];
            let b = d.trips[2 * h + 1];
            story.push([
                d.morning[h],
                d.closing[h],
                d.meals[h].into(),
                d.talked[h].into(),
                a.phase.into(),
                b.phase.into(),
                d.base_cash[h],
                d.had_bike[h] as i64,
                d.evening[h],
                d.plain_talked[h].into(),
            ]);
        }
        format!(
            r#"{{"id":{h},"cash":{},"bike":{},"days":{:?},"pair":[{},{}]}}"#,
            home.cash,
            home.bike,
            story,
            self.person(h * 2),
            self.person(h * 2 + 1)
        )
    }

    pub fn jobs(&self, d: usize, h: usize) -> Result<String, String> {
        let day = self.days.get(d).ok_or("The day hasn't been played.")?;
        if h >= HOMES {
            return Err("Unknown home.".into());
        }
        let w = self.game.world();
        let mut out = String::from("[");
        for member in 0..=1 {
            let job = w.residents[h * 2 + member].job;
            let site = &w.workplaces[job];
            if member == 1 {
                out.push(',');
            }
            write!(
                &mut out,
                r#"{{"id":{job},"capacity":{},"queue":["#,
                site.capacity
            )
            .unwrap();
            let mut first = true;
            for (id, p) in w.residents.iter().enumerate().filter(|(_, p)| p.job == job) {
                if !first {
                    out.push(',');
                }
                first = false;
                write!(
                    &mut out,
                    "[{id},{:?},{:?},{}]",
                    day.trips[id].row(),
                    day.base[id].row(),
                    p.walk_ticks * 15
                )
                .unwrap();
            }
            out.push_str("]}");
        }
        out.push(']');
        Ok(out)
    }

    pub fn district(&self) -> String {
        let w = self.game.world();
        let home: Vec<_> = w
            .households
            .iter()
            .enumerate()
            .map(|(id, h)| {
                let [a, b] = [2 * id, 2 * id + 1].map(|i| phase(w.residents[i].phase)[0] as i64);
                [
                    i64::from(h.home.east_100um / PER_METRE),
                    i64::from(h.home.south_100um / PER_METRE),
                    h.cash,
                    h.bike as i64,
                    a,
                    b,
                ]
            })
            .collect();
        let workplaces: Vec<_> = w
            .workplaces
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let busy = w
                    .residents
                    .iter()
                    .filter(|r| r.job == i && matches!(r.phase, Phase::Working(_)))
                    .count();
                [
                    p.east_100um / PER_METRE,
                    p.south_100um / PER_METRE,
                    p.capacity as i32,
                    busy as i32,
                ]
            })
            .collect();
        format!(r#"{{"homes":{home:?},"jobs":{workplaces:?}}}"#)
    }

    pub fn snapshot(&self) -> String {
        let w = self.game.world();
        let mut frames = String::new();
        for f in self.frames.iter().filter(|f| f.household == self.view) {
            if !frames.is_empty() {
                frames.push(',');
            }
            write!(
                &mut frames,
                "[{},{},{:?},{:?},{:?},{}]",
                f.minute % 1440,
                f.cash,
                mind(&f.minds[0]),
                mind(&f.minds[1]),
                f.hunger,
                f.contested.map_or(0, |a| a as u8)
            )
            .unwrap();
        }
        let people = &w.residents;
        let total = people.iter().map(|r| r.shifts).sum::<u32>();
        let busy = people
            .iter()
            .filter(|r| matches!(r.phase, Phase::Working(_)))
            .count();
        let moving = people
            .iter()
            .filter(|r| matches!(r.phase, Phase::Outbound(_) | Phase::Inbound(_)))
            .count();
        let v = if self.home != self.view {
            self.household(self.view)
        } else {
            String::from("null")
        };
        let active = self.household(self.home);
        let mut changes = vec![];
        for (n, d) in self.days.iter().enumerate() {
            for id in self.home * 2..=self.home * 2 + 1 {
                let j = w.residents[id].job;
                let trip = d.trips[id];
                let base = d.base[id];
                if trip.won() == base.won() {
                    continue;
                }
                for (i, r) in w.residents.iter().enumerate() {
                    if r.job != j
                        || d.trips[i].won() == d.base[i].won()
                        || d.trips[i].won() == trip.won()
                    {
                        continue;
                    }
                    let (lost, gain) = if base.won() { (id, i) } else { (i, id) };
                    changes.push([n, j, lost, gain]);
                }
            }
        }
        let pending = self.pending.as_ref().map_or(vec![], |(a, m, p)| {
            vec![*a as usize, *m, usize::from(p.opens() % 1440)]
        });
        let (reserve, talks) = self.goal().unwrap_or_default();
        let can_talk = if !self.done() {
            self.game
                .plan(0, Activity::Talk)
                .map_or(-1, |p| i32::from(p.opens() % 1440))
        } else {
            -1
        };
        format!(
            r#"{{"v":{RULES},"seed":{},"town":{},"tick":{},"day":{},"time":{},"night":{},"done":{},"won":{},"goal":[{reserve},{talks}],"home":{active},"visit":{v},"pending":{pending:?},"orders":{:?},"frames":[{frames}],"changes":{changes:?},"jobs":{},"townStats":[{busy},{moving},{total}],"coffee":{can_talk}}}"#,
            w.seed,
            u8::from(w.map == Map::LongyearCity),
            w.tick,
            self.day(),
            if self.done() { 1440 } else { w.tick % 96 * 15 },
            self.at_night(),
            self.done(),
            self.won(),
            self.notices,
            self.jobs(self.day(), self.view).unwrap()
        )
    }
}

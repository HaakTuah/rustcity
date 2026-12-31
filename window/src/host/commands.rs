use super::{
    Action, Crossing, Inbox, Input, Intent, SUGGESTED, Screen, Town, View, clock, money, person,
    playback::{self, Tempo},
};
use crate::{landscape::Atlas, storage};
use bevy::{ecs::system::SystemParam, prelude::*};
use rustcity::{Activity, BIKE_PRICE, MAX_TICK, TICKS_PER_DAY};

// Keep a replay and its resident tab in memory. The other city has no
// running Game. The tab never enters a replay, a simulation or a disk slot.
#[derive(Resource, Default)]
pub(super) struct Away(Option<(String, usize)>);

#[derive(SystemParam)]
pub(super) struct Controls<'w> {
    town: ResMut<'w, Town>,
    view: ResMut<'w, View>,
    tempo: ResMut<'w, Tempo>,
    crossing: ResMut<'w, Crossing>,
    away: ResMut<'w, Away>,
    atlas: Option<ResMut<'w, Atlas>>,
}

const STALE: &str = "That choice is out of date. Choose again.";

pub(super) fn apply(mut inbox: ResMut<Inbox>, mut controls: Controls) {
    if inbox.overflow {
        inbox.inputs.clear();
        inbox.overflow = false;
        controls.refuse("Too many actions. Choose one at a time.".into());
        return;
    }
    if inbox.inputs.is_empty() {
        return;
    }
    let mut seen = Vec::new();
    for input in inbox.inputs.drain(..) {
        let intent = input.intent;
        if seen.contains(&intent) {
            controls.refuse("That action was already requested.".into());
            continue;
        }
        seen.push(intent);
        match controls.act(input) {
            Ok(response) => {
                controls.view.notice = response;
                info!(
                    "RUSTCITY_ACTION intent={intent:?} generation={} tick={} home={} member={} pace={}",
                    controls.view.generation,
                    controls.town.0.world().tick,
                    controls.town.0.active(),
                    controls.view.member,
                    controls.view.pace
                );
            }
            Err(message) => controls.refuse(message),
        }
    }
}

impl Controls<'_> {
    fn pause(&mut self) {
        self.tempo
            .pause(&mut self.view, &mut self.crossing, &self.town);
    }

    fn refuse(&mut self, message: String) {
        self.pause();
        warn!(
            "RUSTCITY_REFUSED tick={} reason={message}",
            self.town.0.world().tick
        );
        self.view.notice = message;
    }

    fn clear_pick(&mut self) {
        if let Some(a) = &mut self.atlas {
            a.clear();
        }
    }

    fn validate(&self, input: &Input) -> Result<(), String> {
        let s = &self.town.0;
        if input.generation != self.view.generation
            || input.tick != s.world().tick
            || input.sequence != s.orders().len()
            || input.focus != self.view.focus
        {
            return Err(STALE.into());
        }
        // There is no graphical selection in direct simulation. With a
        // scene, a first entry must come from a freshly picked building.
        if self.atlas.is_some()
            && !self.town.entered()
            && input.roof.is_none()
            && matches!(
                input.intent,
                Intent::Enter(_) | Intent::Visit(_) | Intent::Order(Action::Select(_))
            )
        {
            return Err("Pick a residential roof before visiting a household.".into());
        }
        if let Some((generation, key)) = &input.roof {
            let Intent::Enter(home) = input.intent else {
                return Err(STALE.into());
            };
            let atlas = self.atlas.as_ref().ok_or(STALE)?;
            let picked = atlas.picked.as_ref().ok_or(STALE)?;
            let physical = &s.world().households.get(home).ok_or(STALE)?.home;
            if !atlas.loaded
                || *generation != self.view.generation
                || picked.generation != *generation
                || picked.key != *key
                || physical.id != *key
                || !picked.homes.contains(&home)
            {
                return Err("Pick that roof again before entering.".into());
            }
        }
        Ok(())
    }

    fn act(&mut self, input: Input) -> Result<String, String> {
        self.validate(&input)?;
        let playback = match input.intent {
            Intent::Inspect { resident, distance } => Some((resident, distance, None)),
            Intent::Replay {
                resident,
                first,
                last,
            } if first < last && self.view.review.is_some() => Some((resident, first, Some(last))),
            Intent::Replay { .. } => return Err("Choose a travelled section to replay.".into()),
            _ => None,
        };
        if let Some((resident, distance, until)) = playback {
            let game = &self.town.0;
            if self.view.screen != Screen::Follow
                || resident != game.active() * 2 + self.view.member
                || super::travelled(game, resident)
                    .is_none_or(|end| until.unwrap_or(distance) > end)
            {
                return Err("Only the distance already travelled can be reviewed.".into());
            }
            self.pause();
            self.view.review = Some(distance);
            self.view.replay_to = until;
            return Ok("Reviewing the outward trip · town paused".into());
        }
        if !matches!(
            input.intent,
            Intent::Save | Intent::Reduced | Intent::Shown(_)
        ) {
            self.view.review = None;
            self.view.replay_to = None;
        }
        match input.intent {
            Intent::Enter(_) | Intent::Visit(_) | Intent::Order(Action::Select(_)) => {
                let actor = self.town.0.active() * 2 + self.view.member;
                let entered = self.town.entered();
                self.town.0.order(input.request.ok_or(STALE)?)?;
                let home = self.town.0.active();
                if let Intent::Visit(id) = input.intent {
                    self.view.member = id % 2;
                } else if let Some(id) = self.view.previous.filter(|id| id / 2 == home) {
                    self.view.member = id % 2;
                }
                if entered && home != actor / 2 {
                    self.view.previous = Some(actor);
                }
                self.view.screen = Screen::Inside;
                self.view.marker = home;
                self.clear_pick();
                Ok(format!("Household {home}"))
            }
            Intent::Order(action) => {
                self.controlled()?;
                self.town.0.order(input.request.ok_or(STALE)?)?;
                Ok(self.response(action))
            }
            Intent::Step(count) => self.step(count),
            Intent::Pace(speed) => self.speed(speed),
            Intent::Save => {
                input
                    .preview
                    .ok_or(STALE)?
                    .save(self.view.valley, &self.town.0.save())?;
                Ok(format!(
                    "Saved at {}",
                    display_tick(self.town.0.world().tick)
                ))
            }
            Intent::Load(_) | Intent::Reset | Intent::Switch => {
                self.replace(input.intent, input.preview)
            }
            _ => self.present(input.intent),
        }
    }

    fn controlled(&self) -> Result<(), String> {
        if self.town.entered() && self.view.screen != Screen::Fly {
            Ok(())
        } else {
            Err("Enter a household first.".into())
        }
    }

    fn response(&self, action: Action) -> String {
        let s = &self.town.0;
        match action {
            Action::Priority(p) => format!("{} · from now on", super::priority_label(p)),
            Action::Bike => format!("Bikes for both · {} · next trip leg", money(BIKE_PRICE)),
            Action::OnTime(k) => format!(
                "{} will prioritise leaving on time.",
                person(2 * s.active() + k)
            ),
            Action::Plan(k, task) => {
                let label = match task {
                    Activity::Breakfast => "Breakfast",
                    Activity::Shower => "Shower",
                    Activity::Talk => "Talk together",
                    _ => unreachable!("only accepted tasks have a response"),
                };
                let start = s.pending(s.active()).unwrap().opens();
                format!(
                    "{label} requested · {} · from {}",
                    person(2 * s.active() + k),
                    clock(start)
                )
            }
            Action::Cancel => "Request cancelled.".into(),
            Action::Select(_) => unreachable!("entry is confirmed in the room"),
        }
    }

    fn speed(&mut self, speed: u8) -> Result<String, String> {
        if speed == 0 {
            self.pause();
            return Ok("Paused".into());
        }
        if speed > 2 || self.town.0.world().tick >= MAX_TICK {
            return Err("Choose a playable speed before the end of day 28.".into());
        }
        self.tempo.resume(&mut self.view, speed);
        Ok(if speed == 1 {
            "Playing"
        } else {
            "Fast forward"
        }
        .into())
    }

    fn step(&mut self, count: u32) -> Result<String, String> {
        if !(1..=TICKS_PER_DAY).contains(&count) || count > MAX_TICK - self.town.0.world().tick {
            return Err("Choose 1–96 quarters within the 28 days.".into());
        }
        for _ in 0..count {
            playback::commit(&mut self.town)?;
        }
        self.pause();
        Ok(format!(
            "Paused at {}",
            display_tick(self.town.0.world().tick)
        ))
    }

    fn replace(
        &mut self,
        intent: Intent,
        preview: Option<storage::Preview>,
    ) -> Result<String, String> {
        let valley = self.view.valley ^ (intent == Intent::Switch);
        let (next, member, message) = match intent {
            Intent::Load(k) if k >= 2 => return Err(STALE.into()),
            Intent::Load(k) => (
                Town::restore(valley, &preview.ok_or(STALE)?.load(valley)?)?,
                k,
                "Save restored",
            ),
            Intent::Reset => (Town::open(valley)?, 1, "New morning"),
            Intent::Switch => {
                let (next, member) = match &self.away.0 {
                    Some((text, tab)) => (Town::restore(valley, text)?, *tab),
                    None => (Town::open(valley)?, 1),
                };
                self.away.0 = Some((self.town.0.save(), self.view.member));
                (
                    next,
                    member,
                    if valley { "LongyearCity" } else { "RustCity" },
                )
            }
            _ => unreachable!(),
        };
        *self.town = next;
        self.pause();
        self.clear_pick();
        self.view.valley = valley;
        self.view.member = member;
        self.view.previous = None;
        self.view.generation += 1;
        let active = self.town.entered();
        self.view.marker = if active {
            self.town.0.active()
        } else {
            SUGGESTED
        };
        self.view.screen = match (intent, active) {
            (Intent::Load(_), true) => Screen::Inside,
            _ => Screen::Fly,
        };
        Ok(format!("{message} · paused"))
    }

    fn present(&mut self, intent: Intent) -> Result<String, String> {
        match intent {
            Intent::Member(k) | Intent::Follow(k) if k < 2 => {
                self.controlled()?;
                if matches!(intent, Intent::Follow(_)) {
                    self.view.screen = Screen::Follow;
                    self.clear_pick();
                }
                self.view.member = k;
                Ok(person(2 * self.town.0.active() + k))
            }
            Intent::Fly => {
                self.clear_pick();
                self.view.overview += 1;
                self.view.screen = Screen::Fly;
                Ok("Free flight".into())
            }
            Intent::Focus(h) if h < self.town.0.world().households.len() => {
                self.clear_pick();
                self.view.screen = Screen::Fly;
                self.view.marker = h;
                self.view.focus += 1;
                Ok(format!("Look for household {h}"))
            }
            Intent::Shown(n) if n == 0 || n == 2 || n == self.town.0.world().residents.len() => {
                self.view.shown = n;
                Ok(format!("Showing up to {n} residents"))
            }
            Intent::Reduced => {
                self.view.reduced = !self.view.reduced;
                Ok(if self.view.reduced {
                    "Reduced motion"
                } else {
                    "Full motion"
                }
                .into())
            }
            _ => Err("Choose an existing home, resident or display mode.".into()),
        }
    }
}

pub fn display_tick(tick: u32) -> String {
    if tick == MAX_TICK {
        "24:00".into()
    } else {
        clock((tick * 15) as u16)
    }
}

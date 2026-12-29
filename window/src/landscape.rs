//! Presentation only. No system here can write the town, pick a household for
//! the player, advance a tick or modify one of the routes.
mod camera;
mod data;
mod figures;
#[cfg(test)]
pub(crate) use figures::proof::Portraits;
mod input;
mod marker;
mod motion;
mod profile;
pub(crate) mod roster;
mod scene;
mod sight;
mod sky;
mod terrain;
#[cfg(test)]
mod tests;

use crate::host::{Stage, View};
use bevy::{platform::collections::HashMap, prelude::*};
use data::Catalog;
pub(crate) use motion::Frame;
use terrain::Ground;

pub struct Landscape;

/// The room uses this same camera on layer 1. Outdoor assets use layer 0.
#[derive(Component)]
pub struct FlightCamera;
/// Added to an open HUD menu. Suppresses keyboard and cursor flight controls.
#[derive(Component)]
pub struct Modal;

#[derive(Clone)]
pub struct Roof {
    pub key: String,
    pub homes: Vec<usize>,
    pub job: Option<usize>,
    pub generation: u64,
    pub tag: String,
}

#[derive(Default, Resource)]
pub struct Atlas {
    pub loaded: bool,
    pub error: Option<String>,
    pub picked: Option<Roof>,
    generation: Option<(u64, bool)>,
    scene_seed: Option<u64>,
    root: Option<Entity>,
    surfaces: HashMap<Entity, String>,
    catalog: Catalog,
    ground: Ground,
}

impl Atlas {
    /// Geographic source line for the active city.
    pub fn credits(&self) -> Option<&str> {
        self.catalog.settings.map(|_| self.catalog.credits.as_str())
    }
    pub fn clear(&mut self) {
        self.picked = None;
    }
    pub fn bridge(&self, resident: usize) -> bool {
        self.catalog
            .routes
            .get(resident)
            .is_some_and(|r| r.bridge())
    }
    /// Adjacent tagged edges are one crossing. Include only the visited
    /// part of the street, leaving the real access links intact.
    pub fn spans(
        &self,
        road: &rustcity::RoadTrip,
        end: u64,
    ) -> Result<Vec<(u64, u64)>, &'static str> {
        let mut out: Vec<(u64, u64)> = Vec::new();
        let mut previous = 0;
        for (i, (_, next)) in road.measured_points().skip(1).enumerate() {
            if previous >= end {
                break;
            }
            if self.catalog.segment(road, i)?.bridge() {
                let to = next.min(end);
                if let Some(last) = out.last_mut().filter(|last| last.1 == previous) {
                    last.1 = to;
                } else {
                    out.push((previous, to));
                }
            }
            previous = next;
        }
        Ok(out)
    }
    pub fn caution(&self, resident: usize) -> bool {
        self.catalog
            .routes
            .get(resident)
            .is_some_and(|r| r.caution())
    }

    fn matches(&self, v: &View) -> bool {
        self.generation == Some((v.generation, v.valley))
    }
    fn fail(&mut self, reason: &str) {
        error!("RUSTCITY_SCENE {reason}");
        self.error = Some(reason.to_owned());
        self.loaded = false;
        self.clear();
    }
}

impl Plugin for Landscape {
    fn build(&self, app: &mut App) {
        app.init_resource::<Atlas>()
            .init_resource::<camera::Flight>()
            .init_resource::<motion::Frame>()
            .add_systems(
                Startup,
                (
                    camera::setup,
                    sky::setup,
                    figures::setup,
                    marker::setup,
                    roster::setup,
                ),
            )
            .add_systems(Update, input::read.in_set(Stage::Input))
            .add_systems(
                Update,
                (
                    scene::sync,
                    motion::project,
                    camera::view,
                    (
                        sight::show,
                        figures::show,
                        marker::show,
                        motion::trace,
                        sky::position,
                        roster::enabled,
                    ),
                )
                    .chain()
                    .in_set(Stage::Present),
            )
            .add_systems(Last, roster::count)
            .add_observer(scene::ready);
    }
}

/// Both the active header and the switch button may request a place name.
/// The place label is never interpreted as a file name or a source ID.
pub fn place_label(valley: bool) -> Option<&'static str> {
    let input = crate::inputs::files(valley).ok()?;
    let line = input.labels.lines().next()?;
    profile::Header::read(line, input.city)
        .ok()
        .map(|h| h.place)
}

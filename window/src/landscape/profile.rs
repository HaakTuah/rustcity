//! Version 2 keeps the location, projection and lens with the scene rather than
//! choosing numbers from the world name in the camera or renderer.
pub(super) type Check<T> = Result<T, &'static str>;
pub(super) const BAD_DATA: &str = "Map labels are incomplete. Check the local map files.";
pub(super) const BAD_JOIN: &str =
    "The scene and street plan do not match. Check this city's files.";
use bevy::prelude::*;

pub(super) struct Header<'a> {
    pub place: &'a str,
    pub credits: &'a str,
    pub sites: usize,
    pub nodes: usize,
    pub edges: usize,
    pub settings: Settings,
}

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub roads: bool,
    pub extent: f32,
    pub radius: f32,
    pub ceiling: f32,
    pub clearance: f32,
    pub eye: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub far: f32,
    pub haze_start: f32,
    pub haze_end: f32,
}

fn label(text: &str, limit: usize) -> Check<&str> {
    if text.trim() != text
        || text.chars().count() > limit
        || !text.chars().any(char::is_alphabetic)
        || !text
            .chars()
            .all(|ch| ch.is_alphanumeric() || " -.,'’·©".contains(ch))
    {
        return Err(BAD_DATA);
    }
    Ok(text)
}

fn count(text: &str, limit: usize) -> Check<usize> {
    text.parse::<usize>()
        .ok()
        .filter(|v| (1..=limit).contains(v) && v.to_string() == text)
        .ok_or(BAD_DATA)
}

fn value(text: &str) -> Check<f32> {
    text.parse::<f32>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or(BAD_DATA)
}

impl<'a> Header<'a> {
    pub fn read(line: &'a str, city: &str) -> Check<Self> {
        if line.len() > 768 {
            return Err(BAD_DATA);
        }
        let fields: Vec<_> = line.split('\t').collect();
        let [
            "rustcity-land",
            "2",
            world,
            place,
            credits,
            sites,
            nodes,
            edges,
            layout,
            extent,
            radius,
            ceiling,
            clearance,
            ex,
            ey,
            ez,
            tx,
            ty,
            tz,
            fov,
            far,
            haze_start,
            haze_end,
        ] = fields.as_slice()
        else {
            return Err(BAD_DATA);
        };
        if *world != city {
            return Err(BAD_JOIN);
        }
        let settings = Settings {
            roads: match *layout {
                "combined" => false,
                "separate" => true,
                _ => return Err(BAD_DATA),
            },
            extent: value(extent)?,
            radius: value(radius)?,
            ceiling: value(ceiling)?,
            clearance: value(clearance)?,
            eye: Vec3::new(value(ex)?, value(ey)?, value(ez)?),
            target: Vec3::new(value(tx)?, value(ty)?, value(tz)?),
            fov: value(fov)?.to_radians(),
            far: value(far)?,
            haze_start: value(haze_start)?,
            haze_end: value(haze_end)?,
        };
        settings.validate()?;
        Ok(Header {
            place: label(place, 32)?,
            credits: label(credits, 160)?,
            sites: count(sites, 5_000)?,
            nodes: count(nodes, 20_000)?,
            edges: count(edges, 40_000)?,
            settings,
        })
    }
}

impl Settings {
    fn validate(&self) -> Check<()> {
        // The largest region permitted by the simulation's local metre frame
        // also bounds the size of the terrain index.
        if !(1.0..=100_000.).contains(&self.extent)
            || !(1.0..=self.extent).contains(&self.radius)
            || !(0.2..=50.).contains(&self.clearance)
            || !(self.clearance..=self.extent).contains(&self.ceiling)
            || !(20.0_f32.to_radians()..=110.0_f32.to_radians()).contains(&self.fov)
            || !(self.ceiling..=500_000.).contains(&self.far)
            || self.haze_start < 0.
            || self.haze_end <= self.haze_start
            || self.haze_end > self.far
        {
            return Err(BAD_DATA);
        }
        if self.eye.xz().abs().max_element() > self.radius
            || self.target.xz().abs().max_element() > self.radius
            || !(self.clearance..=self.ceiling).contains(&self.eye.y)
            || !(0.0..=self.ceiling).contains(&self.target.y)
            || self.eye.xz().distance(self.target.xz()) < 0.1
            || self.eye.distance(self.target) >= self.far
        {
            return Err(BAD_DATA);
        }
        Ok(())
    }
}

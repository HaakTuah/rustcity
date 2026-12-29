//! Vertical queries on the original triangles, including combined or separate
//! road surfaces and the supplied water plane.
//! The camera collides with roofs, the pedestrians travel underneath them.
use super::{
    data::{Check, Site},
    profile::Settings,
};
use bevy::{platform::collections::HashMap, prelude::*};

const BAD_SURFACE: &str = "Terrain or buildings could not be read. Check this city's 3D model.";
type Triangle = [Vec3; 3];

// Keep one copy of the face and small indices per tile. Coverage is sparse
// along coastlines, where the supplied water plane needs no index.
#[derive(Default)]
struct Surface {
    faces: Vec<Triangle>,
    bounds: Vec3,
    tiles: HashMap<IVec2, Vec<u32>>,
    references: usize,
}

impl Surface {
    fn cell(point: Vec2) -> IVec2 {
        (point / 48.).floor().as_ivec2()
    }

    fn insert(&mut self, face: Triangle) -> Check<()> {
        let [a, b, c] = face;
        let bottom = a.min(b).min(c);
        let top = a.max(b).max(c);
        let min = Self::cell(bottom.xz());
        let max = Self::cell(top.xz());
        self.bounds = self.bounds.max(bottom.abs()).max(top.abs());
        let span = max - min;
        if span.max_element() > 32 || self.faces.len() >= 700_000 {
            return Err(BAD_SURFACE);
        }
        self.references += ((span.x + 1) * (span.y + 1)) as usize;
        if self.references > 4_000_000 {
            return Err(BAD_SURFACE);
        }
        let id = self.faces.len() as u32;
        self.faces.push(face);
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                self.tiles.entry(IVec2::new(x, y)).or_default().push(id);
            }
        }
        Ok(())
    }

    fn height(&self, point: Vec2) -> Option<f32> {
        self.tiles
            .get(&Self::cell(point))?
            .iter()
            .filter_map(|&i| sample(self.faces[i as usize], point))
            .reduce(f32::max)
    }
}

// The barycentric coordinates of an east/south point on the projected
// triangle also interpolate its exact Y. Reject vertical faces and misses.
fn sample([a, b, c]: Triangle, point: Vec2) -> Option<f32> {
    let (u, v, q) = (b - a, c - a, point - a.xz());
    let area = u.xz().perp_dot(v.xz());
    if area.abs() < 1e-6 {
        return None;
    }
    let i = q.perp_dot(v.xz()) / area;
    let j = u.xz().perp_dot(q) / area;
    (i >= -0.00001 && j >= -0.00001 && i + j <= 1.00001).then_some(a.y + i * u.y + j * v.y)
}

#[derive(Default)]
pub(super) struct Ground {
    land: Surface,
    buildings: Surface,
    sea: Option<f32>,
}

fn vertices(mesh: &Mesh) -> Check<&[[[f32; 3]; 3]]> {
    let vertices = mesh
        .try_attribute(Mesh::ATTRIBUTE_POSITION)
        .ok()
        .and_then(|p| p.as_float3())
        .ok_or(BAD_SURFACE)?;
    let (faces, rest) = vertices.as_chunks::<3>();
    if !rest.is_empty()
        || faces.is_empty()
        || !mesh.contains_attribute(Mesh::ATTRIBUTE_COLOR)
        || mesh.try_indices().is_ok()
        || mesh.primitive_topology() != bevy::mesh::PrimitiveTopology::TriangleList
        || vertices
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() > 100_000.)
    {
        return Err(BAD_SURFACE);
    }
    Ok(faces)
}

fn sea_height(faces: &[[[f32; 3]; 3]], extent: f32) -> Check<f32> {
    if faces.len() != 2 {
        return Err(BAD_SURFACE);
    }
    let sea = faces[0][0][1];
    let mut shared = 0b1111u8;
    for face in faces {
        let mut corners = 0u8;
        for &[x, y, z] in face {
            if y != sea || x.abs() != extent || z.abs() != extent {
                return Err(BAD_SURFACE);
            }
            corners |= 1 << (u8::from(x > 0.) + 2 * u8::from(z > 0.));
        }
        if corners.count_ones() != 3 {
            return Err(BAD_SURFACE);
        }
        shared &= corners;
    }
    // Sharing an outside edge would leave a gap and cover another area twice.
    if !matches!(shared, 0b1001 | 0b0110) {
        return Err(BAD_SURFACE);
    }
    Ok(sea)
}

impl Ground {
    pub fn water(&mut self, mesh: &Mesh, extent: f32) -> Check<()> {
        self.sea = Some(sea_height(vertices(mesh)?, extent)?);
        Ok(())
    }

    pub fn validate(&self, config: Settings) -> Check<()> {
        let sea = self.sea.ok_or(BAD_SURFACE)?;
        let bounds = self.land.bounds.max(self.buildings.bounds);
        if bounds.max_element() > config.extent
            || bounds.y.max(sea) + config.clearance > config.ceiling
            || self.clearance(config.eye.xz()) + config.clearance > config.eye.y
        {
            return Err(BAD_SURFACE);
        }
        Ok(())
    }

    pub fn terrain(&mut self, mesh: &Mesh) -> Check<()> {
        for face in vertices(mesh)? {
            self.land.insert(face.map(Vec3::from))?;
        }
        Ok(())
    }

    pub fn building(&mut self, mesh: &Mesh, site: &mut Site) -> Check<()> {
        let mut middle: Option<f32> = None;
        let mut widest = 0.;
        let mut peak = None;
        for face in vertices(mesh)? {
            let tri = face.map(|p| Vec3::from(p) + site.origin);
            let [a, b, c] = tri;
            self.buildings.insert(tri)?;
            site.radius = tri
                .iter()
                .map(|v| v.xz().distance(site.origin.xz()))
                .fold(site.radius, f32::max);
            if let Some(h) = sample(tri, site.origin.xz()) {
                middle = Some(middle.map_or(h, |old| old.max(h)));
            }
            // For a courtyard or irregular footprint the centroid can be
            // outside. Put its marker inside the broadest projected face.
            let area = (b - a).cross(c - a).y.abs();
            if area > widest {
                widest = area;
                peak = Some((a + b + c) / 3.);
            }
        }
        site.peak = middle
            .map(|y| site.origin.with_y(y))
            .or(peak)
            .ok_or(BAD_SURFACE)?;
        Ok(())
    }

    pub fn position(&self, p: Vec2) -> Vec3 {
        let sea = self.sea.expect("scene validation requires the water plane");
        let y = self.land.height(p).map_or(sea, |h| sea.max(h));
        Vec3::new(p.x, y, p.y)
    }

    pub fn clearance(&self, p: Vec2) -> f32 {
        let land = self.position(p).y;
        self.buildings.height(p).map_or(land, |h| h.max(land))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_must_cover_the_declared_area_once() {
        let a = [-2., 1., -2.];
        let b = [2., 1., -2.];
        let c = [2., 1., 2.];
        let d = [-2., 1., 2.];
        let plane = [[a, b, c], [a, c, d]];
        assert_eq!(sea_height(&plane, 2.), Ok(1.));
        assert_eq!(sea_height(&[[a, b, d], [b, c, d]], 2.), Ok(1.));
        assert!(sea_height(&plane, 3.).is_err());
        assert!(sea_height(&[[a, b, c], [a, b, d]], 2.).is_err());
        assert!(sea_height(&[[a, a, c], [a, c, d]], 2.).is_err());
        assert!(sea_height(&[[a, b, c]], 2.).is_err());
        assert!(sea_height(&[[a, b, c], [a, c, [-2., 0., 2.]]], 2.).is_err());
    }

    #[test]
    fn a_real_deck_beats_dry_ground_and_a_roof_only_raises_the_camera() {
        let mut ground = Ground {
            sea: Some(0.),
            ..default()
        };
        let tri = [
            Vec3::new(-1., 1., 0.),
            Vec3::new(1., 2., 0.),
            Vec3::new(-1., 1., 2.),
        ];
        ground.land.insert(tri).unwrap();
        ground.land.insert(tri.map(|p| p + Vec3::Y)).unwrap();
        ground
            .buildings
            .insert(tri.map(|p| p + 6. * Vec3::Y))
            .unwrap();
        assert_eq!(ground.position(Vec2::new(0., 0.5)).y, 2.5);
        assert_eq!(ground.clearance(Vec2::new(0., 0.5)), 7.5);
        assert_eq!(ground.position(Vec2::new(1., 1.)).y, 0.);
        assert!(sample([Vec3::ZERO, Vec3::X, Vec3::Y], Vec2::ZERO).is_none());
    }
}

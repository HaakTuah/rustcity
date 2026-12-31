//! One visible cutaway. Reuse the meshes and change only its own paints.
use super::*;
use crate::wardrobe::style;

// Cabinetry, walls, woven rug, piping. All households keep the walkable floor.
const FABRICS: [[u32; 4]; 6] = [
    [SEA, SAGE, RED, SALMON],
    [0x47578b, 0xb5c9de, 0xc77831, 0xffc663],
    [0x486555, 0xaaad83, 0x8c333d, 0xf88166],
    [0x884046, 0xeac199, 0x247379, 0x94c7c1],
    [0x36576d, 0x9dbec3, 0xb3395f, 0xec90ac],
    [0x655281, 0xd9bcd5, 0x397271, 0xa0dbb2],
];

fn paints(valley: bool, home: usize) -> [u32; 10] {
    let [cabinet, wall, rug, piping] = FABRICS[(home + usize::from(valley) * 3) % FABRICS.len()];
    let a = STYLES[style(valley, home * 2)];
    let b = STYLES[style(valley, home * 2 + 1)];
    [
        cabinet, wall, rug, piping, a.wool, a.band, a.face, b.wool, b.band, b.face,
    ]
}

#[derive(Resource)]
pub(super) struct Paints([Handle<StandardMaterial>; 10]);

pub(super) fn remember(model: &mut Model) {
    let handles = paints(false, 0).map(|rgb| model.palette[&rgb].clone());
    model.commands.insert_resource(Paints(handles));
}

pub(super) fn dress(
    view: Res<View>,
    town: Res<Town>,
    handles: Res<Paints>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut previous: Local<Option<(bool, usize)>>,
) {
    let key = (view.valley, town.0.active());
    if view.screen != Screen::Inside || *previous == Some(key) {
        return;
    }
    for (handle, rgb) in handles.0.iter().zip(paints(key.0, key.1)) {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = colour(rgb);
        }
    }
    *previous = Some(key);
}

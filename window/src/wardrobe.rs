//! Fictional appearances. A resident keeps the same hat at home and outdoors.
//! In the directory, coats instead identify the current activity.
use bevy::prelude::Color;

#[derive(Clone, Copy)]
pub struct Outfit {
    pub wool: u32,
    pub band: u32,
    pub face: u32,
}

pub const STYLES: [Outfit; 4] = [
    Outfit {
        wool: 0x29898e,
        band: 0x98e3cf,
        face: 0xca845c,
    },
    Outfit {
        wool: 0xe14122,
        band: 0xffa771,
        face: 0xf5bd85,
    },
    Outfit {
        wool: 0x5866bd,
        band: 0xc7baf3,
        face: 0x965435,
    },
    Outfit {
        wool: 0xbe3764,
        band: 0xffadc0,
        face: 0xf5a979,
    },
];

pub fn colour(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub fn style(valley: bool, id: usize) -> usize {
    let home = id / 2;
    let offset = if id % 2 == 0 {
        0
    } else {
        1 + (home / STYLES.len()) % (STYLES.len() - 1)
    };
    (home + usize::from(valley) + offset) % STYLES.len()
}

#[test]
fn partners_and_counterparts_are_distinct() {
    for id in 0..500 {
        let island = style(false, id);
        let valley = style(true, id);
        assert_ne!(island, valley);
        assert_ne!(island, style(false, id ^ 1));
        assert_ne!(valley, style(true, id ^ 1));
    }
}

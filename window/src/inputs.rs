//! The entire scene, street graph and plan come from one opt-in local pack.
//! A source-only build cannot create a town. Even tests have to name a fixture.
use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub struct Files {
    pub city: &'static str,
    pub plan: &'static str,
    pub labels: &'static str,
    pub streets: &'static str,
    pub scene: &'static str,
    glb: &'static [u8],
}

#[cfg(not(feature = "local-scenes"))]
pub fn files(_: bool) -> Result<Files, &'static str> {
    Err("This build has no map pack. Build with local-scenes and both complete settlements.")
}

#[cfg(feature = "local-scenes")]
pub fn files(valley: bool) -> Result<Files, &'static str> {
    macro_rules! pack {
        ($city:literal) => {
            Files {
                city: $city,
                plan: include_str!(concat!(env!("RUSTCITY_SCENES"), "/", $city, ".plan")),
                labels: include_str!(concat!(env!("RUSTCITY_SCENES"), "/", $city, ".land")),
                streets: include_str!(concat!(env!("RUSTCITY_SCENES"), "/", $city, ".streets")),
                glb: include_bytes!(concat!(env!("RUSTCITY_SCENES"), "/", $city, ".glb")),
                scene: concat!("embedded://rustcity_window/maps/", $city, ".glb"),
            }
        };
    }
    Ok(if valley {
        pack!("LongyearCity")
    } else {
        pack!("RustCity")
    })
}

pub fn install(app: &mut App) {
    let embedded = app.world().resource::<EmbeddedAssetRegistry>();
    let add = |name: &str, bytes: &'static [u8]| {
        embedded.insert_asset(PathBuf::new(), Path::new(name), bytes);
    };
    add(
        "rustcity_window/fonts/DMSans.ttf",
        include_bytes!("../../play/assets/DMSans.ttf"),
    );
    add(
        "rustcity_window/fonts/Jersey10-Regular.ttf",
        include_bytes!("../../play/assets/Jersey10-Regular.ttf"),
    );
    for pack in [files(false), files(true)].into_iter().flatten() {
        add(
            pack.scene
                .strip_prefix("embedded://")
                .expect("fixed embedded path"),
            pack.glb,
        );
    }
}

#[cfg(all(test, not(feature = "local-scenes")))]
#[test]
fn missing_pack_refuses_to_start_both_cities() {
    for valley in [false, true] {
        assert!(files(valley).is_err());
        assert!(crate::host::Town::open(valley).is_err());
        assert!(crate::landscape::place_label(valley).is_none());
    }
}

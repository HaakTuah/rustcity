//! Terminal-only save slots. Never overwrite an existing path or follow a supplied filename.
use rustcity::{Game, MAX_SAVE_BYTES};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;

fn name(slot: &str) -> Result<PathBuf, String> {
    if !matches!(slot.as_bytes(), [b'0'..=b'9']) {
        return Err("Choose a single save slot from 0 to 9.".into());
    }
    Ok(PathBuf::from(format!("rustcity-{slot}.rct")))
}

pub fn save(game: &Game, slot: &str) -> Result<(), String> {
    let bytes = game.save();
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(name(slot)?)
        .map_err(|_| "Choose an empty slot in a writable directory.")?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| "Save incomplete. Check free space and choose another slot.")?;
    Ok(())
}

pub fn load(slot: &str) -> Result<Game, String> {
    let path = name(slot)?;
    let invalid = "Choose a readable slot containing a regular town save.";
    let info = fs::symlink_metadata(&path).map_err(|_| invalid)?;
    if !info.is_file() || info.len() > MAX_SAVE_BYTES as u64 {
        return Err(invalid.into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take((MAX_SAVE_BYTES + 1) as u64).read_to_end(&mut bytes))
        .map_err(|_| invalid)?;
    Game::load(&bytes)
}

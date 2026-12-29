//! One explicit local save per city. Switching cities never overwrites a save.
use rustcity::play::MAX_SESSION_BYTES;

fn slot(valley: bool) -> &'static str {
    if valley {
        "rustcity-valley.play"
    } else {
        "rustcity-island.play"
    }
}

const CHANGED: &str = "The save changed. Open the prompt again to review it.";

/// One use. Keep the exact bytes shown in the prompt, including absence.
/// The checkpoint header alone cannot tell two histories apart.
pub struct Preview {
    valley: bool,
    path: String,
    pub text: Result<Option<String>, String>,
}

impl Preview {
    pub fn read(valley: bool) -> Self {
        Self::at(valley, slot(valley))
    }

    fn at(valley: bool, path: &str) -> Self {
        Self {
            valley,
            path: path.to_owned(),
            text: find(path),
        }
    }

    #[cfg(all(test, feature = "local-scenes", target_family = "unix"))]
    pub(crate) fn isolated(valley: bool, directory: &std::path::Path) -> Self {
        Self::at(valley, directory.join(slot(valley)).to_str().unwrap())
    }

    pub fn save(self, valley: bool, text: &str) -> Result<(), String> {
        if text.len() > MAX_SESSION_BYTES {
            return Err("This save is too large.".into());
        }
        if self.valley != valley {
            return Err(CHANGED.into());
        }
        platform::write(&self.path, text, self.text?.as_deref())
    }

    pub fn load(self, valley: bool) -> Result<String, String> {
        let expected = self.text?;
        if self.valley != valley || find(&self.path)? != expected {
            return Err(CHANGED.into());
        }
        expected.ok_or_else(|| "No save here yet. Save this town first.".into())
    }
}

/// Only absence means an empty slot. A read failure must never suggest a new save.
fn find(path: &str) -> Result<Option<String>, String> {
    let text = platform::read(path)?;
    if text.as_ref().is_some_and(|s| s.len() > MAX_SESSION_BYTES) {
        return Err("This save is too large. Open a different save.".into());
    }
    Ok(text)
}

#[cfg(target_arch = "wasm32")]
mod platform {
    const UNAVAILABLE: &str = "Allow local site storage to save and load this town.";

    fn local() -> Result<web_sys::Storage, String> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or_else(|| UNAVAILABLE.into())
    }

    pub fn write(key: &str, text: &str, expected: Option<&str>) -> Result<(), String> {
        // Local storage has no atomic compare-and-set. Check synchronously
        // immediately before writing. Never rely on receiving a storage event.
        let store = local()?;
        if store.get_item(key).map_err(|_| UNAVAILABLE)?.as_deref() != expected {
            return Err(super::CHANGED.into());
        }
        store
            .set_item(key, text)
            .map_err(|_| "Could not save. Check free space and site storage.".into())
    }

    pub fn read(key: &str) -> Result<Option<String>, String> {
        local()?.get_item(key).map_err(|_| UNAVAILABLE.into())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::MAX_SESSION_BYTES;
    use std::{
        fs::{self, File, OpenOptions},
        io::{self, Read, Write},
        path::Path,
    };

    const WRITE: &str = "Could not save. Check folder permissions and free space.";
    const READ: &str = "Could not open the save. Check the file and try again.";

    pub fn write(path: &str, text: &str, expected: Option<&str>) -> Result<(), String> {
        // The Linux client serializes writers in the save directory. The
        // directory must be private to the player, as must the saves.
        #[cfg(target_os = "linux")]
        let _guard = {
            let folder = Path::new(path)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let guard = File::open(folder).map_err(|_| WRITE)?;
            guard.try_lock().map_err(|_| super::CHANGED)?;
            guard
        };
        if read(path)?.as_deref() != expected {
            return Err(super::CHANGED.into());
        }
        let tmp = Path::new(path).with_extension(format!("{}.tmp", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut f = options.open(&tmp).map_err(|_| WRITE)?;
        let flush = f.write_all(text.as_bytes()).and_then(|_| f.sync_all());
        drop(f);
        let finished = flush.and_then(|_| {
            if expected.is_none() {
                // Installing the first checkpoint must never replace a file.
                fs::hard_link(&tmp, path)?;
                let _ = fs::remove_file(&tmp);
                Ok(())
            } else {
                fs::rename(&tmp, path)
            }
        });
        if finished.is_err() {
            let _ = fs::remove_file(tmp);
            return Err(WRITE.into());
        }
        Ok(())
    }

    pub fn read(path: &str) -> Result<Option<String>, String> {
        let meta = match fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(READ.into()),
        };
        if !meta.is_file() || meta.len() > MAX_SESSION_BYTES as u64 {
            return Err("Use a regular RustCity save within the size limit.".into());
        }
        let file = File::open(path).map_err(|_| READ)?;
        let mut text = String::new();
        file.take(MAX_SESSION_BYTES as u64 + 1)
            .read_to_string(&mut text)
            .map_err(|_| READ)?;
        Ok(Some(text))
    }
}

#[cfg(all(test, target_family = "unix"))]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };

    #[test]
    fn private_slot_replaces_only_regular_files_and_refuses_links() {
        assert_ne!(slot(false), slot(true));
        let dir = std::env::temp_dir().join(format!("rustcity-storage-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join(slot(false));
        let path = file.to_str().unwrap();
        assert_eq!(platform::read(path).unwrap(), None);
        platform::write(path, "one", None).unwrap();
        assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
        assert!(platform::write(path, "stale", None).is_err());
        assert_eq!(platform::read(path).unwrap().as_deref(), Some("one"));
        platform::write(path, "two", Some("one")).unwrap();
        assert!(platform::write(path, "stale", Some("one")).is_err());
        assert_eq!(platform::read(path).unwrap().as_deref(), Some("two"));
        let link = dir.join(slot(true));
        symlink(&file, &link).unwrap();
        assert!(platform::write(link.to_str().unwrap(), "no", Some("two")).is_err());
        assert!(platform::read(link.to_str().unwrap()).is_err());
        assert_eq!(platform::read(path).unwrap().as_deref(), Some("two"));
        fs::write(path, vec![0; MAX_SESSION_BYTES + 1]).unwrap();
        assert!(platform::read(path).is_err());
        assert!(platform::read(dir.to_str().unwrap()).is_err());
        fs::remove_file(link).unwrap();
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

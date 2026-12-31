//! A replayable command in, a read-only UTF-8 response out. There are no imports
//! from the host, filesystem, network, random number generator or clock.
use super::*;
use std::cell::RefCell;

thread_local! {
    static GAME: RefCell<Option<Week>> = const { RefCell::new(None) };
    static BUFFER: RefCell<String> = const { RefCell::new(String::new()) };
}

fn dispatch(op: u32, a: u32, b: u32, c: u32) -> Result<String, String> {
    GAME.with(|slot| {
        let mut active = slot.borrow_mut();
        if op == 0 {
            if a > 1 {
                return Err("Choose a town.".into());
            }
            let layout = if a == 0 {
                Map::RustCity
            } else {
                Map::LongyearCity
            };
            *active = Some(Week::new(layout, b, c as usize)?);
        }
        let week = active.as_mut().ok_or("Start a week.")?;
        match op {
            0 | 10 => (),
            11 => return Ok(week.district()),
            12 => return week.jobs(a as usize, b as usize),
            13 => return Ok(format!("{:?}", week.fingerprint())),
            14 => return Ok(format!("{:?}", week.game.save())),
            15 => {
                return Ok(format!(
                    "{:?}",
                    week.days
                        .get(a as usize)
                        .ok_or("Choose a played day.")?
                        .minutes
                ))
            }
            _ => week.apply(op, a)?,
        }
        Ok(week.snapshot())
    })
}

#[no_mangle]
pub extern "C" fn rc_command(op: u32, a: u32, b: u32, c: u32) -> *const u8 {
    let value = dispatch(op, a, b, c).unwrap_or_else(|e| format!(r#"{{"error":{e:?}}}"#));
    BUFFER.with(|cell| {
        *cell.borrow_mut() = value;
        cell.borrow().as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn rc_len() -> usize {
    BUFFER.with(|b| b.borrow().len())
}

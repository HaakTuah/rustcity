//! A home can favour one shared goal. People still make separate proposals.
use super::{Activity, Game, Routines, Stage};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Priority {
    #[default]
    Personal,
    Together,
    Breakfast,
}

impl Priority {
    // Comparable to one basic incentive to pack. A stronger need or the
    // deadline can win. This only scores choices that are already feasible.
    pub(super) fn weight(self, activity: Activity) -> i32 {
        match (self, activity) {
            (Self::Together, Activity::Talk) | (Self::Breakfast, Activity::Breakfast) => 54,
            _ => 0,
        }
    }
}

impl Routines {
    pub fn priority(&self, home: usize) -> Option<Priority> {
        self.priorities.get(home).copied()
    }

    pub(crate) fn has_priorities(&self) -> bool {
        self.priorities.iter().any(|&p| p != Priority::Personal)
    }
}

impl Game {
    /// A standing aim for future decisions. It never interrupts an activity,
    /// spends money, changes a departure promise or assigns a workplace slot.
    pub fn set_priority(&mut self, aim: Priority) -> Result<(), String> {
        let w = &mut self.world;
        if w.tick >= crate::MAX_TICK {
            return Err("The 28-day experiment has ended.".into());
        }
        let life = w
            .routines
            .as_mut()
            .filter(|r| r.stage == Stage::Context && w.streets.is_some())
            .ok_or("Household priorities need a routed town with full routines.")?;
        let current = &mut life.priorities[self.active];
        if *current == aim {
            return Err("This is already the household priority.".into());
        }
        *current = aim;
        Ok(())
    }
}

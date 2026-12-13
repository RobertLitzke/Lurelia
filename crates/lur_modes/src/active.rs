//! The mode being played, as one mode in particular. Everything modes share
//! goes through `Activity`. The few places that are about one game and say
//! so (the sound of a match, the headless tools, the race bench) ask here,
//! so that nothing in the modes has to name another.

use crate::modes::Activity;
use crate::race::Race;
use crate::shooter::Shooter;

impl dyn Activity {
    pub fn shooter(&self) -> Option<&Shooter> {
        self.as_any().downcast_ref()
    }

    pub fn shooter_mut(&mut self) -> Option<&mut Shooter> {
        self.as_any_mut().downcast_mut()
    }

    pub fn race(&self) -> Option<&Race> {
        self.as_any().downcast_ref()
    }

    pub fn race_mut(&mut self) -> Option<&mut Race> {
        self.as_any_mut().downcast_mut()
    }
}

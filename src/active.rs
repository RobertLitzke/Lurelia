//! The mode being played. Everything modes share goes through `Activity`,
//! which this stands in for. The app also has to know about particular modes
//! (a race is handed the ride, and the sound and the tools read a match), and
//! asks for those here, so that nothing in the modes has to name another.

use crate::modes::Activity;
use crate::race::Race;
use crate::screenshot::Screenshot;
use crate::shooter::Shooter;
use crate::vehicle::Vehicle;
use std::ops::{Deref, DerefMut};

/// There is no mode for exploring: that is when there is none of these.
pub enum ActiveMode {
    Race(Box<Race>),
    Shooter(Box<Shooter>),
    Screenshot(Screenshot),
}

impl Deref for ActiveMode {
    type Target = dyn Activity;

    fn deref(&self) -> &Self::Target {
        match self {
            ActiveMode::Race(r) => &**r,
            ActiveMode::Shooter(s) => &**s,
            ActiveMode::Screenshot(s) => s,
        }
    }
}

impl DerefMut for ActiveMode {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            ActiveMode::Race(r) => &mut **r,
            ActiveMode::Shooter(s) => &mut **s,
            ActiveMode::Screenshot(s) => s,
        }
    }
}

impl ActiveMode {
    pub fn shooter(&self) -> Option<&Shooter> {
        match self {
            ActiveMode::Shooter(s) => Some(s),
            _ => None,
        }
    }

    pub fn shooter_mut(&mut self) -> Option<&mut Shooter> {
        match self {
            ActiveMode::Shooter(s) => Some(s),
            _ => None,
        }
    }

    pub fn race_mut(&mut self) -> Option<&mut Race> {
        match self {
            ActiveMode::Race(r) => Some(r),
            _ => None,
        }
    }

    /// Calls `f` with each car the mode drives itself (a race's rivals).
    pub fn each_race_kart(&self, f: &mut dyn FnMut(usize, &Vehicle)) {
        if let ActiveMode::Race(r) = self {
            r.each_race_kart(f);
        }
    }
}

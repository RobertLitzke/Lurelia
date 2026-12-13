//! Small helpers that any game could use. Every other crate may use this one,
//! so a change here rebuilds everything: keep it small and stable, with no
//! game state and no game's own rules.

pub mod alloc;
pub mod knob;
pub mod noise;
pub mod pacing;
pub mod sunpath;
pub mod trace;
pub mod util;

//! Lurelia's games: what a mode is (`modes`), the race, the shooter with its
//! zombie round, and the juice layer. Modes don't name each other. The app's
//! `ActiveMode` holds whichever one is being played.

pub mod cup;
pub mod juice;
pub mod modes;
pub mod race;
pub mod shooter;

// Short names, so `crate::world` works here as it does in the game.
use lur_base::util;
use lur_play::{anim, brain, combat, creatures, entities, feel, fx, models, physics, player, ride, rig, vehicle, weapon_kit, world_parts};
use lur_world::{defs, library, noises, world};

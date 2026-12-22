//! What moves in Lurelia's worlds, for any way of playing them: creatures
//! and how they behave, the player and what they ride, vehicles, bots'
//! brains, guns and their damage, particles, and a world's moving parts.
//! There is no drawing here, only the data to draw (`lur_world::world::drawn`).

pub mod anim;
pub mod brain;
pub mod combat;
pub mod creatures;
pub mod entities;
pub mod feel;
pub mod folk;
pub mod fx;
pub mod htn;
pub mod items;
pub mod models;
pub mod physics;
pub mod platforms;
pub mod player;
pub mod portals;
pub mod ride;
pub mod rig;
pub mod tune;
pub mod vehicle;
pub mod weapon_kit;
pub mod world_parts;
pub mod worldmodels;

// Short names, so `crate::world` works here as it does in the game.
use lur_base::util;
use lur_world::{defs, inherit, library, mesh, noises, stream, variety, world, worldload};

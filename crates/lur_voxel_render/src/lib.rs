//! Lurelia's renderer, built on `lur_render`: voxel terrain, creatures,
//! plants and water, daylight, and the post effects. It draws what the world
//! layer's plain data says (`lur_world::world::drawn`) and knows nothing of
//! the animals, vehicles or modes that data came from.

pub mod render;

// Short names, so `crate::world` works here as it does in the game.
use lur_base::{sunpath, util};
use lur_world::{creatures, library, mesh, stream, world};

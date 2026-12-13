//! Lurelia's worlds: the shared library, worlds built from their written
//! histories, and the voxels they are made of, with meshing and streaming.
//! Also the clock, the weather and the seasons, and the plain data that code
//! in the layers above shares: content definitions (`defs`), what can be
//! heard (`noises`) and what is drawn (`world::drawn`). There is no GPU code.

pub mod creatures;
pub mod defaults;
pub mod defs;
#[cfg(any(test, feature = "testing"))]
pub mod fixture;
pub mod inherit;
pub mod library;
pub mod mesh;
pub mod noises;
pub mod stream;
pub mod variety;
pub mod world;
pub mod worldload;

// Short names, so `crate::util` works here as it does in the game.
use lur_base::{sunpath, util};

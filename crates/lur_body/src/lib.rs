//! Bodies, apart from how they are drawn or made. A body is bones, each a
//! joint and a few points on its outside, given in metres. Lurelia's animals
//! are made from voxel models (lur_play's `anim::limp` turns their rigs into
//! bones); a game with ordinary meshes gives its own.

pub mod limp;

pub use limp::{BoneIn, Limp, Point, STEP};

//! The world: voxel storage, materials, and the generators that fill them.

/// The prevailing wind, a unit vector on the ground plane (x, z): toward the
/// east and a little south. The glider's ridge lift and the swaying grass both
/// use it.
pub const WIND: glam::Vec2 = glam::Vec2::new(0.944, 0.33);

pub mod atlas;
pub mod aurora;
pub mod bones;
pub mod cache;
pub mod canopy;
pub mod cave;
pub mod cave_bays;
pub mod cave_plan;
pub mod chronicle;
pub mod cloth;
pub mod city;
pub mod dwelling;
pub mod crossing;
pub mod clock;
pub mod damp;
pub mod facts;
pub mod falls;
pub mod far;
pub mod drawn;
pub mod fields;
pub mod flora;
pub mod gen;
pub mod grade;
pub mod ground;
pub mod glow;
pub mod gravity;
pub mod lightning;
pub mod live;
pub mod material;
pub mod look;
pub mod matlib;
pub mod moss;
pub mod named;
pub use lur_base::noise;
pub mod places;
pub mod plates;
pub mod polish;
pub mod rivers;
pub mod route;
pub mod overgrow;
pub mod ruin;
pub mod seam;
pub mod season;
pub mod shape;
pub mod realm_map;
pub mod site;
pub mod spec;
pub mod stamp;
pub mod store;
pub mod surf;
pub mod substance;
pub mod surface;
pub mod survey;
pub mod tide;
pub mod tiles;
pub mod town;
pub mod weather;
pub mod wet;

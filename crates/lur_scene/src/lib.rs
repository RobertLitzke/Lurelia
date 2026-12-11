//! Plain data that says what to draw. Game code makes it and the renderer
//! reads it. There is no GPU code here, and nothing that only one game needs.

pub mod camera;
pub mod font;
pub mod lamps;
pub mod light;
pub mod mesh;
pub mod overlay;
pub mod particles;

pub use camera::{Camera, Lens, Ray};
pub use light::{Air, Sun};
pub use mesh::{Instance, MeshData, Vertex};

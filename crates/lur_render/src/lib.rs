//! The renderer that any game can use. It knows nothing of voxels, creatures
//! or game modes.
//!
//! A frame is drawn by `Feature`s: each draws what it has in fixed, ordered
//! `Step`s (`pass`). What they share is here: the GPU device (`gpu`), the
//! frame's own numbers (`frame`), shadow maps (`shadow`), the textures drawn
//! into (`targets`), ordinary meshes (`mesh`) and the HUD (`hud`).
//!
//! The shaders' bind groups:
//!
//! | Group | Main pass | Shadow pass |
//! |---|---|---|
//! | 0 | the frame's numbers, and any more the game adds after them | the same |
//! | 1 | the shadow maps | the map's matrix |
//! | 2 | the game's own data, such as Lurelia's voxels | the same |
//! | 3 | one feature's own data | the same |
//!
//! A game can put these together itself, as Lurelia does with its own sky,
//! light and post effects. `SceneRenderer` is all of them put together in a
//! plain way, for a game that needs nothing special.

pub mod alloc;
pub mod bloom;
pub mod cull;
pub mod frame;
pub mod gpu;
pub mod hud;
pub mod mesh;
pub mod occlusion;
pub mod particles;
pub mod pass;
pub mod prof;
pub mod scene;
pub mod shaders;
pub mod shadow;
pub mod targets;

pub use frame::Frame;
pub use gpu::{Gpu, DEPTH, HDR};
pub use hud::HudPass;
pub use mesh::{Lighting, MeshId, Meshes};
pub use pass::{draw_main, draw_shadows, Feature, Step};
pub use scene::{SceneRenderer, SceneStats, SceneView};
pub use shadow::{ShadowJob, ShadowMaps, ShadowView};
pub use targets::SceneTargets;

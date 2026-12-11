//! What goes over the picture: text and shapes (`hud`, `font`), and the menus
//! and forms made of them (`widgets`, `form`). It makes a list of things to
//! draw, and a renderer draws it. An app gives each line a choice of its own
//! type and decides what picking it does.

pub use lur_scene::font;
pub mod form;
pub mod hud;
pub mod readouts;
pub mod widgets;

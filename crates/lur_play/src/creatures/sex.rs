//! Each individual's sex, rolled once when it is first dressed
//! (spawn.rs `roll_morphs`) and held in a `Sex` component. It is
//! shown in the crosshair readout, displays can ask for one or the other
//! (creatures/display), and a creature's `forms` may draw them with different
//! models (Species::model_for).

// The type is in lur_world, because library entries name a sex
// (`MemberDef::sex`, `CallDef::sex`) and are read there.
pub use lur_world::creatures::sex::Sex;

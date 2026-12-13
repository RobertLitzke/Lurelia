//! Each individual's sex, rolled once when it is first dressed (lur_play's
//! creatures/spawn.rs `roll_morphs`) and held in a `Sex` component. It is
//! shown in the crosshair readout, displays and calls can ask for one or the
//! other (`MemberDef::sex`, `CallDef::sex`), and a creature's `forms` may
//! draw them with different models (Species::model_for).

crate::util::named! {
    pub enum Sex {
        Female = "female",
        Male = "male",
    }
}

impl Sex {
    /// Even odds from a hash of the individual.
    pub fn roll(seed: u32) -> Sex {
        if crate::world::noise::hash32(seed ^ 0x5e75_1c0d) & 1 == 0 {
            Sex::Female
        } else {
            Sex::Male
        }
    }
}

//! What an animal's entry and the ground say about it: the hours it keeps,
//! its ages, what a plant affords it, and the signs it leaves. The animals
//! themselves are in lur_play's `creatures`, which has these modules too.
//!
//! They are under this name because the world's survey uses
//! `crate::creatures::affordance` and `crate::creatures::sign`, and a change
//! to the survey's code, even to a path, makes every shipped survey out of
//! date.

pub mod affordance;
pub mod age;
pub mod diel;
pub mod sex;
pub mod sign;

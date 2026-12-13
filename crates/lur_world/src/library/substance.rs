//! Substances (`library/substances/`): what a material is made of, read
//! when something breaks, digs or wears it, never while it is drawn. A
//! substance names its materials outright (`materials`) or by a fragment of
//! their names (`match`); every other material falls to a substance by how
//! it drives (`world/substance.rs`). The numbers are looked up per voxel at
//! the moment it is edited or decided, from a small table per material
//! (`world/matlib.rs`), so nothing is stored per voxel.

use super::*;

#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
pub struct SubstanceDef {
    pub name: String,
    #[serde(default = "default_version")]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub version: u32,
    #[serde(default)]
    #[allow(dead_code)] // read by tools/libfmt.py
    pub introduced_by: String,
    /// How hard it is to dig or break, against packed soil at 1. A blow of
    /// a given force takes a ball of it whose radius goes as the cube root
    /// of force over hardness, never more than the blow's own (a shovel is
    /// force 1, a blast 4).
    #[serde(default = "crate::defaults::one")]
    pub hardness: f32,
    /// Nothing digs, blasts or bores it: arena stands, the bedrock of a
    /// map that must keep its shape.
    #[serde(default)]
    pub unbreakable: bool,
    /// How fast it weathers in a ruin, against timber at 1: how far a wall
    /// of it crumbles down from the top for the same age and climate.
    #[serde(default = "crate::defaults::one")]
    pub weathering: f32,
    /// Materials that are this substance, by name. Beats any `match`.
    #[serde(default)]
    pub materials: Vec<String>,
    /// Fragments of a material's name that make it this substance, for a
    /// material no substance names outright. The longest fragment that
    /// matches across all substances wins, so `sandstone` beats `stone`.
    #[serde(default, rename = "match")]
    pub names: Vec<String>,
}


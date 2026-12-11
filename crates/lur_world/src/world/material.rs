//! Voxel materials and which texture layer each face uses.

/// A voxel material id. Ids below 17 are the built-in materials, which the
/// shaders also know by number; library materials get ids from 17 up to
/// `CARVE` (`Library::assign_ids`, `matlib::LIB_IDS`).
pub type Mat = u16;

/// How many ids the material tables hold. The last two are `CARVE` and
/// `KEEP_AIR`.
pub const IDS: usize = 4096;

pub const AIR: Mat = 0;
/// Air a ribbon cleared for headroom (a tunnel, a walkway through a crown)
/// while a chunk is being drawn. Trees fill only true air, so they leave it
/// alone, and the generator turns it back into air once they are in. Never
/// stored: the last id, past every library id.
pub const KEEP_AIR: Mat = (IDS - 1) as Mat;
/// The id a structure op names as `"carve"` (shape.rs `CARVE`), the one
/// before `KEEP_AIR`. Never stored either.
pub const CARVE: Mat = (IDS - 2) as Mat;
pub const GRASS: Mat = 1;
pub const DIRT: Mat = 2;
pub const SAND: Mat = 3;
pub const STONE: Mat = 4;
pub const STONE_DARK: Mat = 5;
pub const STONE_LIGHT: Mat = 6;
pub const BARK: Mat = 7;
pub const LEAVES: Mat = 8;
pub const PINE: Mat = 9;
pub const PLANKS: Mat = 10;
pub const GRAVEL: Mat = 11;
pub const BIRCH_BARK: Mat = 12;
pub const LEAVES_AUTUMN: Mat = 13;
pub const SNOW: Mat = 14;
pub const BIRCH_LEAVES: Mat = 15;
pub const BRICK: Mat = 16;

/// Ground materials whose one-voxel steps the mesher turns into slopes. Trees,
/// planks and brick keep their square edges.
pub fn smooths(m: Mat) -> bool {
    matches!(m, GRASS | DIRT | SAND | STONE | STONE_DARK | STONE_LIGHT | GRAVEL | SNOW) || super::matlib::smooth(m)
}

/// Thin stems the mesher bevels into octagons (vines, culms): see mesh.rs.
pub fn tubes(m: Mat) -> bool {
    super::matlib::tubes(m)
}

/// Tree materials, which the mesher rounds into blobs (see mesh.rs).
pub fn rounds(m: Mat) -> bool {
    matches!(m, BARK | LEAVES | PINE | BIRCH_BARK | LEAVES_AUTUMN | BIRCH_LEAVES) || super::matlib::rounds(m)
}

/// Entity models use material ids from here up; they index a flat colour palette.
pub const PALETTE_BASE: Mat = 64;

/// Texture layers, in the order textures.rs builds them.
pub mod layer {
    pub const GRASS_TOP: u32 = 0;
    pub const GRASS_SIDE: u32 = 1;
    pub const DIRT: u32 = 2;
    pub const SAND: u32 = 3;
    pub const STONE: u32 = 4;
    pub const STONE_DARK: u32 = 5;
    pub const STONE_LIGHT: u32 = 6;
    pub const BARK: u32 = 7;
    pub const BARK_TOP: u32 = 8;
    pub const LEAVES: u32 = 9;
    pub const PINE: u32 = 10;
    pub const PLANKS: u32 = 11;
    pub const GRAVEL: u32 = 12;
    pub const BIRCH_BARK: u32 = 13;
    pub const LEAVES_AUTUMN: u32 = 14;
    pub const SNOW: u32 = 15;
    pub const BIRCH_LEAVES: u32 = 16;
    pub const BRICK: u32 = 17;
    pub const COUNT: u32 = 18;
}

/// (top, side, bottom) texture layer for each material.
pub fn faces(m: Mat) -> [u32; 3] {
    use layer::{GRASS_SIDE, GRASS_TOP};
    match m {
        GRASS => [GRASS_TOP, GRASS_SIDE, layer::DIRT],
        DIRT => [layer::DIRT; 3],
        SAND => [layer::SAND; 3],
        STONE => [layer::STONE; 3],
        STONE_DARK => [layer::STONE_DARK; 3],
        STONE_LIGHT => [layer::STONE_LIGHT; 3],
        BARK => [layer::BARK; 3],
        LEAVES => [layer::LEAVES; 3],
        PINE => [layer::PINE; 3],
        PLANKS => [layer::PLANKS; 3],
        GRAVEL => [layer::GRAVEL; 3],
        BIRCH_BARK => [layer::BIRCH_BARK; 3],
        LEAVES_AUTUMN => [layer::LEAVES_AUTUMN; 3],
        SNOW => [layer::SNOW, layer::SNOW, layer::DIRT],
        BIRCH_LEAVES => [layer::BIRCH_LEAVES; 3],
        BRICK => [layer::BRICK; 3],
        _ => super::matlib::faces(m).unwrap_or([layer::STONE; 3]),
    }
}

pub fn name(m: Mat) -> &'static str {
    match m {
        GRASS => "GRASS",
        DIRT => "DIRT",
        SAND => "SAND",
        STONE => "STONE",
        STONE_DARK => "DARK STONE",
        STONE_LIGHT => "LIGHT STONE",
        BARK => "LOG",
        LEAVES => "LEAVES",
        PINE => "PINE",
        PLANKS => "PLANKS",
        GRAVEL => "GRAVEL",
        BIRCH_BARK => "BIRCH",
        LEAVES_AUTUMN => "AUTUMN LEAVES",
        SNOW => "SNOW",
        BIRCH_LEAVES => "BIRCH LEAVES",
        BRICK => "BRICK",
        _ => super::matlib::name(m).unwrap_or("?"),
    }
}

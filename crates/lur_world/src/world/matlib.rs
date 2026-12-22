//! Library materials at run time: ids from 17 (`LIB_IDS`) get their faces, slope smoothing,
//! names and texture recipes from the library, installed before any chunk is
//! generated or meshed. Ids are given per world (`Library::assign_ids`), so a
//! world loaded later installs a new table; the texture layers (`recipes`) are
//! the same for every world, only the id -> layer map changes, and
//! `generation` tells the renderer to upload it again. Ids below 17 are the
//! built-in materials in material.rs, which the shaders also know by number.

use super::material::{self, layer, Mat, IDS};
use crate::library::{Library, Recipe};
use crate::world::flora::Form;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};

pub struct MatTable {
    faces: Vec<Option<[u32; 3]>>,
    smooth: Vec<bool>,
    rounds: Vec<bool>,
    facets: Vec<bool>,
    /// Faceted only where stepped (`bevel_steps`).
    steps: Vec<bool>,
    tubes: Vec<bool>,
    crisp: Vec<bool>,
    passable: Vec<bool>,
    flags: Vec<u32>,
    names: Vec<Option<&'static str>>,
    /// Library names (the JSON file's "name"), for saves.
    keys: Vec<Option<&'static str>>,
    /// Names materials had before a merge (`was`), and the id each now has,
    /// so a save that still names one loads the material it became.
    was: Vec<(&'static str, Mat)>,
    /// What grows on each material as sprites (its `sprites` entry, a plant
    /// coat's taken from the material it was copied from): the rule and the
    /// leaf shape, lower case as written (mesh/sprites.rs).
    sprites: Vec<Option<(&'static str, Option<&'static str>)>>,
    /// Wood laid along X and along Z (`grained`): a copy of the material
    /// whose grain the shader turns to run along that axis. 0 where none.
    grain: Vec<[Mat; 2]>,
    /// Woods drawn without grain because no ids were left for their copies.
    grainless: usize,
    /// The engine's own materials (`engine_mats!`).
    engine: EngineMats,
    /// The material a grain copy was made from (itself for every other id).
    base: Vec<Mat>,
    /// The multiply that takes this material's own texture to each end of
    /// its declared colour field (`drift`): [calm, classic], each the two
    /// ends. None where it declares none and takes its `tint` class's ramp.
    drift: [Vec<Option<[[f32; 3]; 2]>>; 2],
    /// How grass grows on this ground: [sparse, dense, short] from the
    /// material's `grass` block, where it has one.
    grass: Vec<Option<[f32; 3]>>,
    /// One flower through the grass: (sprite layer, share), from `bloom`.
    bloom: Vec<Option<(u32, f32)>>,
    /// Litter over the ground besides its own rule (`scatter`), the sprite
    /// names already looked up in mesh/sprites.rs `LITTER`.
    scatter: Vec<&'static [Scatter]>,
    /// What the ground is like to drive on, where the material says
    /// (`surface` in its file; world/surface.rs guesses the rest).
    surface: Vec<Option<crate::world::surface::Surface>>,
    /// How long it holds the wet after rain, 1 for ordinary ground
    /// (`MaterialDef::holds`).
    holds: Vec<f32>,
    /// Its big polygons (`MaterialDef::pans`), packed for the shader: size
    /// in quarter metres, then strength in 255ths; 0 for none.
    pans: Vec<u32>,
    /// Moss over its faces (`MaterialDef::moss`), packed for the shader:
    /// share in hundredths in the low byte, sRGB colour in the three above
    /// (0 for none).
    moss: Vec<u32>,
    lamp: Vec<u8>,
    /// Bare rock and volcanic ground to the site fields, as declared or by
    /// name (world/named.rs).
    rock: Vec<bool>,
    volcanic: Vec<bool>,
    /// The tread class a material declares (creatures/sign.rs), if it does.
    tread: Vec<Option<&'static str>>,
    /// Kelp drawn as loose strands, keyed by the plant's marker voxel
    /// (`kelp`).
    kelp: Vec<Option<Kelp>>,
    /// What each material is made of, as an index into `substances`
    /// (`NONE_SUB` for none): world/substance.rs.
    substance: Vec<u8>,
    substances: Vec<crate::world::substance::Substance>,
    /// Texture layers after the built-in ones, in layer order.
    pub recipes: Vec<Recipe>,
    /// One past the highest id in use (`id_end`).
    end: usize,
}

/// The installed table. Each install leaks a new one (a handful a session) so
/// readers on worker threads can hold `&'static` references without locks.
static TABLE: AtomicPtr<MatTable> = AtomicPtr::new(std::ptr::null_mut());
static GENERATION: AtomicU32 = AtomicU32::new(0);

fn tab() -> Option<&'static MatTable> {
    // SAFETY: only ever set to a leaked Box that is never freed.
    unsafe { TABLE.load(Ordering::Acquire).as_ref() }
}

/// Taken by any test that installs a table and then asks it questions.
///
/// There is one table for the process and `install` replaces it, so two
/// tests installing different worlds on two threads can each read the
/// other's ids. That is not theoretical: `mesh::sprites`'s lily-pad test
/// looks up the floating plant's id in Lowmouth's table and lays pads with
/// it, and about one full suite in eight it laid none, because the id it
/// held was something else by the time it was used. It read as a mesh bug
/// and it is a measurement bug.
///
/// `install` takes the lock too, unless its own thread holds it, so a test
/// that holds it is never handed another world's table by a test that
/// doesn't (the many that build a world and install its table on the way).
///
/// Poisoning is ignored on purpose: a test that panics while holding this
/// has already failed, and the rest should still be able to run.
#[cfg(any(test, feature = "testing"))]
pub fn table_lock() -> TableGuard {
    static L: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let g = L.lock().unwrap_or_else(|e| e.into_inner());
    HOLDING.with(|h| h.set(true));
    TableGuard(g)
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    static HOLDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The held `table_lock`.
#[cfg(any(test, feature = "testing"))]
pub struct TableGuard(#[allow(dead_code)] std::sync::MutexGuard<'static, ()>);

#[cfg(any(test, feature = "testing"))]
impl Drop for TableGuard {
    fn drop(&mut self) {
        HOLDING.with(|h| h.set(false));
    }
}

#[cfg(any(test, feature = "testing"))]
pub fn slab_material() -> (Mat, TableGuard) {
    let table = table_lock();
    let (mut lib, _) = crate::library::Library::load(&crate::library::data_root());
    // The library holds more materials than a world has ids for, so
    // reach the one a pad stands on rather than hoping it got one.
    lib.assign_ids(Some(["pickup_pad_health".to_string()].into_iter().collect()));
    install(&lib);
    let m = (17..LIB_END).find(|&m| slab(m)).expect("the library has a slab material in it");
    (m, table)
}

/// The ids library materials (and their grain copies) may take: from the
/// first after the built-in ones to the last before `CARVE` and `KEEP_AIR`.
pub const LIB_END: Mat = material::CARVE;
pub const LIB_IDS: std::ops::Range<usize> = 17..LIB_END as usize;

/// Bumped by every install: the renderer re-uploads its material map when
/// this changes.
pub fn generation() -> u32 {
    GENERATION.load(Ordering::Acquire)
}

/// Whether a table is installed yet.
pub fn installed() -> bool {
    tab().is_some()
}

/// What a material does beyond its texture. The low byte goes to the shaders
/// (render/shaders.rs puts the same names in the WGSL prelude as M_*).
pub mod flag {
    /// Single texels flash in the sun (glass).
    pub const GLINTS: u32 = 1;
    /// Calm style: drifts between sage and ochre meadow over tens of metres.
    pub const CALM_MEADOW: u32 = 1 << 1;
    /// Calm style: leaf colour fields.
    pub const CALM_LEAF: u32 = 1 << 2;
    /// Classic style: large patches of drier and lusher growth.
    pub const CLASSIC_PATCH: u32 = 1 << 3;
    /// Grass grows on it (mesh/sprites.rs gives it a meadow): near the camera
    /// its top is painted as the grass's shaded understory (scene.wgsl).
    pub const UNDERSTORY: u32 = 1 << 4;
    /// Gives its own light: bits GLOW_SHIFT.. hold the strength in tenths.
    pub const GLOW_SHIFT: u32 = 10;
    /// Leaves and needles: the bike brushes through, a rope won't hold.
    pub const FOLIAGE: u32 = 1 << 8;
    /// Water drawn as solid voxels: walking creatures keep out.
    pub const WATER: u32 = 1 << 9;
    /// Wood lying along X or Z: the shader turns the texture so the grain
    /// (the texture's v) runs along that axis instead of up.
    pub const GRAIN_X: u32 = 1 << 5;
    pub const GRAIN_Z: u32 = 1 << 6;
    /// Rounded rock drawn in flat facets and lit like sloped ground.
    pub const FACET: u32 = 1 << 7;
    /// Glow only from the texture's blue-green specks (scene.wgsl).
    pub const GLOW_SPECKS: u32 = 1 << 16;
    /// Its sprites grow under the sea too (eelgrass): mesh/sprites.rs marks
    /// their cards so foliage.wgsl doesn't hide them at the waterline.
    pub const UNDERWATER: u32 = 1 << 17;
    /// Its sprites lie flat on the sea's surface over where they grow
    /// (lily pads).
    pub const FLOATING: u32 = 1 << 18;
    /// Rime rather than glass: a wide soft sheen with glitter in it, instead
    /// of single texels flashing (scene.wgsl).
    pub const GLINTS_SOFT: u32 = 1 << 19;
    /// A plant wears this as a leaf, so the season colours it
    /// (world/season.rs). Set for every material any library plant names as
    /// its leaf, its second leaf or its autumn colour; the built-in leaves
    /// and needles are found by FOLIAGE instead.
    pub const GROWS: u32 = 1 << 26;
    /// Its glow is lamplight: off by day (the glass dark), lit as the sun
    /// goes down (scene.wgsl).
    pub const NIGHT_GLOW: u32 = 1 << 27;
    /// Hurts to stand in: bits HURT_SHIFT.. hold damage a second, whole
    /// numbers, 0 to 63. Nothing in the shaders reads it; it is here because
    /// this is where a material's behaviour lives and the rules can then ask
    /// one question of the voxel under a body rather than carry a list.
    pub const HURT_SHIFT: u32 = 20;
    /// Fills only the lower half of its voxel (`MaterialDef::slab`).
    pub const SLAB: u32 = 1 << 28;
    /// Floods into one sheet of standing water after rain, not puddles
    /// (`MaterialDef::floods`).
    pub const FLOODS: u32 = 1 << 29;
    /// See-through (`MaterialDef::see_through`): window glass. Meshed apart
    /// and drawn blended, casting no shadow; solid to bodies and rays.
    pub const SEE_THROUGH: u32 = 1 << 30;
}

/// The multiply that takes `base` to `want`, both sRGB bytes. Clamped to the
/// range the shader can carry (0 to 2), and 1 where the base is black and no
/// multiply would reach anywhere.
fn ratio(want: [f32; 3], base: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| if base[i] > 1.0 { (want[i] / base[i]).clamp(0.0, 2.0) } else { 1.0 })
}

/// The two ends of material `m`'s declared colour field, as multiplies, for
/// the calm style (`style` 0) or the classic one (1). None where it declares
/// none: the shader then takes the ramp its `tint` class gives it.
pub fn drift(m: Mat, style: usize) -> Option<[[f32; 3]; 2]> {
    tab().and_then(|t| t.drift[style][m as usize])
}

/// The axis wood runs along, for `grained`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// The axis a direction runs most along.
    pub fn of(d: glam::Vec3) -> Axis {
        let a = d.abs();
        if a.y >= a.x && a.y >= a.z {
            Axis::Y
        } else if a.x >= a.z {
            Axis::X
        } else {
            Axis::Z
        }
    }

    /// The same axis after a structure is turned `rot` quarter turns.
    pub fn turned(self, rot: u8) -> Axis {
        match (self, rot & 1) {
            (Axis::X, 1) => Axis::Z,
            (Axis::Z, 1) => Axis::X,
            (a, _) => a,
        }
    }
}

/// Wood material `m` laid along `axis`: its grain copy, or `m` itself when it
/// has none (not wood) or the axis is Y (wood stands upright by default). A
/// grain copy asked for another axis goes back through its base.
pub fn grained(m: Mat, axis: Axis) -> Mat {
    let Some(t) = tab().filter(|_| grain_on()) else {
        return m;
    };
    let b = t.base[m as usize];
    let pick = match axis {
        Axis::Y => return b,
        Axis::X => t.grain[b as usize][0],
        Axis::Z => t.grain[b as usize][1],
    };
    if pick == 0 {
        m
    } else {
        pick
    }
}

/// Grain copies in use, unless VOXEL_GRAIN=0 (for before/after comparisons).
fn grain_on() -> bool {
    !lur_base::knob::VOXEL_GRAIN.off()
}

/// The axis a material's grain runs along (Y unless it is a grain copy).
pub fn grain_axis(m: Mat) -> Axis {
    let f = flags(m);
    if f & flag::GRAIN_X != 0 {
        Axis::X
    } else if f & flag::GRAIN_Z != 0 {
        Axis::Z
    } else {
        Axis::Y
    }
}

/// The material a grain copy was made from; any other id is its own base.
pub fn base(m: Mat) -> Mat {
    tab().map_or(m, |t| t.base[m as usize])
}

/// Whether wood of this material gets grain copies: the built-in barks, every
/// plant's bark, and library materials named like bark or wood.
pub fn wants_grain(lib: &Library, name: &str) -> bool {
    // Forms with no trunk or limbs (canes, herbs, cactus, kelp, pads) never
    // lay wood sideways, so their stems don't spend two ids on grain copies.
    let no_limbs = |f: Form| matches!(f, Form::Canes | Form::Herb | Form::Cactus | Form::Kelp | Form::Pads);
    name.ends_with("bark") || name.contains("wood") || lib.plants.iter().any(|p| p.bark == name && !no_limbs(p.form) && !p.form.is_coral())
}

fn tint_flags(t: crate::library::Tint) -> u32 {
    use crate::library::Tint;
    match t {
        Tint::Meadow => flag::CALM_MEADOW | flag::CLASSIC_PATCH,
        Tint::Leaves => flag::CALM_LEAF | flag::CLASSIC_PATCH,
        Tint::Needles => flag::CALM_LEAF,
    }
}

const fn builtin_flags(m: Mat) -> u32 {
    use material::*;
    match m {
        GRASS => flag::CALM_MEADOW | flag::CLASSIC_PATCH | flag::UNDERSTORY,
        LEAVES | BIRCH_LEAVES => flag::CALM_LEAF | flag::CLASSIC_PATCH | flag::FOLIAGE,
        PINE => flag::CALM_LEAF | flag::FOLIAGE,
        LEAVES_AUTUMN => flag::FOLIAGE,
        _ => 0,
    }
}

/// Damage a second for standing in material `m`, 0 for everything safe.
pub fn hurt(m: Mat) -> f32 {
    ((flags(m) >> flag::HURT_SHIFT) & 63) as f32
}

/// A material's flags (see `flag`).
#[inline]
pub fn flags(m: Mat) -> u32 {
    if m < 17 {
        builtin_flags(m)
    } else {
        tab().map_or(0, |t| t.flags[m as usize])
    }
}

#[inline]
pub fn has(m: Mat, f: u32) -> bool {
    flags(m) & f != 0
}

/// The built-in materials by library-style name.
const BUILTIN: [(&str, Mat); 17] = {
    use material::*;
    [
        ("air", AIR),
        ("grass", GRASS),
        ("dirt", DIRT),
        ("sand", SAND),
        ("stone", STONE),
        ("stone_dark", STONE_DARK),
        ("stone_light", STONE_LIGHT),
        ("bark", BARK),
        ("leaves", LEAVES),
        ("pine", PINE),
        ("planks", PLANKS),
        ("gravel", GRAVEL),
        ("birch_bark", BIRCH_BARK),
        ("leaves_autumn", LEAVES_AUTUMN),
        ("snow", SNOW),
        ("birch_leaves", BIRCH_LEAVES),
        ("brick", BRICK),
    ]
};

/// Library materials the engine names in code, reached by every world
/// (`worldload::reach`), and a struct of their ids in the installed table
/// (`engine()`) or in a library (`Library::engine`). Code reads
/// `engine().sludge`, never a material name, so a name the engine uses is
/// always one every world reaches.
macro_rules! engine_mats {
    ($($(#[$m:meta])* $name:ident,)*) => {
        pub const ENGINE_MATERIALS: &[&str] = &[$(stringify!($name)),*];

        /// The ids of `ENGINE_MATERIALS`, None where the library lacks one.
        #[derive(Clone, Copy, Debug, Default)]
        pub struct EngineMats {
            $($(#[$m])* pub $name: Option<Mat>,)*
        }

        impl EngineMats {
            /// Each material's id as `id` gives it.
            pub fn resolve(id: impl Fn(&str) -> Option<Mat>) -> EngineMats {
                EngineMats { $($name: id(stringify!($name)),)* }
            }
        }
    };
}

engine_mats! {
    dry_bunchgrass,
    mossy_stone,
    basalt,
    tuff,
    brick_brown,
    bridge_steel,
    concrete,
    door_black,
    door_blue,
    door_green,
    door_red,
    door_wood,
    door_yellow,
    fieldstone,
    window_glass,
    pavement,
    road_asphalt,
    sludge,
    /// The colour an autumn vine's leaf cards take (mesh/sprites.rs).
    maple_red,
    /// The colour of the leaf cards along an ocotillo's canes (mesh/sprites.rs).
    ocotillo_leaves,
    /// The water a kart course's water zones fall back on (race/mod.rs).
    river_water,
}

/// The engine's materials in the installed table.
pub fn engine() -> EngineMats {
    tab().map_or_else(EngineMats::default, |t| t.engine)
}

/// Built-in material ids by library-style name.
/// The key of built-in material `i`, if it is one.
fn builtin_name(i: usize) -> Option<&'static str> {
    BUILTIN.iter().find(|b| b.1 as usize == i).map(|b| b.0)
}

pub fn builtin_id(key: &str) -> Option<Mat> {
    BUILTIN.iter().find(|b| b.0 == key).map(|b| b.1)
}

/// A material's stable name: the built-in key or the library entry's name.
/// Saves store these rather than ids, which may be renumbered.
pub fn key(m: Mat) -> Option<&'static str> {
    BUILTIN.iter().find(|b| b.1 == m).map(|b| b.0).or_else(|| tab().and_then(|t| t.keys[m as usize]))
}

/// The id of a material by its stable name (see `key`).
/// A name a material had before a merge (`was`) gives the material it became;
/// a grain copy's old key (`drowned_wood@x`) gives the new one's copy.
pub fn id_of(key: &str) -> Option<Mat> {
    let now = |key: &str| builtin_id(key).or_else(|| tab().and_then(|t| t.keys.iter().position(|k| *k == Some(key)).map(|i| i as Mat)));
    now(key).or_else(|| {
        let t = tab()?;
        let (stem, grain) = key.split_once('@').map_or((key, None), |(s, g)| (s, Some(g)));
        let &(_, id) = t.was.iter().find(|(w, _)| *w == stem)?;
        match grain {
            None => Some(id),
            Some(g) => now(&format!("{}@{g}", t.keys[id as usize]?)),
        }
    })
}

/// Install the library's materials with the ids `Library::assign_ids` gave
/// them, replacing any table installed before (the table is global because the
/// mesher and generator ask about materials from worker threads).
pub fn install(lib: &Library) {
    #[cfg(any(test, feature = "testing"))]
    let _table = (!HOLDING.with(|h| h.get())).then(table_lock);
    let mut t = MatTable {
        faces: vec![None; IDS],
        smooth: vec![false; IDS],
        rounds: vec![false; IDS],
        facets: vec![false; IDS],
        steps: vec![false; IDS],
        tubes: vec![false; IDS],
        crisp: vec![false; IDS],
        passable: vec![false; IDS],
        flags: vec![0; IDS],
        names: vec![None; IDS],
        keys: vec![None; IDS],
        was: Vec::new(),
        sprites: vec![None; IDS],
        grain: vec![[0; 2]; IDS],
        grainless: 0,
        engine: EngineMats::resolve(|k| lib.material(k)),
        base: (0..IDS).map(|i| i as Mat).collect(),
        drift: [vec![None; IDS], vec![None; IDS]],
        grass: vec![None; IDS],
        bloom: vec![None; IDS],
        scatter: vec![&[]; IDS],
        surface: vec![None; IDS],
        holds: vec![1.0; IDS],
        pans: vec![0; IDS],
        moss: (0..IDS).map(|i| BUILTIN_MOSS.iter().find(|(m, _)| *m as usize == i).map_or(0, |&(_, s)| pack_moss(s, [84, 110, 46]))).collect(),
        lamp: vec![NO_LAMP; IDS],
        rock: (0..IDS).map(|i| builtin_name(i).is_some_and(super::named::rock)).collect(),
        volcanic: (0..IDS).map(|i| builtin_name(i).is_some_and(super::named::volcanic)).collect(),
        tread: vec![None; IDS],
        kelp: vec![None; IDS],
        substance: vec![NONE_SUB; IDS],
        substances: lib.substances.iter().map(crate::world::substance::Substance::of).collect(),
        recipes: Vec::new(),
        end: 17,
    };
    let mut next = layer::COUNT;
    // Only the materials this world has an id for get texture layers: a
    // library of thousands then still costs a world only the few dozen
    // recipes it can draw (`Library::assign_ids` leaves the rest at id 0).
    for m in &lib.materials {
        let i = m.id as usize;
        if !LIB_IDS.contains(&i) {
            continue;
        }
        let side = next;
        t.recipes.push(m.texture.clone());
        next += 1;
        let top = match &m.top {
            Some(r) => {
                t.recipes.push(r.clone());
                next += 1;
                next - 1
            }
            None => side,
        };
        let bottom = match &m.bottom {
            Some(r) => {
                t.recipes.push(r.clone());
                next += 1;
                next - 1
            }
            None => top,
        };
        t.faces[i] = Some([top, side, bottom]);
        t.smooth[i] = m.smooth;
        t.rounds[i] = m.round || m.facet || m.bevel_steps;
        t.facets[i] = m.facet || m.bevel_steps;
        t.steps[i] = m.bevel_steps;
        t.crisp[i] = m.crisp;
        t.passable[i] = m.passable;
        t.grass[i] = m.grass.as_ref().map(|g| [g.sparse, g.dense, g.short]);
        t.bloom[i] = m.bloom.as_ref().and_then(|b| crate::mesh::sprites::flower_layer(&b.flower).map(|l| (l, b.share.clamp(0.0, 1.0))));
        let litter: Vec<Scatter> = m
            .scatter
            .iter()
            .filter_map(|d| {
                Some(Scatter {
                    litter: crate::mesh::sprites::litter_index(&d.sprite)?,
                    share: d.share.clamp(0.0, 1.0),
                    shore: d.shore,
                })
            })
            .collect();
        if !litter.is_empty() {
            t.scatter[i] = Box::leak(litter.into_boxed_slice());
        }
        t.surface[i] = m.surface;
        t.holds[i] = m.holds.unwrap_or(1.0).clamp(0.0, 3.9);
        t.lamp[i] = m.lamp.map_or(NO_LAMP, |l| l.bits() as u8);
        t.pans[i] = m.pans.as_ref().map_or(0, |p| {
            (p.size.clamp(1.0, 60.0) * 4.0).round() as u32 | ((p.strength.unwrap_or(0.5).clamp(0.0, 1.0) * 255.0).round() as u32) << 8
        });
        t.moss[i] = m.moss.as_ref().map_or(0, |d| pack_moss(d.share, d.color.unwrap_or([88, 112, 46])));
        t.rock[i] = m.rock.unwrap_or_else(|| super::named::rock(&m.name));
        t.volcanic[i] = m.volcanic.unwrap_or_else(|| super::named::volcanic(&m.name));
        t.tread[i] = m.tread.as_deref().filter(|c| super::named::TREADS.contains(c)).map(|c| -> &'static str { Box::leak(c.to_string().into_boxed_str()) });
        if let Some(d) = &m.drift {
            // Against the texture the style actually draws: the top face
            // where the material has one (ground is seen from above), and
            // the calm recipe's own colours in the calm style.
            let face = m.top.as_ref().unwrap_or(&m.texture);
            let (calm, classic) = d.pairs();
            let calm_base = face.calm.as_ref().map_or(face.base, |c| c.base);
            t.drift[0][i] = calm.map(|p| p.map(|c| ratio(c, calm_base)));
            t.drift[1][i] = classic.map(|p| p.map(|c| ratio(c, face.base)));
        }
        // A material generated for a plant's coat answers to its base
        // material's name: the sprite rules, the foliage and glints
        // defaults and the grain all read a name, and a recoloured wisteria
        // is still wisteria. Its key stays its own, since saves store keys.
        let named = m.coat_of.as_ref().unwrap_or(&m.name);
        t.names[i] = Some(Box::leak(named.to_uppercase().replace('_', " ").into_boxed_str()));
        t.keys[i] = Some(Box::leak(m.name.clone().into_boxed_str()));
        for w in &m.was {
            t.was.push((Box::leak(w.clone().into_boxed_str()), i as Mat));
        }
        let spec = match &m.coat_of {
            Some(src) => lib.materials.iter().find(|d| &d.name == src).and_then(|d| d.sprites.clone()),
            None => m.sprites.clone(),
        };
        t.sprites[i] = spec.map(|s| {
            let leak = |x: &str| -> &'static str { Box::leak(x.to_ascii_lowercase().into_boxed_str()) };
            (leak(s.rule()), s.shape().map(leak))
        });
        let lname = named.to_ascii_lowercase();
        let glinty = m.glints.unwrap_or_else(|| super::named::glints(&lname));
        // Only glass flashes facet by facet; frost and ice get the soft sheen.
        let hard = super::named::glints(&lname);
        t.flags[i] = if glinty { flag::GLINTS } else { 0 }
            | if glinty && !hard { flag::GLINTS_SOFT } else { 0 }
            | m.tint.map_or(0, tint_flags)
            | if m.water { flag::WATER } else { 0 }
            | if m.facet { flag::FACET } else { 0 }
            | if m.glow_specks { flag::GLOW_SPECKS } else { 0 }
            | if m.night_glow { flag::NIGHT_GLOW } else { 0 }
            | if m.understory.unwrap_or_else(|| super::named::understory(&lname)) { flag::UNDERSTORY } else { 0 }
            | if m.underwater { flag::UNDERWATER } else { 0 }
            | if m.floating { flag::FLOATING } else { 0 }
            | if m.slab { flag::SLAB } else { 0 }
            | if m.floods { flag::FLOODS } else { 0 }
            | if m.see_through { flag::SEE_THROUGH } else { 0 }
            | ((m.glow * 10.0).round().clamp(0.0, 63.0) as u32) << flag::GLOW_SHIFT
            | (m.hurt.round().clamp(0.0, 63.0) as u32) << flag::HURT_SHIFT;
    }
    // Plant materials are rounded into blobs by the mesher, like the built-in trees.
    for p in lib.plants.iter().filter(|p| p.form != Form::Vine) {
        for name in [Some(&p.bark), p.leaf.as_ref(), p.autumn.as_ref(), p.flower.as_ref()]
            .into_iter()
            .flatten()
        {
            if let Some(id) = lib.material(name) {
                if LIB_IDS.contains(&(id as usize)) {
                    t.rounds[id as usize] = true;
                }
            }
        }
    }
    // And so are their coats (a fig's emerald and teal leaves): generated
    // from the plant's own material, they are rounded where it is. They
    // were left out, so every coated crown was meshed as bare voxel cubes
    // instead of leaf blocks.
    for m in lib.materials.iter().filter(|m| m.coat_of.is_some()) {
        let i = m.id as usize;
        if !LIB_IDS.contains(&i) {
            continue;
        }
        if let Some(b) = m.coat_of.as_ref().and_then(|src| lib.material(src)) {
            if LIB_IDS.contains(&(b as usize)) && t.rounds[b as usize] {
                t.rounds[i] = true;
            }
        }
    }
    // Kelp is one marker voxel on the bed (flora.rs `Form::Kelp`), drawn as
    // strands that follow the tide (mesh/sprites.rs `Herb::Kelp`): the float
    // marks a plant that has one, the blade one that doesn't.
    for p in lib.plants.iter().filter(|p| p.form == Form::Kelp) {
        let id = |n: Option<&String>| n.and_then(|n| lib.material(n)).filter(|&m| LIB_IDS.contains(&(m as usize))).unwrap_or(0);
        let (stipe, blade, float) = (id(Some(&p.bark)), id(p.leaf.as_ref()), id(p.flower.as_ref()));
        let marker = if float != 0 { float } else { blade };
        if marker == 0 || t.kelp[marker as usize].is_some() {
            continue;
        }
        let avg = |r: [f32; 2]| 0.5 * (r[0] + r[1]);
        t.kelp[marker as usize] = Some(Kelp {
            stipe,
            blade,
            float,
            stems: p.stems.unwrap_or([2.0, 4.0]),
            width: (avg(p.trunk_radius) * 1.2).max(0.1),
            size: avg(p.crown_radius),
            reach: p.height,
        });
    }
    // Every material a plant wears as a leaf, so the season can colour it
    // the way it colours the built-in leaves (world/season.rs).
    for p in &lib.plants {
        for name in [p.leaf.as_ref(), p.autumn.as_ref()].into_iter().flatten() {
            if let Some(id) = lib.material(name) {
                if LIB_IDS.contains(&(id as usize)) {
                    t.flags[id as usize] |= flag::GROWS;
                }
            }
        }
    }
    // Thin stems are bevelled, not rounded: the leaf of a vine and the stem
    // of bamboo, canes and kelp, unless the material says otherwise.
    for p in &lib.plants {
        // A vine's autumn colour is a stem as much as its summer one, or a
        // creeper would change shape as well as colour when the year turns.
        let stem: [Option<&String>; 2] = match p.form {
            Form::Vine => [p.leaf.as_ref(), p.autumn.as_ref()],
            Form::Bamboo | Form::Canes | Form::Kelp => [Some(&p.bark), None],
            // Coral limbs are a voxel or two thick: bevelled, or the
            // rounding pass blurs them away.
            f if f.is_coral() => [Some(&p.bark), None],
            _ => [None, None],
        };
        for id in stem.into_iter().flatten().filter_map(|n| lib.material(n)) {
            if LIB_IDS.contains(&(id as usize)) {
                t.tubes[id as usize] = true;
            }
        }
    }
    for m in &lib.materials {
        let i = m.id as usize;
        if LIB_IDS.contains(&i) {
            if let Some(b) = m.tube {
                t.tubes[i] = b;
            }
            if t.tubes[i] {
                t.rounds[i] = false;
            }
        }
    }
    // Foliage defaults to rounded plant material named like leaves.
    for m in &lib.materials {
        let i = m.id as usize;
        if !LIB_IDS.contains(&i) {
            continue;
        }
        let leafy = t.rounds[i] && super::named::leafy(m.coat_of.as_ref().unwrap_or(&m.name));
        if m.foliage.unwrap_or(leafy) {
            t.flags[i] |= flag::FOLIAGE;
        }
    }
    // What each material is made of (world/substance.rs): the built-ins by
    // their names and flags, the library's by name and how they drive.
    {
        use crate::world::substance::{fallback, resolve};
        use crate::world::surface::Surface;
        let mut give = |i: usize, name: &str, surface: Surface, flags: u32| {
            let fell = fallback(surface, flags & flag::FOLIAGE != 0, flags & flag::UNDERSTORY != 0);
            if let Some(k) = resolve(&lib.substances, name, fell).filter(|&k| k < NONE_SUB as usize) {
                t.substance[i] = k as u8;
            }
        };
        for b in 1..17u16 {
            let name = material::name(b).to_ascii_lowercase().replace(' ', "_");
            let surface = Surface::guess(&name);
            give(b as usize, &name, surface, builtin_flags(b));
        }
        for m in &lib.materials {
            let i = m.id as usize;
            if !LIB_IDS.contains(&i) {
                continue;
            }
            let name = m.coat_of.as_ref().unwrap_or(&m.name).to_ascii_lowercase();
            let surface = t.surface[i].unwrap_or_else(|| Surface::guess(&name));
            let flags = t.flags[i];
            give(i, &name, surface, flags);
        }
    }
    // Grain copies of every wood, along X and along Z, on ids the library
    // leaves free. Saves name them "<key>@x" / "<key>@z", so their numbers
    // may change when the library does.
    let mut woods: Vec<(Mat, &'static str)> = vec![(material::BARK, "bark"), (material::BIRCH_BARK, "birch_bark")];
    for m in &lib.materials {
        let reached = lib.reach.as_ref().is_none_or(|r| r.contains(&m.name));
        if LIB_IDS.contains(&(m.id as usize)) && reached && wants_grain(lib, m.coat_of.as_ref().unwrap_or(&m.name)) {
            woods.push((m.id, t.keys[m.id as usize].unwrap_or("")));
        }
    }
    let free: Vec<usize> = LIB_IDS.filter(|&i| t.keys[i].is_none() && t.faces[i].is_none()).collect();
    let mut free = free.into_iter();
    'woods: for (b, key) in woods {
        let bi = b as usize;
        for (k, (suffix, gflag)) in [("x", flag::GRAIN_X), ("z", flag::GRAIN_Z)].into_iter().enumerate() {
            let Some(i) = free.next() else {
                // Out of ids: this wood and the rest are drawn without
                // grain. Counted, not printed per wood; the budget line
                // (`--validate`) says how many.
                t.grainless += 1;
                continue 'woods;
            };
            if b < 17 {
                t.faces[i] = Some(material::faces(b));
                t.rounds[i] = true;
                t.names[i] = Some(material::name(b));
                t.flags[i] = builtin_flags(b) | gflag;
            } else {
                t.faces[i] = t.faces[bi];
                t.smooth[i] = t.smooth[bi];
                t.rounds[i] = t.rounds[bi];
                t.facets[i] = t.facets[bi];
                t.steps[i] = t.steps[bi];
                t.tubes[i] = t.tubes[bi];
                t.crisp[i] = t.crisp[bi];
                t.passable[i] = t.passable[bi];
                t.names[i] = t.names[bi];
                t.flags[i] = t.flags[bi] | gflag;
            }
            t.keys[i] = Some(Box::leak(format!("{key}@{suffix}").into_boxed_str()));
            t.base[i] = b;
            t.grain[bi][k] = i as Mat;
        }
    }
    t.end = (17..IDS).rev().find(|&i| t.faces[i].is_some() || t.keys[i].is_some()).map_or(17, |i| i + 1);
    TABLE.store(Box::into_raw(Box::new(t)), Ordering::Release);
    GENERATION.fetch_add(1, Ordering::AcqRel);
}

/// One past the highest id the installed table gives a material (17 with
/// none): a table indexed by material need only reach this far.
pub fn id_end() -> usize {
    tab().map_or(17, |t| t.end)
}

/// How many woods the current table draws without grain for want of ids.
pub fn grainless() -> usize {
    tab().map_or(0, |t| t.grainless)
}

pub fn table() -> Option<&'static MatTable> {
    tab()
}

pub fn faces(m: Mat) -> Option<[u32; 3]> {
    tab().and_then(|t| t.faces.get(m as usize).copied().flatten())
}

pub fn smooth(m: Mat) -> bool {
    m >= 17 && tab().is_some_and(|t| t.smooth.get(m as usize).copied().unwrap_or(false))
}

pub fn rounds(m: Mat) -> bool {
    model_bevel(m) || (m >= 17 && tab().is_some_and(|t| t.rounds.get(m as usize).copied().unwrap_or(false)))
}

thread_local! {
    /// The model materials (palette ids) bevelled while one model is meshed
    /// (`with_model_bevel`), one bit per id: all of them, and those only
    /// where stepped.
    static MODEL_BEVEL: std::cell::Cell<([u64; 4], [u64; 4])> = const { std::cell::Cell::new(([0; 4], [0; 4])) };
}

fn bit(bits: [u64; 4], m: Mat) -> bool {
    m < 256 && bits[m as usize / 64] >> (m % 64) & 1 != 0
}

fn model_bevel(m: Mat) -> bool {
    m >= material::PALETTE_BASE && MODEL_BEVEL.with(|b| bit(b.get().0, m))
}

fn model_steps(m: Mat) -> bool {
    m >= material::PALETTE_BASE && MODEL_BEVEL.with(|b| bit(b.get().1, m))
}

/// Run `f` (meshing a model, `mesh::MeshOpts::model_bevel`) with model materials
/// bevelled. `steps` (palette ids) are bevelled as a built thing's
/// `bevel_steps`: a staggered edge of one-voxel pieces is sloped and a box
/// keeps its square edges. `facets` are bevelled all over, as faceted rock:
/// a stair of any treads becomes a ramp, a box's edges are cut. On this
/// thread only, and off again after.
pub fn with_model_bevel<R>(steps: &[u8], facets: &[u8], f: impl FnOnce() -> R) -> R {
    let (mut all, mut only) = ([0u64; 4], [0u64; 4]);
    for &m in steps {
        all[m as usize / 64] |= 1 << (m % 64);
        only[m as usize / 64] |= 1 << (m % 64);
    }
    for &m in facets {
        all[m as usize / 64] |= 1 << (m % 64);
    }
    let was = MODEL_BEVEL.with(|b| b.replace((all, only)));
    let out = f();
    MODEL_BEVEL.with(|b| b.set(was));
    out
}

/// Rounded in flat facets (see flag::FACET).
/// Faceted only where the surface is stepped (see `Material::bevel_steps`).
pub fn steps_only(m: Mat) -> bool {
    model_steps(m) || m >= 17 && tab().is_some_and(|t| t.steps.get(m as usize).copied().unwrap_or(false))
}

pub fn facets(m: Mat) -> bool {
    model_bevel(m) || m >= 17 && tab().is_some_and(|t| t.facets.get(m as usize).copied().unwrap_or(false))
}

pub fn tubes(m: Mat) -> bool {
    m >= 17 && tab().is_some_and(|t| t.tubes.get(m as usize).copied().unwrap_or(false))
}

/// Ground drawn with a sharp border against other ground (no noisy blend).
pub fn crisp(m: Mat) -> bool {
    m >= 17 && tab().is_some_and(|t| t.crisp.get(m as usize).copied().unwrap_or(false))
}

/// Does material `m` fill only the lower half of its voxel?
#[inline]
pub fn slab(m: Mat) -> bool {
    m >= 17 && has(m, flag::SLAB)
}

/// Thin growth bodies pass through (store.rs `solid`).
#[inline]
pub fn passable(m: Mat) -> bool {
    m >= 17 && tab().is_some_and(|t| t.passable[m as usize])
}

/// The one flower standing through ground `m`'s grass: (sprite layer, share).
pub fn bloom(m: Mat) -> Option<(u32, f32)> {
    (m >= 17).then(|| tab().and_then(|t| t.bloom[m as usize])).flatten()
}

/// One kind of litter over a ground (`scatter` in its file).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scatter {
    /// Index into mesh/sprites.rs `LITTER`.
    pub litter: u8,
    /// Chance a 1 m square holds one, on average.
    pub share: f32,
    /// Only this many metres above the water at most, if set.
    pub shore: Option<f32>,
}

/// What lies scattered over ground `m` besides its own rule.
#[inline]
pub fn scatter(m: Mat) -> &'static [Scatter] {
    if m < 17 {
        return &[];
    }
    tab().and_then(|t| t.scatter.get(m as usize).copied()).unwrap_or(&[])
}

/// How grass grows on ground `m`: [sparse, dense, short], where its file says.
pub fn grass(m: Mat) -> Option<[f32; 3]> {
    (m >= 17).then(|| tab().and_then(|t| t.grass[m as usize])).flatten()
}

/// No substance (`MatTable::substance`).
const NONE_SUB: u8 = u8::MAX;

/// What material `m` is made of (world/substance.rs), if the library says.
/// A grain copy is its wood's.
pub fn substance(m: Mat) -> Option<crate::world::substance::Substance> {
    let t = tab()?;
    let k = *t.substance.get(t.base.get(m as usize).copied().unwrap_or(m) as usize)?;
    t.substances.get(k as usize).copied()
}

/// How hard material `m` is to dig or break, packed soil 1; infinite where
/// nothing breaks it (world/substance.rs).
pub fn hardness(m: Mat) -> f32 {
    substance(m).map_or(1.0, |s| s.hardness)
}

/// How fast material `m` weathers in a ruin, timber 1.
pub fn weathering(m: Mat) -> f32 {
    substance(m).map_or(1.0, |s| s.weathering)
}

/// Whether material `m` is bare rock to the site fields (world/named.rs).
pub fn rock(m: Mat) -> bool {
    tab().is_some_and(|t| t.rock.get(m as usize).copied().unwrap_or(false))
}

/// Whether material `m` is volcanic ground to the site fields.
pub fn volcanic(m: Mat) -> bool {
    tab().is_some_and(|t| t.volcanic.get(m as usize).copied().unwrap_or(false))
}

/// The tread class material `m` declares (creatures/sign.rs), if it does.
pub fn tread(m: Mat) -> Option<&'static str> {
    tab().and_then(|t| t.tread.get(m as usize).copied().flatten())
}

/// Moss painted over material `m`'s faces, packed for the shader (see
/// `MatTable::moss`), 0 for none.
pub fn moss(m: Mat) -> u32 {
    tab().and_then(|t| t.moss.get(m as usize).copied()).unwrap_or(0)
}

/// A `night_glow` that burns from dusk to dawn (`LampDef::bits`).
const NO_LAMP: u8 = 7 << 3;

/// When the lamp behind material `m` is lit, as `LampDef::bits`.
pub fn lamp(m: Mat) -> u32 {
    tab().and_then(|t| t.lamp.get(m as usize).copied()).unwrap_or(NO_LAMP) as u32
}

/// The painted moss (`MaterialDef::moss`) of the built-in materials, which
/// have no file to say it: ordinary bark and dark cliff rock. Plain stone has
/// none, since hundreds of buildings are made of it.
const BUILTIN_MOSS: [(Mat, f32); 2] = [(crate::world::material::BARK, 0.3), (crate::world::material::STONE_DARK, 0.26)];

/// A painted moss as the shader reads it (`MatTable::moss`).
fn pack_moss(share: f32, [r, g, b]: [u8; 3]) -> u32 {
    let share = (share.clamp(0.0, 1.0) * 100.0).round() as u32;
    if share == 0 {
        0
    } else {
        share | (r as u32) << 8 | (g as u32) << 16 | (b as u32) << 24
    }
}

/// Material `m`'s big polygons as the shader reads them (see
/// `MatTable::pans`), 0 for none.
pub fn pans(m: Mat) -> u32 {
    tab().and_then(|t| t.pans.get(m as usize).copied()).unwrap_or(0)
}

/// How long material `m` holds the wet after rain, 1 for ordinary ground
/// (`MaterialDef::holds`).
pub fn holds(m: Mat) -> f32 {
    tab().and_then(|t| t.holds.get(m as usize).copied()).unwrap_or(1.0)
}

/// The driving surface material `m` declares, if it does.
pub fn surface(m: Mat) -> Option<crate::world::surface::Surface> {
    tab().and_then(|t| t.surface.get(m as usize).copied().flatten())
}

/// A kelp plant drawn as loose strands from its marker voxel (flora.rs
/// `Form::Kelp`, mesh/sprites.rs `Herb::Kelp`): its colours as material ids
/// (0 for none) and its sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kelp {
    pub stipe: Mat,
    pub blade: Mat,
    /// A bull kelp's float; with one, the stipe is bare and the blades
    /// stream from the float.
    pub float: Mat,
    /// Stipes from one holdfast, [lo, hi].
    pub stems: [f32; 2],
    /// How wide a stipe is drawn, metres.
    pub width: f32,
    /// The plant's crown radius, metres: blade sizes scale with it.
    pub size: f32,
    /// How long a stipe is, as a share of the water over the holdfast at
    /// high water, [lo, hi]. The canopy's own length comes on top.
    pub reach: [f32; 2],
}

/// The kelp that marker material `m` stands for, if it is one.
pub fn kelp(m: Mat) -> Option<Kelp> {
    (m >= 17).then(|| tab().and_then(|t| t.kelp[m as usize])).flatten()
}

/// What material `m` grows as sprites: its `sprites` rule and leaf shape.
pub fn sprites(m: Mat) -> Option<(&'static str, Option<&'static str>)> {
    tab().and_then(|t| t.sprites[m as usize])
}

pub fn name(m: Mat) -> Option<&'static str> {
    tab().and_then(|t| t.names.get(m as usize).copied().flatten())
}

/// The colour of material `m`'s top face as a single linear RGB, about what
/// its texture averages to: a library recipe's base with a share of its alt,
/// or a rough colour for each built-in layer. For drawing a piece of the
/// ground lifted out of it (a kart race's ripple).
pub fn top_colour(m: Mat) -> [f32; 3] {
    let lin = |c: [f32; 3]| c.map(|v| (v / 255.0).clamp(0.0, 1.0).powf(2.2));
    let Some([top, _, _]) = faces(m) else { return lin([128.0, 128.0, 128.0]) };
    if top >= layer::COUNT {
        if let Some(r) = tab().and_then(|t| t.recipes.get((top - layer::COUNT) as usize)) {
            let c = match r.alt {
                Some(a) => [0, 1, 2].map(|i| r.base[i] * 0.75 + a[i] * 0.25),
                None => r.base,
            };
            return lin(c);
        }
    }
    lin(match top {
        layer::GRASS_TOP | layer::LEAVES | layer::PINE | layer::BIRCH_LEAVES => [92.0, 128.0, 58.0],
        layer::DIRT | layer::BARK | layer::BARK_TOP | layer::PLANKS => [120.0, 92.0, 64.0],
        layer::SAND => [214.0, 196.0, 150.0],
        layer::STONE_DARK => [74.0, 74.0, 78.0],
        layer::STONE_LIGHT => [176.0, 172.0, 166.0],
        layer::SNOW => [236.0, 240.0, 246.0],
        layer::BRICK => [150.0, 76.0, 60.0],
        layer::LEAVES_AUTUMN => [190.0, 110.0, 40.0],
        layer::BIRCH_BARK => [220.0, 216.0, 206.0],
        _ => [128.0, 128.0, 128.0],
    })
}

/// Every texture layer: the built-in ones plus one per library recipe.
pub fn layer_count() -> u32 {
    layer::COUNT + tab().map_or(0, |t| t.recipes.len() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Drift;

    #[test]
    fn a_drift_becomes_the_multiply_that_reaches_it() {
        // The declared colour divided by the texture's own, which is what
        // lets an author write the colours they want to see rather than
        // working out a multiplier against a pattern they cannot picture.
        let m = ratio([166.0, 152.0, 110.0], [146.0, 148.0, 116.0]);
        for (got, want) in m.iter().zip([1.137, 1.027, 0.948]) {
            assert!((got - want).abs() < 0.002, "{m:?}");
        }
        // Clamped to what the shader can carry, and left alone where the
        // texture is black and no multiply would reach anywhere.
        assert_eq!(ratio([255.0, 0.0, 128.0], [10.0, 200.0, 0.0]), [2.0, 0.0, 1.0]);
    }

    #[test]
    fn a_drift_is_declared_for_both_styles_or_each() {
        let both: Drift = serde_json::from_str("[[1, 2, 3], [4, 5, 6]]").unwrap();
        let (c, k) = both.pairs();
        assert_eq!(c.unwrap()[1], [4.0, 5.0, 6.0]);
        assert_eq!(k.unwrap()[0], [1.0, 2.0, 3.0]);
        let one: Drift = serde_json::from_str(r#"{"classic": [[1, 2, 3], [4, 5, 6]]}"#).unwrap();
        let (c, k) = one.pairs();
        assert!(c.is_none(), "a style with no pair keeps its class ramp");
        assert!(k.is_some());
    }
}

//! Coats: the colourings one species or plant comes in. A morph is what an
//! entry's file says about one colouring, a coat is the morph with its share
//! worked out, and the checks on both are here. Creatures and plants share
//! all of it; only a plant's slots are fixed (`Slot`), since a creature's are
//! the keys of its own `colors`.

use crate::world::material::Mat;
use super::*;

/// What a morph puts in one of an entry's colour slots: another material by
/// name (a plant's leaf, where the material already exists), or the range of
/// colour the slot is drawn in, as two ends in sRGB bytes with an optional
/// fourth emissive value. One colour is a range with both ends the same.
#[derive(Deserialize, Clone, Debug, PartialEq, schemars::JsonSchema)]
#[serde(untagged)]
pub enum Paint {
    /// A material by name. Plants only: a creature's colours are its own.
    Material(String),
    /// Two ends of a range.
    Range([Vec<f32>; 2]),
    /// One colour.
    One(Vec<f32>),
}

impl Paint {
    /// The two ends of the range, or None for a material by name.
    pub fn ends(&self) -> Option<(&[f32], &[f32])> {
        match self {
            Paint::Material(_) => None,
            Paint::Range([a, b]) => Some((a, b)),
            Paint::One(c) => Some((c, c)),
        }
    }
}

/// One named coat a species or plant comes in: the purple wisteria, the pale
/// hare, the white humpback. A morph says only what colour it changes, so
/// everything else about the individual is the entry's own. `shades` is how
/// many distinct draws it takes from inside its range, so one cluster of
/// purple wisteria is not quite the colour of the next.
///
/// A morph is not a species: it carries no shape, which is what separates it
/// from a `like` child. See docs/CREATURES.md, "Coats".
#[derive(Deserialize, Clone, Debug, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MorphDef {
    pub name: String,
    /// Relative, not a share: the entry's weights are normalised at load, so
    /// `9` and `1` give nine in ten and one in ten.
    #[serde(default = "crate::defaults::one")]
    pub weight: f32,
    /// How many distinct draws the coat is built from. 1, the default, is a
    /// continuous draw where the renderer can manage one and a single colour
    /// where it cannot: a creature's coat is a per-instance tint and costs
    /// nothing, while a plant's is a material and each shade is an atlas
    /// layer, so ask for more only where it will be seen.
    #[serde(default = "crate::defaults::one_u")]
    pub shades: u32,
    /// Slot name -> what fills it. A creature's slots are the keys of its own
    /// `colors`; a plant's are bark, leaf, flower, autumn and stalk.
    #[serde(default)]
    pub colors: HashMap<String, Paint>,
    #[serde(default)]
    #[allow(dead_code)] // read by people
    pub notes: String,
}

/// The name of the material generated for one slot of a plant's coat. One
/// per plant, slot, coat and shade, so it is unique however many plants share
/// a base material or a coat name.
pub fn coat_material(plant: &str, slot: &str, coat: &str, shade: u32, shades: u32) -> String {
    if shades <= 1 {
        format!("{plant}_{slot}@{coat}")
    } else {
        format!("{plant}_{slot}@{coat}.{shade}")
    }
}

/// The materials a plant wears in the coat it drew: slot -> material, in
/// `Slot::ALL` order, and None for a slot the coat leaves alone.
#[derive(Clone, Copy, Default, Debug)]
pub struct Worn(pub(super) [Option<Mat>; Slot::ALL.len()]);

impl Worn {
    /// The material worn in the slot of this name, as a morph's `colors`
    /// spells it. A name that is no slot wears nothing.
    pub fn get(&self, slot: &str) -> Option<Mat> {
        Slot::parse(slot).and_then(|s| self.of(s))
    }

    pub fn of(&self, slot: Slot) -> Option<Mat> {
        self.0[slot as usize]
    }
}

/// Carry a recipe's colours to a new one: the multiply that takes the
/// recipe's own base colour to `want` is applied to every colour in it, so a
/// blotched lilac repainted white stays blotched.
pub(super) fn repaint_recipe(r: &mut Recipe, want: &[f32]) {
    if want.len() < 3 {
        return;
    }
    let mul = [0, 1, 2].map(|i| if r.base[i] > 1.0 { (want[i] / r.base[i]).clamp(0.0, 8.0) } else { 1.0 });
    let put = |c: &mut [f32; 3]| *c = [0, 1, 2].map(|i| (c[i] * mul[i]).clamp(0.0, 255.0));
    put(&mut r.base);
    // The base lands exactly where the coat asked, whatever the multiply did.
    r.base = [want[0], want[1], want[2]];
    if let Some(a) = r.alt.as_mut() {
        put(a);
    }
    if let Some(c) = r.calm.as_mut() {
        put(&mut c.base);
        if let Some(a) = c.alt.as_mut() {
            put(a);
        }
    }
}

/// A colour slot of a plant: one of the materials it is drawn in, which a
/// morph may paint. Files name a slot by a string (the keys of a morph's
/// `colors`), and `parse` is the one place those strings are read.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    Bark,
    Leaf,
    Flower,
    Autumn,
    Stalk,
}

impl Slot {
    /// Every slot, in the order `Worn` keeps them.
    pub const ALL: [Slot; 5] = [Slot::Bark, Slot::Leaf, Slot::Flower, Slot::Autumn, Slot::Stalk];

    /// The slot a file calls `name`, or None where it is no slot.
    pub fn parse(name: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|s| s.name() == name)
    }

    /// What files call it.
    pub const fn name(self) -> &'static str {
        match self {
            Slot::Bark => "bark",
            Slot::Leaf => "leaf",
            Slot::Flower => "flower",
            Slot::Autumn => "autumn",
            Slot::Stalk => "stalk",
        }
    }
}

/// The slots a plant's morph may paint, as files name them.
pub const PLANT_SLOTS: [&str; 5] = [Slot::Bark.name(), Slot::Leaf.name(), Slot::Flower.name(), Slot::Autumn.name(), Slot::Stalk.name()];

/// A morph with its weights worked out: what share of individuals wear it.
#[derive(Clone, Debug)]
pub struct Coat {
    pub name: String,
    /// Share of individuals, the entry's weights normalised to 1.
    pub share: f32,
    pub shades: u32,
    /// Slot -> what fills it, in a fixed order so a build is reproducible.
    pub paint: Vec<(String, Paint)>,
}

/// Morph defs to coats, weights normalised. An entry with no morphs has no
/// coats at all rather than one default coat, so nothing downstream has to
/// treat "one coat" as a special case of plain.
/// The coats an entry comes in, for an entry that is not in the library as it
/// stands: the EDIT page's own copy of one (src/editor).
pub fn coats_of(morphs: &[MorphDef]) -> Vec<Coat> {
    coats(morphs)
}

pub(super) fn coats(morphs: &[MorphDef]) -> Vec<Coat> {
    let total: f32 = morphs.iter().map(|m| m.weight.max(0.0)).sum();
    if morphs.is_empty() || total <= 0.0 {
        return Vec::new();
    }
    morphs
        .iter()
        .map(|m| {
            let mut paint: Vec<(String, Paint)> = m.colors.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            paint.sort_by(|a, b| a.0.cmp(&b.0));
            Coat {
                name: m.name.clone(),
                share: m.weight.max(0.0) / total,
                shades: m.shades.max(1),
                paint,
            }
        })
        .collect()
}

/// An entry's coats: each must name itself once, weigh something, and paint
/// only slots the entry has. `mats` says whether a slot may be filled by
/// naming another material (plants can, since their colour is a material; a
/// creature's colours are its own).
pub fn check_morphs(morphs: &[MorphDef], slots: &[String], mats: bool, what: &str, lib: &Library, out: &mut Vec<String>) {
    if morphs.is_empty() {
        return;
    }
    let mut seen: Vec<&str> = Vec::new();
    for m in morphs {
        if m.name.is_empty() {
            out.push(format!("{what}: a morph with no name"));
        }
        if seen.contains(&m.name.as_str()) {
            out.push(format!("{what}: two morphs called {}", m.name));
        }
        seen.push(&m.name);
        if !(m.weight > 0.0) {
            out.push(format!("{what}: morph {}: weight must be above 0", m.name));
        }
        if !(1..=8).contains(&m.shades) {
            out.push(format!("{what}: morph {}: shades must be 1 to 8", m.name));
        }
        for (slot, paint) in &m.colors {
            if !slots.iter().any(|s| s == slot) {
                out.push(format!("{what}: morph {}: {slot} is not one of its colours ({})", m.name, slots.join(", ")));
            }
            match paint {
                Paint::Material(n) => {
                    if !mats {
                        out.push(format!("{what}: morph {}: {slot} must be a colour, not the material {n}", m.name));
                    } else if lib.material(n).is_none() && !lib.materials.iter().any(|d| &d.name == n) {
                        out.push(format!("{what}: morph {}: unknown material {n}", m.name));
                    }
                }
                _ => {
                    let (a, b) = paint.ends().unwrap();
                    for c in [a, b] {
                        if !(3..=4).contains(&c.len()) {
                            out.push(format!("{what}: morph {}: {slot} wants 3 or 4 numbers, not {}", m.name, c.len()));
                        } else if c[..3].iter().any(|v| !(0.0..=255.0).contains(v)) {
                            out.push(format!("{what}: morph {}: {slot} is outside 0..255", m.name));
                        }
                    }
                    if a.len() != b.len() {
                        out.push(format!("{what}: morph {}: {slot}: one end glows and the other does not", m.name));
                    }
                }
            }
        }
    }
    if morphs.len() == 1 && morphs[0].colors.is_empty() {
        out.push(format!("{what}: one morph that paints nothing does nothing"));
    }
}

/// The coats as they come out: rare enough to never be met, or so close to
/// each other that nobody could tell them apart, and both are mistakes worth
/// catching before the world is built.
pub fn check_coats(coats: &[Coat], what: &str, out: &mut Vec<String>) {
    for c in coats {
        if c.share < MIN_SHARE {
            out.push(format!("{what}: morph {}: one in {:.0} is too rare to ever be met", c.name, 1.0 / c.share.max(1e-9)));
        }
        // Shades are taken along the range, so a wide `shades` over a narrow
        // range asks for steps nobody could see.
        for (_, paint) in &c.paint {
            let Some((a, b)) = paint.ends() else { continue };
            // A malformed colour is `check_morphs`'s to report; say nothing
            // about it twice and do not reach past its end.
            if a.len() < 3 || b.len() < 3 {
                continue;
            }
            let d = [0, 1, 2].map(|i| a[i] - b[i]);
            let span = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if c.shades > 1 && span / ((c.shades - 1) as f32) < MIN_STEP {
                out.push(format!("{what}: morph {}: {} shades over a range {span:.0} wide are steps of under {MIN_STEP}", c.name, c.shades));
            }
        }
    }
    // The middle of each range, per slot, so two coats are compared as the
    // player would see them rather than end against end.
    let mid = |c: &Coat, slot: &str| -> Option<[f32; 3]> {
        c.paint
            .iter()
            .find(|(s, _)| s == slot)
            .and_then(|(_, p)| p.ends())
            .filter(|(a, b)| a.len() >= 3 && b.len() >= 3)
            .map(|(a, b)| [0, 1, 2].map(|i| (a[i] + b[i]) * 0.5))
    };
    for (i, a) in coats.iter().enumerate() {
        for b in &coats[i + 1..] {
            let slots: Vec<&str> = a.paint.iter().map(|(s, _)| s.as_str()).filter(|s| b.paint.iter().any(|(t, _)| t == s)).collect();
            if slots.is_empty() {
                continue;
            }
            let apart = slots.iter().filter_map(|s| Some((mid(a, s)?, mid(b, s)?))).map(|(x, y)| {
                let d = [0, 1, 2].map(|i| x[i] - y[i]);
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            });
            // Two coats are told apart if any one slot differs enough, so it
            // is the widest gap that matters.
            let worst = apart.fold(f32::NEG_INFINITY, f32::max);
            if worst.is_finite() && worst < MIN_APART {
                out.push(format!("{what}: morphs {} and {} are the same colour to look at", a.name, b.name));
            }
        }
    }
}

/// Where a creature's coats actually land. A coat is one affine map over
/// every colour in the model (variety::Repaint), fitted from the colours it
/// names, so a coat naming one colour out of six can only stretch the other
/// five to fit. Worth reporting when that stretch drives a colour past white,
/// which is where it stops looking like a coat and starts looking broken.
pub fn check_fit(coats: &[Coat], colors: &HashMap<String, Vec<f32>>, what: &str, out: &mut Vec<String>) {
    let lin = |c: &[f32]| {
        let v = crate::defs::linear_colour(c);
        [v[0], v[1], v[2]]
    };
    // Back to sRGB bytes, so a miss is reported in the numbers the morph was
    // written in.
    let srgb = |c: [f32; 3]| c.map(|v| v.max(0.0).powf(1.0 / 2.2) * 255.0);
    let apart = |a: [f32; 3], b: [f32; 3]| {
        let d = [0, 1, 2].map(|i| a[i] - b[i]);
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    };
    for (coat, wear) in coats.iter().zip(crate::variety::wears(coats, colors)) {
        // Can the coat reach the colours it asked for? One tint repaints the
        // whole model at once, so it can take every colour lighter, darker or
        // warmer together, but it cannot send two of them different ways: a
        // blue body to red and a green thorax to brown is not one tint.
        for (slot, paint) in &coat.paint {
            let (Some(base), Some((a, b))) = (colors.get(slot), paint.ends()) else {
                continue;
            };
            if base.len() < 3 || a.len() < 3 || b.len() < 3 {
                continue;
            }
            for (t, want) in [(0.0f32, a), (1.0, b)] {
                let miss = apart(srgb(wear.at(t).of(lin(base))), srgb(lin(want)));
                if miss > REACH {
                    out.push(format!(
                        "{what}: morph {} cannot reach {slot}: one tint repaints a whole model, so it lands {miss:.0} away at {}",
                        coat.name,
                        srgb(wear.at(t).of(lin(base))).map(|v| v.round() as i32).iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
                    ));
                    break;
                }
            }
        }
        // A glow: one gain over the whole model, so it can make the glowing
        // colours burn brighter or dimmer together, but cannot light a colour
        // that does not glow, and cannot send two glows different ways.
        for (slot, paint) in &coat.paint {
            let (Some(base), Some((a, b))) = (colors.get(slot), paint.ends()) else {
                continue;
            };
            for (t, want) in [(0.0f32, a), (1.0, b)] {
                let Some(&w) = want.get(3) else { continue };
                let g = base.get(3).copied().unwrap_or(0.0);
                if g <= 0.0 && w > 0.0 {
                    out.push(format!(
                        "{what}: morph {}: {slot} does not glow, and a coat can only make a glow brighter or dimmer, not light a colour",
                        coat.name
                    ));
                    break;
                }
                if g > 0.0 && w > 0.0 {
                    let gain = wear.at(t).glow;
                    if (gain * g / w - 1.0).abs() > GLOW_REACH {
                        out.push(format!(
                            "{what}: morph {}: {slot} glows at {:.2}, not the {w} it asked for: one gain brightens every glowing colour at once",
                            coat.name,
                            gain * g
                        ));
                        break;
                    }
                }
            }
        }
        // And where does it leave the colours it said nothing about?
        for (slot, rgb) in colors {
            if rgb.len() < 3 || coat.paint.iter().any(|(s, _)| s == slot) {
                continue;
            }
            let worst = [0.0f32, 1.0].into_iter().flat_map(|t| wear.at(t).of(lin(rgb))).fold(0.0f32, f32::max);
            if worst > BLOWN {
                out.push(format!(
                    "{what}: morph {} sends {slot} past white ({worst:.1} of it): it names {} of its {} colours, so name more of them or paint a nearer colour",
                    coat.name,
                    coat.paint.len(),
                    colors.len()
                ));
            }
        }
    }
}

/// How far past white a coat may send one of a model's colours before it is a
/// mistake rather than a bright coat.
pub const BLOWN: f32 = 1.35;
/// How near a coat must land to the colour it declared, in sRGB. Generous: a
/// few counts off is invisible, and the point is to catch a coat asking for
/// something one tint cannot do at all.
pub const REACH: f32 = 24.0;
/// How far, as a fraction, a coat's glow may land from the one it asked for.
pub const GLOW_REACH: f32 = 0.2;

/// The rarest coat worth declaring: below about one in five hundred an
/// individual wearing it is never met, and the morph is dead weight.
pub const MIN_SHARE: f32 = 0.002;
/// How far apart two coats must be in sRGB to read as different colours.
pub const MIN_APART: f32 = 12.0;
/// The smallest step between shades of one coat worth drawing separately.
pub const MIN_STEP: f32 = 3.0;

/// A biome asking for coats must name ones the entry has, and must not ask at
/// all of an entry that comes in only one colouring.
pub fn check_pick(pick: &Option<MorphPick>, coats: &[Coat], entry: &str, what: &str, out: &mut Vec<String>) {
    let Some(pick) = pick else { return };
    if coats.is_empty() {
        out.push(format!("{what}: {entry} comes in one colouring, so it has no morph to pick"));
        return;
    }
    for n in pick.names() {
        if !coats.iter().any(|c| c.name == n) {
            let have: Vec<&str> = coats.iter().map(|c| c.name.as_str()).collect();
            out.push(format!("{what}: {entry} has no morph {n} (it has {})", have.join(", ")));
        }
    }
    if let MorphPick::Weights(w) = pick {
        if w.is_empty() || w.values().all(|v| *v <= 0.0) {
            out.push(format!("{what}: {entry}: the morph weights are all zero"));
        }
        if let Some((n, _)) = w.iter().find(|(_, v)| **v < 0.0) {
            out.push(format!("{what}: {entry}: morph {n} has a negative weight"));
        }
    }
}

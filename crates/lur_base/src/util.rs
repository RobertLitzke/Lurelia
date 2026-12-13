//! Small helpers shared by every layer, with no knowledge of the game.

use std::hash::{BuildHasherDefault, Hasher};

/// A thread's scheduling priority, relative to its process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    /// Background work that may wait: the chunk workers.
    Lowest = -2,
    /// The frame loop, so nothing at normal priority (another program, a
    /// build) can hold its core.
    AboveNormal = 1,
}

/// Set the calling thread's priority. Windows only; elsewhere it does nothing.
/// A thread set to the lowest allocates from a heap of its own (`alloc`), so
/// it never holds a lock the main thread waits on.
pub fn set_thread_priority(p: Priority) {
    if p == Priority::Lowest {
        crate::alloc::own_heap();
    }
    #[cfg(windows)]
    {
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        }
        unsafe {
            SetThreadPriority(GetCurrentThread(), p as i32);
        }
    }
    #[cfg(not(windows))]
    let _ = p;
}

/// The "Fx" hash used inside rustc: one rotate, xor and multiply per word.
/// Several times faster than the standard SipHash for the small integer keys
/// of the voxel store, the streamer and the world grids, and deterministic,
/// so iterating a map gives the same order on every run. It is not resistant
/// to crafted keys, which doesn't matter here.
#[derive(Default, Clone, Copy)]
pub struct FxHasher {
    hash: u64,
}

const K: u64 = 0x517c_c1b7_2722_0a95;

impl FxHasher {
    #[inline]
    fn add(&mut self, w: u64) {
        self.hash = (self.hash.rotate_left(5) ^ w).wrapping_mul(K);
    }
}

impl Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            self.add(u64::from_le_bytes(b));
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }
}

/// Compass bearing of a ground-plane vector (x east, y = world +Z, south),
/// radians clockwise from north.
pub fn bearing(v: glam::Vec2) -> f32 {
    v.x.atan2(-v.y).rem_euclid(std::f32::consts::TAU)
}

/// An angle wrapped into [-pi, pi).
#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// `from` turned toward `to` by fraction `k` of the shorter way round.
#[inline]
pub fn turn_toward(from: f32, to: f32, k: f32) -> f32 {
    from + wrap_angle(to - from) * k
}

/// The yaw (the game's convention: forward is (-sin, 0, -cos)) that faces
/// along the horizontal part of `d`.
#[inline]
pub fn yaw_of(d: glam::Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}

/// `a` moved toward `b` by fraction `t`. It is written as `a + (b - a) * t`
/// and must stay so: world generation is compared bit for bit, and the other
/// way of writing it rounds differently.
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// `lerp` between the two ends of a range, as the library writes one.
#[inline]
pub fn lerp_range(r: [f32; 2], t: f32) -> f32 {
    r[0] + (r[1] - r[0]) * t
}

/// `lerp` of each channel of a colour. `t` is not clamped.
#[inline]
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// A seed key from a name (FNV-1a), not from a place in a list: a new biome,
/// plant or event sorts in among the old ones, and a seed made from an index
/// would move everything after it in every world already made.
pub fn name_key(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// The nearest point to `p` on the segment `a`-`b` and how far along it that
/// is (0 at `a`, 1 at `b`). The squared length is held to at least 1e-6, so a
/// segment of no length gives `a`. The callers take whichever distance they
/// need from the point.
#[inline]
pub fn seg_near3(a: glam::Vec3, b: glam::Vec3, p: glam::Vec3) -> (glam::Vec3, f32) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + ab * t, t)
}

/// A square grid of `n` by `n` values read between its cells. `x` and `z` are
/// in cells, 0 at the middle of the first one, and are held to the grid, so a
/// point outside it reads the nearest edge.
#[inline]
pub fn bilinear(v: &[f32], n: usize, x: f32, z: f32) -> f32 {
    let fx = x.clamp(0.0, (n - 1) as f32);
    let fz = z.clamp(0.0, (n - 1) as f32);
    let (x0, z0) = (fx as usize, fz as usize);
    let (x1, z1) = ((x0 + 1).min(n - 1), (z0 + 1).min(n - 1));
    let (tx, tz) = (fx - x0 as f32, fz - z0 as f32);
    let a = v[z0 * n + x0] * (1.0 - tx) + v[z0 * n + x1] * tx;
    let b = v[z1 * n + x0] * (1.0 - tx) + v[z1 * n + x1] * tx;
    a * (1.0 - tz) + b * tz
}

pub type FxBuild = BuildHasherDefault<FxHasher>;
pub type FxHashMap<K, V> = std::collections::HashMap<K, V, FxBuild>;
pub type FxHashSet<K> = std::collections::HashSet<K, FxBuild>;

/// Smooth a square grid in place: a box blur of radius `r` cells applied
/// twice (close to a tent filter), edges clamped. Each pass keeps a running
/// sum along rows and columns, so the cost doesn't grow with `r`.
pub fn blur(g: &mut [f32], n: usize, r: i32) {
    if r <= 0 || n == 0 {
        return;
    }
    let mut tmp = vec![0.0f32; n * n];
    for _ in 0..2 {
        box_pass(g, &mut tmp, n, r);
    }
}

fn box_pass(g: &mut [f32], tmp: &mut [f32], n: usize, r: i32) {
    let w = (2 * r + 1) as f32;
    let at = |i: i32| i.clamp(0, n as i32 - 1) as usize;
    // Rows into tmp.
    for z in 0..n {
        let row = &g[z * n..z * n + n];
        let mut s: f32 = (-r..=r).map(|k| row[at(k)]).sum();
        for x in 0..n {
            tmp[z * n + x] = s / w;
            s += row[at(x as i32 + r + 1)] - row[at(x as i32 - r)];
        }
    }
    // Columns back into g.
    for x in 0..n {
        let mut s: f32 = (-r..=r).map(|k| tmp[at(k) * n + x]).sum();
        for z in 0..n {
            g[z * n + x] = s / w;
            s += tmp[at(z as i32 + r + 1) * n + x] - tmp[at(z as i32 - r) * n + x];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One running-sum pass matches a direct average with clamped edges.
    #[test]
    fn blur_matches_direct_average() {
        let n = 9;
        let g: Vec<f32> = (0..n * n).map(|i| ((i * 37) % 11) as f32).collect();
        let r = 2;
        let mut fast = g.clone();
        let mut tmp = vec![0.0; n * n];
        box_pass(&mut fast, &mut tmp, n, r);
        let at = |i: i32| i.clamp(0, n as i32 - 1) as usize;
        for z in 0..n as i32 {
            for x in 0..n as i32 {
                let mut s = 0.0;
                for dz in -r..=r {
                    for dx in -r..=r {
                        s += g[at(z + dz) * n + at(x + dx)];
                    }
                }
                let want = s / ((2 * r + 1) * (2 * r + 1)) as f32;
                assert!((fast[z as usize * n + x as usize] - want).abs() < 1e-3);
            }
        }
    }
}

/// Copy a save file that would not load to `<name>.bad` and say why, so the
/// next save -- which will be written from whatever did load -- replaces the
/// file but not the only copy of what was in it. Returns where the copy went.
pub fn set_aside(path: &std::path::Path, why: impl std::fmt::Display) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".bad");
    let bad = path.with_file_name(name);
    match std::fs::copy(path, &bad) {
        Ok(_) => eprintln!("{}: {why}; a copy is kept at {}", path.display(), bad.display()),
        Err(e) => eprintln!("{}: {why}; and it could not be copied aside ({e})", path.display()),
    }
    bad
}

/// For one field of a save file: a value this build cannot read (a style or a
/// game mode whose name has changed) becomes the default rather than failing
/// the whole file and taking every other field with it.
/// `#[serde(deserialize_with = "crate::util::or_default")]`.
pub fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + serde::de::DeserializeOwned,
{
    let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

/// Write 8-bit pixels to `path` as a PNG: RGBA when there are four bytes a
/// pixel, RGB when there are three.
pub fn save_png(path: impl AsRef<std::path::Path>, w: u32, h: u32, px: &[u8]) -> std::io::Result<()> {
    let colour = match px.len() / (w as usize * h as usize).max(1) {
        3 => png::ColorType::Rgb,
        _ => png::ColorType::Rgba,
    };
    let file = std::fs::File::create(path)?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(colour);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(px)?;
    Ok(())
}

/// An enum whose values are named in the library's JSON, and only those
/// names. A misspelt name fails to parse where it is written, and a value
/// added here is a compile error in every `match` that has not been told
/// what it means -- where a string with a `_ =>` arm ran the default.
///
/// Each variant states its JSON name. The enum gets `NAMES` (the editor's
/// pick lists), `name()` and `parse()`.
#[macro_export]
macro_rules! named {
    ($(#[$m:meta])* $vis:vis enum $T:ident { $($(#[$vm:meta])* $V:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        $vis enum $T {
            $($(#[$vm])* #[serde(rename = $s)] $V),+
        }

        // Not every enum uses every helper.
        #[allow(dead_code)]
        impl $T {
            pub const ALL: &'static [$T] = &[$($T::$V),+];
            pub const NAMES: &'static [&'static str] = &[$($s),+];

            pub fn name(self) -> &'static str {
                match self {
                    $($T::$V => $s),+
                }
            }

            pub fn parse(s: &str) -> Option<$T> {
                match s {
                    $($s => Some($T::$V),)+
                    _ => None,
                }
            }
        }

        impl std::fmt::Display for $T {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}
pub use crate::named;

/// A small fast generator: xorshift32. Seeded per voice and per channel, so
/// the left and right ears hear independent noise (a bed that is the same in
/// both ears sits in the middle of the head).
#[derive(Clone)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    #[inline]
    pub fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// 0 to 1.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// -1 to 1: white noise.
    #[inline]
    pub fn bi(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

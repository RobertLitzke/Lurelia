//! The palette of a mesh: the materials its quads name by a byte.

use crate::world::material::{Mat, AIR};

/// A chunk's materials, for quads whose material fields hold a byte. Index 0
/// is always id 0 ("none" in the blend, crisp and tint fields). A model's
/// mesh keeps its palette slots as they are (`identity`): they are bytes
/// already and its shader reads them as slots.
#[derive(Default, Clone)]
pub struct Palette {
    pub ids: Vec<Mat>,
    /// The index of each id in `ids`, 0 for none yet.
    local: Vec<u8>,
    pub identity: bool,
    /// Materials past the 256th, drawn as the first one in the chunk.
    pub over: u32,
}

impl Palette {
    /// Empty, for a new chunk; `identity` for a model.
    pub fn reset(&mut self, identity: bool) {
        for &m in &self.ids {
            if let Some(l) = self.local.get_mut(m as usize) {
                *l = 0;
            }
        }
        self.ids.clear();
        self.ids.push(AIR);
        self.identity = identity;
        self.over = 0;
    }

    /// The index material `m` is drawn with, adding it if it is new.
    #[inline]
    pub fn index(&mut self, m: Mat) -> u32 {
        if self.identity || m == AIR {
            return m as u32 & 255;
        }
        if self.ids.is_empty() {
            self.reset(false);
        }
        let i = m as usize;
        if i >= self.local.len() {
            self.local.resize(i + 1, 0);
        }
        match self.local[i] {
            0 if self.ids.len() >= 256 => {
                self.over += 1;
                1
            }
            0 => {
                self.local[i] = self.ids.len() as u8;
                self.ids.push(m);
                self.local[i] as u32
            }
            l => l as u32,
        }
    }

    /// The id at index `l` (tests and tools reading a mesh back).
    pub fn id(&self, l: u32) -> Mat {
        if self.identity {
            return l as Mat;
        }
        self.ids.get(l as usize).copied().unwrap_or(AIR)
    }

    /// The ids alone, for a mesh handed to another thread.
    pub fn shipped(&self) -> Palette {
        Palette { ids: self.ids.clone(), local: Vec::new(), identity: self.identity, over: self.over }
    }
}

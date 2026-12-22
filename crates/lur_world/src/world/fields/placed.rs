//! The things the chronicle puts in a world as lists: placed structures and
//! when they stand, items, tubes, growths, points of interest, lamps and vents.

use super::*;

/// When a placed structure stands (chronicle `place` `when`): the rest of
/// the time its plot is empty. Every condition given must hold.
#[derive(serde::Deserialize, Clone, Debug, Default, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct When {
    /// Hours of the day it stands, [from, to); past midnight wraps ([23, 3]).
    #[serde(default)]
    pub hours: Option<[f32; 2]>,
    /// Seen only from at least this far away, metres: it is gone by the
    /// time you get there, and back once you have gone.
    #[serde(default)]
    pub far: Option<f32>,
    /// Seen only from within this distance, metres.
    #[serde(default)]
    pub near: Option<f32>,
    /// true: stands only while the moon is out (the sun more than 5 degrees
    /// down, where the moonlight is half faded in), so it follows dusk and
    /// dawn through the year; false: only while it is not.
    #[serde(default)]
    pub moon: Option<bool>,
}

impl When {
    /// Whether it stands at `hour` with the player `dist` m away and the
    /// moon out or not (`moon_out`), given whether it stood a moment ago
    /// (`was`): distances switch with 20 m of slack so it doesn't flicker at
    /// the line.
    pub fn stands(&self, hour: f32, dist: f32, moon_out: bool, was: bool) -> bool {
        let slack = if was { 0.0 } else { 20.0 };
        let hours = self.hours.is_none_or(|[a, b]| if a <= b { hour >= a && hour < b } else { hour >= a || hour < b });
        let far = self.far.is_none_or(|f| dist > f + slack);
        let near = self.near.is_none_or(|n| dist < n - slack);
        let moon = self.moon.is_none_or(|m| m == moon_out);
        hours && far && near && moon
    }
}

#[cfg(test)]
mod when_tests {
    use super::When;

    #[test]
    fn hours_wrap_past_midnight_and_far_has_slack() {
        let w = When {
            hours: Some([23.0, 3.0]),
            far: Some(70.0),
            near: None,
            moon: None,
        };
        assert!(w.stands(1.0, 200.0, true, false) && w.stands(23.5, 200.0, true, false));
        assert!(!w.stands(12.0, 200.0, false, true));
        // Gone once you come within 70 m; back only past 90 m.
        assert!(!w.stands(1.0, 60.0, true, true));
        assert!(!w.stands(1.0, 80.0, true, false));
        assert!(w.stands(1.0, 95.0, true, false));
        assert!(w.stands(1.0, 80.0, true, true));
    }

    #[test]
    fn moon_follows_the_moon_not_the_clock() {
        let w = When {
            moon: Some(true),
            ..Default::default()
        };
        assert!(w.stands(13.0, 0.0, true, false), "the hour doesn't matter, only the moon");
        assert!(!w.stands(1.0, 0.0, false, true));
    }
}

/// A structure stamped into the world.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Placed {
    /// Index into `World::shapes`.
    pub shape: usize,
    /// Library structure index (for names and tags).
    pub def: usize,
    /// World voxel of the rotated footprint's minimum corner at ground level.
    pub origin: [i32; 3],
    pub rot: u8,
    /// Years since abandonment, for decay (0: kept up, or never built to decay).
    pub age: f32,
    /// Event that put it here.
    #[allow(dead_code)] // provenance, for tools
    pub cause: u16,
    pub seed: u32,
}

impl Placed {
    pub fn footprint(&self, shapes: &[Shape]) -> (i32, i32, i32, i32) {
        let s = &shapes[self.shape];
        let (w, d) = super::shape::rotated_size(s.size, self.rot);
        (self.origin[0], self.origin[2], self.origin[0] + w, self.origin[2] + d)
    }
}

/// A pickup the world hides: skystone fragments, caches.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub kind: String,
    pub pos: Vec3,
    #[allow(dead_code)] // recorded by the events, not drawn yet
    pub size: f32,
    #[allow(dead_code)] // provenance, for tools
    pub cause: u16,
    /// Lies on the surface: the game sets it on the ground it finds there.
    pub surface: bool,
}

/// One segment of a carved tunnel (lava tubes), metres.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tube {
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
    /// Material lining the roof of the tunnel (0: bare rock).
    pub lining: Mat,
    /// Material of the rock all round the tunnel, floor included, under the
    /// lining (0: the ground's own rock).
    pub wall: Mat,
    /// Its cave kind, one more than its place in `World::caves` (0: none,
    /// carved the old way: a round tube with a flat floor).
    #[serde(default)]
    pub cave: u16,
    /// Laid by a `cave_system`, or of a built kind (`bays`): its radius is the size it is meant to be
    /// there, so its kind's pacing doesn't swell or pinch it, and it ends in
    /// a round wall where it ends. Other cave tubes run on past their ends
    /// as far as their widest room reaches, which worlds are built round.
    #[serde(default)]
    pub laid: bool,
    /// How far along its passage it begins, metres: where a built kind
    /// counts its bays from.
    #[serde(default)]
    pub along: f32,
}

/// Something the chronicle asks to grow at an exact spot (a banyan on a
/// tower's ledge, a vine curtain hanging from it): plant name, base, and the
/// way out from the rock.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Growth {
    pub plant: String,
    pub at: Vec3,
    pub out: Vec2,
    /// The seed to grow it from. An event that needs to know the tree's
    /// shape at chronicle time (where a canopy platform goes on the trunk)
    /// grows it itself and passes the seed it used, so flora grows the same
    /// tree. None takes one from the growth's place in the list.
    pub seed: Option<u32>,
}

/// A point of interest the chronicle made, for the gazetteer and validation.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Poi {
    pub name: String,
    pub pos: Vec2,
    #[allow(dead_code)] // provenance, for tools
    pub cause: u16,
}

/// One point light in the world, in metres and linear colour.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct WorldLamp {
    pub pos: Vec3,
    pub reach: f32,
    pub colour: [f32; 3],
    pub strength: f32,
    /// Lit only from dusk to dawn (a street lamp, a market's strings).
    pub after_dark: bool,
}

/// A place that breathes particles all the time (event `spring`, a chimney):
/// the game trickles `fx` from it while the camera is near.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct WorldVent {
    pub pos: Vec3,
    /// The effect, a `library/fx/` name.
    pub fx: String,
    /// Particles a second.
    pub rate: f32,
    /// How far across the vent is, metres: each particle starts somewhere in it.
    pub spread: f32,
}

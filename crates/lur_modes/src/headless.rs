//! What `Game` holds round an activity, for tests that run one without a
//! window: seat 0's body and ride, a store, the creatures and a save folder,
//! and a fixed step taken in `Game::fixed_step`'s order.

use crate::entities::Entities;
use crate::modes::{Actions, Activity, ActivityCtx};
use crate::player::{MoveInput, Player};
use crate::ride::Ride;
use crate::world::clock::STEP;
use crate::world::material::Mat;
use crate::world::store::Store;
use glam::{Vec2, Vec3};
use std::path::PathBuf;

/// The shipped library, loaded once for the test binary. The guns of a
/// match and the weapons of a race are shipped content, and neither game
/// can be made without them.
pub(crate) fn shipped() -> &'static lur_world::library::Library {
    static LIB: std::sync::OnceLock<lur_world::library::Library> = std::sync::OnceLock::new();
    LIB.get_or_init(|| {
        let (lib, errs) = lur_world::library::Library::load(&lur_world::library::data_root());
        assert!(errs.is_empty(), "{errs:#?}");
        lib
    })
}

pub(crate) struct Bench {
    pub player: Player,
    pub ride: Ride,
    pub store: Store,
    pub ents: Entities,
    /// A folder of this bench's own in the temp folder, removed when the
    /// bench is dropped: a finished race writes records, and those must
    /// not land in the repository's saves.
    pub saves: PathBuf,
    /// The voxels the activity asked to change in the last step. Nothing
    /// applies them: the tests' stores stay as they were made.
    pub edits: Vec<([i32; 3], Mat)>,
    /// What the activity handed over after the last step, which `Game`
    /// takes then and there (`Game::with_activity`): whether it wanted the
    /// world cleaned, how many cues it had, its note for seat 0 and seat
    /// 0's moments.
    pub cleaned: bool,
    pub cues: usize,
    pub note: Option<String>,
    pub moments: Vec<crate::juice::Moment>,
    /// Fixed steps taken.
    pub steps: usize,
}

impl Bench {
    /// Seat 0 standing at `at` on `store`, with no guests and no animals.
    pub fn new(store: Store, at: Vec3) -> Bench {
        static BENCHES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let k = BENCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Bench {
            player: Player::new(at, 0.0),
            ride: Ride::default(),
            store,
            ents: Entities::new(Default::default(), 1),
            saves: std::env::temp_dir().join(format!("lurelia_modes_test_{}_{k}", std::process::id())),
            edits: Vec::new(),
            cleaned: false,
            cues: 0,
            note: None,
            moments: Vec::new(),
            steps: 0,
        }
    }

    /// One frame holding one fixed step, as `Game` runs them: the frame's
    /// keys, the activity's step and what it hands over after one (a race
    /// lays nothing until its wish for a clean world has been taken), and
    /// then, unless the activity has the world paused, seat 0's body and
    /// ride and `after_bodies` for an activity that holds the rides.
    pub fn step(&mut self, a: &mut dyn Activity, input: &MoveInput, actions: &mut Actions) {
        let (mut shot, mut polish) = (false, Default::default());
        self.edits.clear();
        macro_rules! cx {
            () => {
                ActivityCtx {
                    player: &mut self.player,
                    ride: &mut self.ride,
                    guests: &mut [],
                    store: &self.store,
                    ents: &mut self.ents,
                    models: &[],
                    sea: 0.0,
                    land: None,
                    slopes: false,
                    screenshot_request: &mut shot,
                    edits: &mut self.edits,
                    polish: &mut polish,
                    saves: &self.saves,
                }
            };
        }
        let mut cx = cx!();
        a.frame(&mut cx, input, actions, STEP);
        a.step(cx, input);
        self.steps += 1;
        self.cleaned = a.wants_world_clean();
        self.cues = a.cues(self.player.eye(1.0), &mut Vec::new()).len();
        self.note = a.note(0);
        self.moments = a.moments(0);
        if a.pauses_world() {
            return;
        }
        self.player.update(&mut self.ride, input, &self.store, 0.0, (0.0, Vec2::ZERO), false, STEP);
        if a.holds_rides() {
            a.after_bodies(cx!());
        }
    }

    /// `secs` of the activity with nobody touching the controls.
    pub fn run(&mut self, a: &mut dyn Activity, secs: f32) {
        let (input, mut actions) = (MoveInput::default(), Actions::default());
        for _ in 0..(secs / STEP).round() as usize {
            self.step(a, &input, &mut actions);
        }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.saves);
    }
}

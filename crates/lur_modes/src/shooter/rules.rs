//! What kind of match the arena is playing: the `Rules` trait, and the
//! deathmatch, which is the arena with nothing added.
//!
//! The arena (`mod.rs`) runs what every match shares: the fighters, the
//! bots, the guns, the pads, the dead, the seats, the cameras and the HUD's
//! own parts. Wherever it used to ask which game this is, it now calls one
//! of the hooks here, and a ruleset answers. Every hook has a default that
//! is the deathmatch's answer, so a ruleset writes only what it changes.
//!
//! The rulesets: `Deathmatch` here, `teams::Teams`, `ctf::Ctf` and
//! `zombies::Run`. A new one is a type with this trait, in its own file,
//! handed to the arena where `for_def` picks one or by a constructor of its
//! own as `Shooter::zombies` does.
//!
//! A hook is given the arena as an argument; the arena is given the rules
//! the same way, so neither holds the other and both can be borrowed at
//! once.

use super::hud::Seen;
use super::round::{self, Round};
use super::Arena;
use crate::brain::Score;
use crate::combat::Hit;
use crate::models::{Instance, Model};
use crate::modes::{Actions, Mark};
use crate::player::Player;
use crate::world::fields::{ShooterDef, World};
use crate::world::material::Mat;
use crate::world::store::Store;
use lur_ui::hud::Hud;

/// How long the dead lie about, in respawn waits: they are cleared away
/// this long after going down, whether or not the bot is back.
pub(super) const CORPSE_LIFE: f32 = 2.0;

pub trait Rules: std::any::Any + Send {
    /// The ruleset itself, for a caller that knows which one it wants
    /// (`Shooter::ctf`, `Shooter::zombie_round`).
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    // --- setting the match up ---------------------------------------------

    /// What the rules change of the map's own before the arena is built on
    /// them: the guns and the pads (a mutator's one gun).
    fn shape(&self, _def: &mut ShooterDef) {}

    /// What wins the match and how long it lasts.
    fn round(&self, def: &ShooterDef) -> Round {
        Round::new(def.target_score)
    }

    /// The sides, where the match has them: the player's, and each bot's in
    /// the order of `def.bots`.
    fn sides(&self, _def: &ShooterDef) -> Option<(u8, Vec<u8>)> {
        None
    }

    /// Whether the match opens with its shot (show.rs).
    fn opens_with_shot(&self) -> bool {
        true
    }

    /// Whether the arena stands the bots on spawn points once the ground
    /// under them has streamed in.
    fn fields_bots(&self) -> bool {
        true
    }

    /// Put down whatever the rules keep on the map, on the first pass of the
    /// nav clock. `base` is the floor the map's heights are measured from.
    fn place(&mut self, _a: &Arena, _store: &Store, _base: f32) {}

    /// How many of those things have not found their floor yet, and another
    /// try at finding it.
    fn unplaced(&self) -> usize {
        0
    }
    fn settle(&mut self, _a: &Arena, _store: &Store, _base: f32) {}

    /// A new match on the same map: forget the last one.
    fn reset(&mut self) {}

    // --- the step, in the order the arena calls them ----------------------

    /// The keys, once a frame, before the arena reads its own.
    fn keys(&mut self, _a: &mut Arena, _player: &Player, _actions: &mut Actions) {}

    /// The lines those keys add to the arena's controls.
    fn bindings(&self) -> Vec<crate::modes::Binding> {
        Vec::new()
    }

    /// How many of the first bots are the player's party, where the rules
    /// have one: their deaths are told as a friend's (feats.rs).
    fn party(&self) -> Option<usize> {
        None
    }

    /// Before the brains think: what the rules ask of each bot this step
    /// (`Arena::orders`), and anything else that has to happen first.
    fn plan(&mut self, a: &mut Arena, _player: &mut Player, _store: &Store, _land: Option<&World>, _dt: f32) {
        a.no_orders();
    }

    /// What the rules do to fighter `who`'s pace over the ground, as a
    /// factor.
    fn pace(&self, _def: &ShooterDef, _who: usize) -> f32 {
        1.0
    }

    /// After the bodies have moved and been pushed apart, before anything is
    /// picked up or fired.
    fn after_bodies(&mut self, _a: &mut Arena, _player: &mut Player, _store: &Store, _dt: f32) {}

    /// The voxels this step's fire would cut: the rules may keep some.
    fn keep(&self, _cut: &mut Vec<([i32; 3], Mat)>) {}

    /// A blow about to land. `friend` says it is from the victim's own side.
    fn judge(&self, _a: &Arena, _h: &mut Hit, _friend: bool) {}

    /// The same blow once it has been judged, at the damage it lands with,
    /// before it is taken off its victim: for rules that do something to the
    /// one who struck it (a mutator's vampire).
    fn landed(&mut self, _a: &mut Arena, _h: &Hit, _friend: bool) {}

    /// After the step's blows have landed.
    fn after_hits(&self, _a: &mut Arena) {}

    /// How long a body lies where it fell, seconds.
    fn corpse_s(&self, def: &ShooterDef) -> f32 {
        def.respawn_s * CORPSE_LIFE
    }

    /// The player killed fighter `who`, before the death is counted.
    fn killed_by_me(&self, _a: &mut Arena, _who: usize) {}

    /// Fighter `who` went down, before the scores change.
    fn fell(&mut self, _a: &Arena, _who: usize) {}

    /// The same death with who did it: `credited` when it is a kill for `by`
    /// (not a fighter's own, not a teammate's).
    fn killed(&mut self, _a: &mut Arena, _who: usize, _by: usize, _credited: bool) {}

    /// Whether fighter `who` is one of the match's own: a death worth a line
    /// in the kill feed, and a body another person at the screen may play.
    fn contender(&self, _who: usize) -> bool {
        true
    }

    /// After the step's deaths: the rules' own play, which may score.
    fn after_deaths(&mut self, _a: &mut Arena, _store: &Store, _player: &Player, _dt: f32) {}

    /// What each side has of whatever the match counts, for the clock's end,
    /// the commentary and the board at the top.
    fn totals(&self, a: &Arena) -> [u32; 2] {
        round::team_kills(&a.scores(), &a.sides())
    }

    /// What one fighter has of whatever the match counts, where that is not
    /// kills: the running board sorts by it and shows it, and the lead is
    /// called on it. None counts kills.
    fn points(&self, _s: &Score) -> Option<u32> {
        None
    }

    /// One of the mutators' hooks the match is played with, by name
    /// (mutators.rs), for a caller that wants what it keeps.
    fn hook(&self, _name: &str) -> Option<&dyn super::mutators::Hook> {
        None
    }

    // --- what the player is told ------------------------------------------

    /// Whether the arena's own commentary runs: a bot on a run, a rival, the
    /// lead, match point, the last minute and the result.
    fn commentary(&self) -> bool {
        true
    }

    /// Whether the match counts toward the player's record against each
    /// bot, and has a nemesis (rivals.rs).
    fn records(&self) -> bool {
        true
    }

    /// Whether a death to another fighter is shown again through the
    /// killer's eyes (killcam.rs).
    fn kill_camera(&self) -> bool {
        true
    }

    /// Whether fighter `who` is carrying something a kill is told for.
    fn carrier(&self, _who: usize) -> bool {
        false
    }

    /// The rules' part of how things feel to the first seat, while it is
    /// alive and the match is on.
    fn feel(&self, _a: &Arena, _feel: &mut crate::juice::Feel) {}

    /// Which of the juice layer's settings the match plays under.
    fn juice_context(&self) -> crate::juice::Context {
        crate::juice::Context::Arena
    }

    /// Whether a blow to fighter `who` draws blood. What bleeds shows only a
    /// faint flash when hit.
    fn bleeds(&self, _who: usize) -> bool {
        false
    }

    /// Whether bot `i` (an index into `Arena::bots`) is a body in the world
    /// at all: one that is not opens no door.
    fn embodied(&self, _i: usize, _alive: bool) -> bool {
        true
    }

    // --- what is drawn ----------------------------------------------------

    /// The name bot `i` goes by on the running scoreboard, or None to leave
    /// it off.
    fn row(&self, a: &Arena, i: usize) -> Option<String> {
        a.bots.get(i).map(|b| b.name.to_uppercase())
    }

    /// The rules' own models, after the arena's. `shells` is where the
    /// avatar's models start.
    fn instances(&self, _a: &Arena, _player: &Player, _alpha: f32, _shells: usize, _models: &[Model], _out: &mut Vec<(usize, Instance)>) {}

    /// The rules' lines in the world, after the arena's.
    fn overlay(&self, _a: &Arena, _player: &Player, _out: &mut lur_scene::overlay::Overlay) {}

    /// What the rules mark for the player through walls.
    fn marks(&self, _a: &Arena, _player: &Player) -> Vec<Mark> {
        Vec::new()
    }

    /// The HUD, in three places: under everything else, before the
    /// scoreboard, and after it. The last says whether the rules have told
    /// a dead player all there is to tell, so the arena's own death screen
    /// stays down.
    fn hud_under(&self, _v: &Seen, _hud: &mut Hud, _w: f32, _h: f32, _s: f32) {}
    fn hud_standing(&self, _v: &Seen, _hud: &mut Hud, _w: f32, _h: f32, _s: f32) {}
    fn hud_round(&self, _v: &Seen, _hud: &mut Hud, _pops: &crate::juice::Pops, _w: f32, _h: f32, _s: f32) -> bool {
        false
    }
}

/// Everyone for themselves, first to the target: the arena as it is.
pub struct Deathmatch;

impl Rules for Deathmatch {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The rules a map's `"shooter"` block asks for, with the mutators the match
/// is played with laid over them (mutators.rs).
pub fn for_def(def: &ShooterDef) -> Box<dyn Rules> {
    let game: Box<dyn Rules> = if def.ctf.is_some() {
        Box::new(super::ctf::Ctf::default())
    } else if super::teams::active(def) {
        Box::new(super::teams::Teams::default())
    } else {
        Box::new(Deathmatch)
    };
    super::mutators::over(game, def)
}

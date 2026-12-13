//! Capture the flag, as rules for the arena (rules.rs): two sides, a flag
//! each, and a side's captures win the match.
//!
//! What a flag is and how it moves is flag.rs, which knows nothing of the
//! match. This is everything the match does about them: putting the stands
//! down, running the flags once a step, the scores and the alerts an event
//! earns, each side's planner (`brain::team`) and the jobs it hands the
//! bots, the carrier's pace, and the flags' part of the picture, the marks
//! and the HUD.

use super::flag::{self, Flags};
use super::hud::Seen;
use super::round::{self, Goal, Round};
use super::rules::Rules;
use super::{hold, teams, Arena, BEACON_BANDS};
use crate::brain::{self, avatar};
use crate::creatures::terrain::{hurt_at, voxel_ground};
use crate::models::{Instance, Model};
use crate::modes::Mark;
use crate::player::Player;
use crate::world::fields::{ShooterDef, World};
use crate::world::material::Mat;
use crate::world::store::Store;
use glam::{Quat, Vec3};
use lur_ui::hud::Hud;

#[derive(Default)]
pub struct Ctf {
    /// Both flags, and what they did this step, which the team brain and
    /// the alerts read.
    pub(crate) flags: Flags,
    pub(crate) news: Vec<flag::Event>,
    /// Every flag event of the match, for the headless report.
    pub log: Vec<(f32, flag::Event)>,
    /// Each side's planner (`brain::team`), which fills the arena's orders.
    pub(crate) brains: [brain::team::TeamBrain; 2],
    /// When each fighter last died (0 the player, then the bots), for the
    /// team brain's count of enemies just killed.
    died_at: Vec<f32>,
}

impl Ctf {
    /// Where flag `f` is drawn this frame: on its stand, on the floor, or on
    /// its carrier's back. None when the player is carrying it, who sees it
    /// on the HUD instead of in the middle of the view.
    fn flag_draw_at(&self, a: &Arena, f: &flag::Flag, alpha: f32) -> Option<(Vec3, f32, f32)> {
        match f.state {
            flag::State::Home => Some((f.stand, 0.0, 1.0)),
            flag::State::Dropped { at, .. } => Some((at, 0.6, 1.0)),
            flag::State::Carried(0) => None,
            flag::State::Carried(who) => {
                let b = a.bots.get(who - 1)?;
                let at = b.body.prev_pos.lerp(b.body.pos, alpha);
                // Across its back, a little up, so it sticks out over the
                // shoulders from in front and is the first thing seen from
                // behind. A grown carrier (`Fighter::size`) carries it as
                // much bigger and higher.
                let k = b.fighter.size;
                let back = Vec3::new(b.body.yaw.sin(), 0.0, b.body.yaw.cos());
                Some((at + (back * 0.28 + Vec3::Y * 0.35) * k, b.body.yaw, k))
            }
        }
    }

    /// Run side `team` by another coach (`brain::team::Coach`), for the CTF
    /// bench's controls.
    pub fn coach(&mut self, team: u8, coach: brain::team::Coach) {
        if let Some(b) = self.brains.get_mut(team as usize) {
            b.coach = coach;
        }
    }

    /// Side `team`'s flag as it stands this step, and where it is (on its
    /// carrier when carried), for the tools.
    pub fn flag_now(&self, a: &Arena, team: u8, player: &Player) -> Option<(flag::State, Vec3)> {
        let f = self.flags.of(team)?;
        let at = match f.state {
            flag::State::Home => f.stand,
            flag::State::Dropped { at, .. } => at,
            flag::State::Carried(0) => player.pos,
            flag::State::Carried(w) => a.bots.get(w - 1).map_or(f.stand, |b| b.pos()),
        };
        Some((f.state, at))
    }

    /// Where side `team`'s stand is, once placed.
    pub fn flag_stand(&self, team: u8) -> Option<Vec3> {
        self.flags.of(team).map(|f| f.stand)
    }

    /// Each side's captures.
    pub fn captures(&self) -> [u32; 2] {
        self.flags.caps
    }

    /// What a flag event does to the scores, the feed and the alert at the
    /// top of the screen. The alert is worded for the player's side.
    fn heard_flag(&self, a: &mut Arena, e: &flag::Event) {
        use flag::Event::*;
        let flag_team = e.team().min(1);
        let ours = a.me.team == Some(flag_team);
        let side = round::TEAM_NAMES[flag_team as usize];
        let scorer = 1 - flag_team;
        let (line, alert, ink) = match *e {
            Taken { by, .. } | PickedUp { by, .. } => {
                if let Some(s) = a.score_of(by) {
                    s.grabs += 1;
                }
                let alert = match (by, ours) {
                    (0, _) => "YOU HAVE THE ENEMY FLAG",
                    (_, true) => "YOUR FLAG HAS BEEN TAKEN",
                    (_, false) => "WE HAVE THE ENEMY FLAG",
                };
                (format!("{} TOOK THE {side} FLAG", a.name_of(by)), Some(alert.to_string()), flag_team)
            }
            Dropped { by, .. } => {
                let alert = if ours { "YOUR FLAG IS DOWN" } else { "THE ENEMY FLAG IS DOWN" };
                (format!("{} DROPPED THE {side} FLAG", a.name_of(by)), Some(alert.to_string()), flag_team)
            }
            Returned { by: Some(by), .. } => {
                if let Some(s) = a.score_of(by) {
                    s.returns += 1;
                }
                (format!("{} RETURNED THE {side} FLAG", a.name_of(by)), ours.then(|| "YOUR FLAG IS HOME".to_string()), flag_team)
            }
            Returned { by: None, .. } => (format!("THE {side} FLAG WENT HOME"), ours.then(|| "YOUR FLAG IS HOME".to_string()), flag_team),
            Captured { by, .. } => {
                if let Some(s) = a.score_of(by) {
                    s.caps += 1;
                }
                let who = round::TEAM_NAMES[scorer as usize];
                (format!("{} CAPTURED THE {side} FLAG", a.name_of(by)), Some(format!("{who} SCORES")), scorer)
            }
        };
        a.say(line);
        if let Some(alert) = alert {
            let [r, g, b, _] = round::TEAM_INK[ink as usize];
            let captured = matches!(e, Captured { .. });
            a.feats.tell(crate::juice::ArenaMoment::Flag { text: alert, ink: [r, g, b], captured });
        }
    }
}

impl Rules for Ctf {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn round(&self, def: &ShooterDef) -> Round {
        match &def.ctf {
            Some(c) => Round::playing(Goal::Captures, c.captures, c.time_s),
            None => Round::playing(Goal::TeamKills, def.target_score, 0.0),
        }
    }

    fn sides(&self, def: &ShooterDef) -> Option<(u8, Vec<u8>)> {
        Some(teams::deal(&def.bots, def.player_team))
    }

    fn place(&mut self, a: &Arena, store: &Store, base: f32) {
        if self.flags.is_empty() {
            if let Some(def) = a.def.ctf.clone() {
                let mut bad = Vec::new();
                self.flags = Flags::new(&def, |x, z, up| a.pad_floor(store, base, x, z, up), |w| bad.push(w));
                for w in bad {
                    eprintln!("world.json shooter ctf: {w}");
                }
            }
        }
    }

    fn unplaced(&self) -> usize {
        self.flags.unplaced()
    }

    fn settle(&mut self, a: &Arena, store: &Store, base: f32) {
        self.flags.settle(|x, z, up| a.pad_floor(store, base, x, z, up));
    }

    fn reset(&mut self) {
        self.flags.reset();
        self.log.clear();
    }

    /// Let each side's team brain hand out jobs: on its clock, and at once
    /// when a flag moved last step.
    fn plan(&mut self, a: &mut Arena, player: &mut Player, _store: &Store, _land: Option<&World>, dt: f32) {
        a.orders.resize(a.bots.len(), None);
        if self.flags.flags.len() != 2 || a.nav.is_empty() || a.round.frozen() || self.flags.unplaced() > 0 {
            a.orders.iter_mut().for_each(|o| *o = None);
            return;
        }
        let news = !self.news.is_empty();
        let nodes: Vec<Vec3> = (0..a.nav.len() as u16).filter_map(|i| a.nav.at(i).map(|n| n.at)).collect();
        let stand = |t: u8| self.flags.of(t).map_or(Vec3::ZERO, |f| f.stand);
        let lanes = brain::team::lanes(&nodes, stand(0), stand(1));
        for team in 0..2u8 {
            let mut brain = std::mem::take(&mut self.brains[team as usize]);
            if !brain.due(dt, news) {
                self.brains[team as usize] = brain;
                continue;
            }
            let mut members = Vec::new();
            if a.me.team == Some(team) {
                members.push(brain::team::Member {
                    who: 0,
                    at: player.pos,
                    alive: a.me.alive() && !a.bench,
                    whole: a.me.health / a.me.full_health.max(1.0),
                    bot: false,
                });
            }
            let mut sightings = Vec::new();
            for (i, b) in a.bots.iter().enumerate().filter(|(_, b)| b.fighter.team == Some(team)) {
                members.push(brain::team::Member {
                    who: i + 1,
                    at: b.pos(),
                    alive: b.fighter.alive(),
                    whole: b.whole(),
                    bot: true,
                });
                if b.fighter.alive() {
                    b.brain.sightings(&mut sightings);
                }
            }
            // A flag as this side knows it: a carrier's position only when
            // the carrier is one of ours or one of ours can see them.
            let view = |t: u8| -> brain::team::FlagView {
                let f = self.flags.of(t);
                let seen = match f.map(|f| f.state) {
                    Some(flag::State::Carried(by)) => {
                        let at = if a.team_of(by) == Some(team) {
                            Some(if by == 0 { player.pos } else { a.bots.get(by - 1).map_or(Vec3::ZERO, |b| b.pos()) })
                        } else {
                            a.side_sees(team, by)
                        };
                        brain::team::Seen::Carried { by, at }
                    }
                    Some(flag::State::Dropped { at, .. }) => brain::team::Seen::Dropped(at),
                    _ => brain::team::Seen::Home,
                };
                brain::team::FlagView { stand: stand(t), seen }
            };
            let posts = brain::team::posts(&nodes, stand(team), stand(1 - team));
            // The other side, and how many of them this side saw die lately.
            let enemies: Vec<usize> = (0..=a.bots.len()).filter(|&w| a.team_of(w).is_some_and(|t| t != team) && (w > 0 || !a.bench)).collect();
            let foes = enemies.len();
            let reset = enemies.iter().filter(|&&w| self.died_at.get(w).is_some_and(|&t| a.now - t < brain::team::RESET_S)).count();
            let cx = brain::team::TeamCtx {
                now: a.now,
                members: &members,
                own: view(team),
                theirs: view(1 - team),
                lanes: &lanes,
                posts: &posts,
                behind: self.flags.caps[team as usize] < self.flags.caps[1 - team as usize],
                left: a.round.left(),
                foes,
                reset,
                far: &|p: Vec3, q: Vec3| a.nav.walk_len(p, q, brain::nav::Able::default()).unwrap_or_else(|| p.distance(q)),
            };
            let plan = brain.plan(&cx, &sightings, news);
            for i in 0..a.bots.len() {
                if a.bots[i].fighter.team == Some(team) {
                    a.orders[i] = plan.iter().find(|(w, _)| *w == i + 1).map(|(_, o)| *o);
                }
            }
            self.brains[team as usize] = brain;
        }
    }

    /// A flag on your back slows you by the match's `carrier_pace`.
    fn pace(&self, def: &ShooterDef, who: usize) -> f32 {
        let carry = def.ctf.as_ref().map_or(1.0, |c| c.carrier_pace.clamp(0.1, 1.0));
        if self.flags.carried_by(who).is_some() {
            carry
        } else {
            1.0
        }
    }

    fn keep(&self, cut: &mut Vec<([i32; 3], Mat)>) {
        self.flags.keep_stands(cut);
    }

    fn fell(&mut self, a: &Arena, who: usize) {
        if self.died_at.len() <= who {
            self.died_at.resize(who + 1, f32::NEG_INFINITY);
        }
        self.died_at[who] = a.now;
    }

    /// The flags, once a step, after the deaths: a carrier killed this step
    /// drops what they carried this step.
    fn after_deaths(&mut self, a: &mut Arena, store: &Store, player: &Player, dt: f32) {
        self.news.clear();
        if self.flags.is_empty() || a.round.frozen() {
            return;
        }
        let mut bodies = Vec::with_capacity(a.bots.len() + 1);
        bodies.push(flag::Body {
            who: 0,
            team: a.me.team,
            at: if a.me.alive() { player.pos } else { a.me.fell },
            alive: a.me.alive() && !a.bench,
        });
        for (i, b) in a.bots.iter().enumerate() {
            bodies.push(flag::Body {
                who: i + 1,
                team: b.fighter.team,
                at: b.pos(),
                alive: b.fighter.alive(),
            });
        }
        let void = a.def.void_m.unwrap_or(f32::NEG_INFINITY);
        // A flag dropped in the air falls to the floor under it.
        let land = |p: Vec3| voxel_ground(store, p.x, p.z, p.y + 1.0).map_or(p, |(y, _)| Vec3::new(p.x, y, p.z));
        let lost = |p: Vec3| p.y < void || hurt_at(store, p, 0.3) > 0.0;
        let news = self.flags.step(dt, &bodies, land, lost);
        for e in &news {
            self.log.push((a.now, *e));
            self.heard_flag(a, e);
        }
        if news.iter().any(|e| matches!(e, flag::Event::Captured { .. })) {
            let (board, sides) = (a.scores(), a.sides());
            a.round.after_capture(self.flags.caps, &board, &sides);
        }
        self.news = news;
    }

    /// Captures, once the flags are down; a side's kills until then.
    fn totals(&self, a: &Arena) -> [u32; 2] {
        if self.flags.is_empty() {
            round::team_kills(&a.scores(), &a.sides())
        } else {
            self.flags.caps
        }
    }

    fn carrier(&self, who: usize) -> bool {
        self.flags.carried_by(who).is_some()
    }

    /// The flags and their stands.
    fn instances(&self, a: &Arena, _player: &Player, alpha: f32, shells: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        for f in &self.flags.flags {
            let tint = teams::tint(f.team, 0);
            out.extend(hold::placed(shells + avatar::STAND_M, models, f.stand + Vec3::Y * 0.03, 0.0, Quat::IDENTITY, tint).map(|(m, i)| (m, i.glass(0.8))));
            let Some((at, yaw, k)) = self.flag_draw_at(a, f, alpha) else { continue };
            // A slow sway, so the cloth reads as cloth.
            let sway = (a.now * 1.7 + f.team as f32 * 2.0).sin() * 0.18;
            out.extend(hold::sized(shells + avatar::FLAG_M, models, at, yaw + sway, Quat::IDENTITY, tint, k));
        }
    }

    /// A tall column over a flag that is not on its stand, so a dropped
    /// flag or a carrier can be found from across the map. Depth-tested like
    /// the pads' columns: it says where, not through walls; the HUD's
    /// markers do that.
    fn overlay(&self, a: &Arena, _player: &Player, out: &mut lur_scene::overlay::Overlay) {
        for f in &self.flags.flags {
            if f.state == flag::State::Home {
                continue;
            }
            let Some((at, _, _)) = self.flag_draw_at(a, f, 1.0) else { continue };
            let t = teams::tint(f.team, 0);
            for i in 0..BEACON_BANDS {
                let up = |k: usize| at + Vec3::Y * (2.0 + 6.0 * k as f32 / BEACON_BANDS as f32);
                let fade = 1.0 - i as f32 / BEACON_BANDS as f32;
                out.line(up(i), up(i + 1), 0.12 * fade.max(0.3), [t[0], t[1], t[2], 0.45 * fade]);
            }
        }
    }

    /// What the player's side can mark for them: a flag lying on the floor
    /// (everybody knows that), a teammate carrying the enemy flag, the enemy
    /// carrying ours while one of our side has them in sight, and home while
    /// the player is the one carrying. The same things the team brain is
    /// allowed to know, so the player is told no more and no less.
    fn marks(&self, a: &Arena, player: &Player) -> Vec<Mark> {
        let Some(mine) = a.me.team else { return Vec::new() };
        if self.flags.is_empty() || a.round.frozen() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let far = |p: Vec3| format!("{:.0} M", (p - player.pos).length());
        for f in &self.flags.flags {
            let ink = round::TEAM_INK[(f.team as usize).min(1)];
            let ours = f.team == mine;
            match f.state {
                flag::State::Dropped { at, .. } => {
                    let what = if ours { "YOUR FLAG" } else { "ENEMY FLAG" };
                    out.push(Mark {
                        at: at + Vec3::Y,
                        ink,
                        label: format!("{what} {}", far(at)),
                    });
                }
                flag::State::Carried(0) => {}
                flag::State::Carried(who) if !ours => {
                    if let Some(b) = a.bots.get(who - 1) {
                        out.push(Mark {
                            at: b.pos() + Vec3::Y * 2.2,
                            ink,
                            label: format!("{} HAS IT", b.name.to_uppercase()),
                        });
                    }
                }
                flag::State::Carried(who) => {
                    if let Some(at) = a.side_sees(mine, who) {
                        out.push(Mark {
                            at: at + Vec3::Y,
                            ink,
                            label: format!("YOUR FLAG {}", far(at)),
                        });
                    }
                }
                flag::State::Home => {}
            }
        }
        if self.flags.carried_by(0).is_some() {
            if let Some(f) = self.flags.of(mine) {
                let ink = round::TEAM_INK[(mine as usize).min(1)];
                out.push(Mark {
                    at: f.stand + Vec3::Y,
                    ink,
                    label: format!("HOME {}", far(f.stand)),
                });
            }
        }
        out
    }

    /// A thin border in the colour of the flag on your back, for as long as
    /// it is there: you are the one everybody is after.
    fn hud_under(&self, v: &Seen, hud: &mut Hud, w: f32, h: f32, s: f32) {
        let Some(team) = self.flags.carried_by(0) else { return };
        let k = round::TEAM_INK[(team as usize).min(1)];
        let pulse = 0.35 + 0.15 * (v.sh.elapsed() * 4.0).sin();
        let c = [k[0], k[1], k[2], pulse];
        let t = (4.0 * s).max(2.0);
        hud.rect(0.0, 0.0, w, t, c);
        hud.rect(0.0, h - t, w, t, c);
        hud.rect(0.0, 0.0, t, h, c);
        hud.rect(w - t, 0.0, t, h, c);
    }

    fn hud_standing(&self, v: &Seen, hud: &mut Hud, w: f32, _h: f32, s: f32) {
        super::hud::team_board(v, hud, w, s, Some(&self.flags));
    }
}

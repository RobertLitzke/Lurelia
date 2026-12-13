//! The other people at the screen in a match: every `Seat` past the first.
//!
//! A guest takes over one of the match's fighters among the bots, on seat
//! 0's side where there are sides (in the zombie round, one of the party).
//! It is hit, scored, killed and drawn as that bot is, and its brain drives
//! it until the seat has controls of its own: a bot's body already moves
//! through `Player::walk` on the input a person's hands would give, so a
//! pad only has to fill in that input instead of the brain. What a seat
//! sees is its fighter's: its eyes, its gun in its hands and its HUD. The
//! first seat's own body, which no view of its own ever draws, is drawn for
//! the others.

use super::hold::Hold;
use super::hud::Seen;
use super::rules::Rules;
use super::{avatar, draw_bot_sized, figure, viewmodel, Arena};
use crate::models::{Instance, Model};
use crate::player::Player;
use glam::{Quat, Vec3};

/// A guest in the match: the bot it plays, and the gun in its hands as its
/// own view draws it.
pub(crate) struct Guest {
    pub bot: usize,
    pub hold: Hold,
}

/// How the first seat's body looks to the other seats: the build it is
/// drawn as, its pose, and where it was over the last step.
pub(crate) struct Body {
    pub(super) build: usize,
    pub(super) figure: figure::Figure,
    prev: Vec3,
    pos: Vec3,
    yaw: f32,
}

impl Arena {
    /// Give `guests` people besides the first a fighter each, once: each
    /// claims a bot nobody else has, on the first seat's side if it has one,
    /// and only one the rules count as the match's own (never a zombie).
    /// With too few bots the rest go without, and their view stays where
    /// they stand.
    pub(super) fn seat_guests(&mut self, rules: &dyn Rules, guests: usize) {
        while self.guests.len() < guests {
            let taken: Vec<usize> = self.guests.iter().map(|g| g.bot).collect();
            let free = |i: &usize| !taken.contains(i) && rules.contender(i + 1);
            let mine = self.me.team;
            let pick = (0..self.bots.len()).filter(free).find(|&i| mine.is_none() || self.bots[i].fighter.team == mine).or_else(|| (0..self.bots.len()).find(free));
            let Some(i) = pick else { break };
            let seat = self.guests.len() + 1;
            self.bots[i].name = format!("P{}", seat + 1);
            self.guests.push(Guest { bot: i, hold: Hold::default() });
        }
    }

    /// The bot guest seat `seat` plays (seat 1 is the first guest).
    pub(crate) fn guest_bot(&self, seat: usize) -> Option<usize> {
        seat.checked_sub(1).and_then(|g| self.guests.get(g)).map(|g| g.bot)
    }

    /// Each guest's body copied onto its seat's, for its camera and its
    /// view to be drawn from.
    pub(super) fn follow_guests(&self, seats: &mut [crate::modes::Seat]) {
        for (g, s) in self.guests.iter().zip(seats) {
            let b = &self.bots[g.bot].body;
            let p = &mut s.player;
            p.pos = b.pos;
            p.prev_pos = b.prev_pos;
            p.yaw = b.yaw;
            p.pitch = b.pitch;
            p.crouch = b.crouch;
            p.body.vel = b.body.vel;
            p.body.on_ground = b.body.on_ground;
            p.body.height = b.body.height;
        }
    }

    /// The first seat's body stepped as a bot's is, for the guests to see
    /// and for the recording (tape.rs): only while either wants it.
    pub(super) fn pose_me(&mut self, player: &Player) {
        if self.guests.is_empty() && !self.taping() {
            return;
        }
        let av = &self.avatar;
        let me = self.me_body.get_or_insert_with(|| {
            let build = av.bot_build(0x51ab);
            Body { build, figure: av.body(build).figure(0x51ab), prev: player.pos, pos: player.pos, yaw: player.yaw }
        });
        me.prev = me.pos;
        me.pos = player.pos;
        me.yaw = player.yaw;
        let g = self.me.arsenal.current();
        let d = figure::Drive {
            dt: crate::world::clock::STEP,
            vel: player.body.vel,
            yaw: player.yaw,
            pitch: player.pitch,
            on_ground: player.body.on_ground,
            crouch: player.crouch,
            sprint: false,
            holding: g.is_some(),
            grasp: g.map_or_else(Default::default, |g| viewmodel::grasp(viewmodel::shape(&g.def.view))),
        };
        let body = av.body(me.build);
        me.figure.step(&body.rig, body.voxel, &d);
    }

    /// The first seat's body, alive, in another seat's view.
    pub(super) fn draw_me(&self, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        let Some(me) = self.me_body.as_ref().filter(|_| self.me.alive()) else { return };
        let side = self.me.team.map_or([1.0, 0.55, 0.2], |t| super::teams::tint(t, 0));
        let lit = avatar::lamp_colour(side, self.me.health / self.me.full_health.max(1.0));
        let tint = [side[0], side[1], side[2], self.me.hurt / crate::brain::HURT_S];
        let gun = self.me.arsenal.current().map(|g| viewmodel::shape(&g.def.view));
        let mut fk = Vec::new();
        draw_bot_sized(self.avatar.body(me.build), &me.figure, me.prev.lerp(me.pos, alpha), me.yaw, alpha, tint, lit, gun, self.me.size, base, models, &mut fk, out);
    }

    /// A guest's gun in its hands, for its own view.
    pub(super) fn guest_held(&self, seat: usize, player: &Player, alpha: f32, base: usize, models: &[Model], out: &mut Vec<(usize, Instance)>) {
        let Some(g) = seat.checked_sub(1).and_then(|g| self.guests.get(g)) else { return };
        let f = &self.bots[g.bot].fighter;
        let Some(gun) = f.arsenal.current().filter(|_| f.alive()) else { return };
        let shape = viewmodel::shape(&gun.def.view);
        let grip = super::hold::grip(&g.hold, player, alpha, shape);
        out.extend(grip.instance(base + shape, models, grip.pos, Quat::IDENTITY));
        super::hold::arms(&g.hold, player, alpha, shape, &grip, base, models, out);
    }

    /// What seat `seat`'s HUD reads of its own fighter.
    pub(super) fn seen<'a>(&'a self, rules: &'a dyn Rules, seat: usize) -> Seen<'a> {
        match self.guest_bot(seat) {
            Some(i) => {
                let b = &self.bots[i];
                Seen {
                    sh: self,
                    rules,
                    seat,
                    me: &b.fighter,
                    mark: 0.0,
                    mark_kill: 0.0,
                    mark_size: 0.0,
                    mark_head: false,
                    sighted: false,
                    me_motion: (b.body.body.vel, b.body.body.on_ground),
                    me_at: (b.body.pos, b.body.yaw),
                    boost: None,
                    pointers: &[],
                }
            }
            None => Seen {
                sh: self,
                rules,
                seat: 0,
                me: &self.me,
                mark: self.mark,
                mark_kill: self.mark_kill,
                mark_size: self.mark_size,
                mark_head: self.mark_head,
                sighted: self.sighted,
                me_motion: self.me_motion,
                me_at: self.me_at,
                boost: self.boost,
                pointers: &self.feats.pointers,
            },
        }
    }
}

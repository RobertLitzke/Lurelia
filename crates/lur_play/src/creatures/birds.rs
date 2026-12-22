//! Rigged birds: wings, tail, legs and attitude from how each is flying
//! (anim/flight.rs). Flight paths are flock.rs, flit.rs, circle.rs,
//! fowl.rs, woodpecker.rs, runner.rs and hummer.rs.

use super::circle::Gull;
use super::flit::Flit;
use super::flock::{Flock, Flyer, Mode};
use super::fowl::Paddler;
use super::hummer::Hummer;
use super::locomotion::Mover;
use super::runner::{Runner, Style};
use super::woodpecker::Clinger;
use super::{Creature, Look, Species};
use crate::anim::flight::{beat_for, Flight, Input};
use crate::anim::Anim;
use crate::anim::Plan;
use crate::models::Model;
use crate::util::FxHashMap as HashMap;
use glam::Vec3;

pub fn animate(world: &mut hecs::World, species: &[Species], dt: f32, models: &[Model]) {
    let mut new: Vec<(hecs::Entity, Anim)> = Vec::new();
    for (e, look, me, anim) in world.query::<(hecs::Entity, &Look, &Creature, Option<&Anim>)>().iter() {
        if anim.is_some() {
            continue;
        }
        let verb = species[me.species].verb();
        if !verb.flies() {
            continue;
        }
        let m = &models[look.model];
        let Some(rig) = m.rig.as_ref().filter(|r| r.plan == Some(Plan::Bird) || r.plan == Some(Plan::Ray) || r.spreads()) else {
            continue;
        };
        let beh = &species[me.species].beh;
        let pattern = beh.flight.unwrap_or(verb.flight);
        let beat = beh.wingbeat.unwrap_or_else(|| beat_for(rig, m.voxel));
        let bits = e.to_bits().get();
        let mut flight = Flight::new(pattern, beat, crate::world::noise::hash32(bits as u32 ^ (bits >> 32) as u32 ^ 0xb1d5));
        match verb.mover {
            // Runners: a stride about its own height, and the surf birds and
            // plovers forever probing.
            Mover::Run { style } => {
                flight.stride_m = (m.height * 0.9).clamp(0.06, 0.4);
                flight.peck_every = match style {
                    Style::Dash => (1.0, 3.0),
                    Style::Covey => (0.5, 1.5),
                    _ => (0.25, 0.9),
                };
            }
            Mover::Hum => flight.upright = true,
            _ => {}
        }
        // Butterflies that come down to rest shut their wings up over the
        // back (circle.rs `settle`).
        if let Some(s) = &beh.settle {
            flight.shuts_up = true;
            flight.opens = s.opens;
        }
        new.push((e, Anim::flying(rig, flight)));
    }
    for (e, a) in new {
        let _ = world.insert_one(e, a);
    }
    // Flocks coming down: their members flare near the landing spot.
    let eating: Vec<hecs::Entity> = world.query::<(hecs::Entity, &Flock)>().iter().filter(|(_, f)| f.mode == Mode::Perch && f.meal.is_some()).map(|(e, _)| e).collect();
    let landing: HashMap<hecs::Entity, Vec3> = world.query::<(hecs::Entity, &Flock)>().iter().filter(|(_, f)| f.mode == Mode::Land).map(|(e, f)| (e, f.goal)).collect();
    for (look, anim, fl, flit, gull, (pad, cl), (run, hum, show)) in world.query_mut::<(
        &Look,
        &mut Anim,
        Option<&Flyer>,
        Option<&Flit>,
        Option<&Gull>,
        (Option<&Paddler>, Option<&Clinger>),
        (Option<&Runner>, Option<&Hummer>, Option<&super::display::Show>),
    )>()
    {
        if anim.flight.is_none() {
            continue;
        }
        let Some(rig) = models[look.model].rig.as_ref() else {
            continue;
        };
        // Down at a carcass, it tears at it.
        if run.is_none() {
            if let Some(f) = anim.flight.as_mut() {
                const AT_A_KILL: (f32, f32) = (0.3, 0.8);
                let at_it = gull.is_some_and(|g| g.eating()) || fl.is_some_and(|f| eating.contains(&f.flock));
                if at_it || f.peck_every == AT_A_KILL {
                    f.peck_every = if at_it { AT_A_KILL } else { (1.5, 4.0) };
                }
            }
        }
        let vel = (look.pos - look.prev_pos) / dt.max(1e-4);
        let (perched, near_goal) = match (fl, flit, pad, cl) {
            // In a display: perched when it says sit.
            _ if show.is_some() => (show.is_some_and(|s| matches!(s.out.drive, super::display::Drive::Sit { .. })), false),
            _ if run.is_some() => run.map_or((false, false), |r| (r.grounded(), r.landing())),
            _ if hum.is_some() => hum.map_or((false, false), |h| (h.perched(), h.landing())),
            (Some(f), ..) => (f.perched, landing.get(&f.flock).is_some_and(|g| (*g - look.pos).length() < 5.0)),
            (_, Some(f), ..) => (f.perched(), f.landing()),
            (_, _, Some(p), _) => (p.floating(), p.landing()),
            (_, _, _, Some(c)) => (c.clinging(), c.landing()),
            _ => gull.map_or((false, false), |g| (g.floating() || g.resting(), g.landing())),
        };
        // A clinger in a display clings while it is told to sit.
        let cling = cl.is_some_and(|c| c.clinging()) && show.is_none_or(|s| matches!(s.out.drive, super::display::Drive::Sit { .. }));
        anim.step_flight(
            rig,
            models[look.model].voxel,
            &Input {
                dt,
                vel,
                yaw: look.yaw,
                perched,
                landing: near_goal,
                cling,
                afloat: show.is_none() && (pad.is_some_and(|p| p.floating()) || gull.is_some_and(|g| g.floating())),
            },
        );
        if let Some(s) = show {
            super::display::apply(rig, &mut anim.pose, &s.out.pose, models[look.model].voxel);
        }
    }
}

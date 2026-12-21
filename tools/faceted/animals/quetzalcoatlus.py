"""Quetzalcoatlus: the pteranodon's code (pteranodon.py) made into a giant azhdarchid, with no sheet.

library/creatures/quetzalcoatlus.json: a giant pterosaur about 5 m tall at
the head, stalking the grass on all fours with each wing finger folded up and
back from the hand and the dark membrane bunched between finger and arm;
pale grey, darker wing membranes, a long stiff neck, a huge tapering beak and
a short reddish crest. Its rig is the pteranodon's without the beak bone, with
its own spread angles (anim/flight.rs `compose_spread`).

Built through `_form.swapped` on the pteranodon at SCALE (body, arms, hind
legs, tail, the inner curtain and the outer wing are the pteranodon's, the
finger a tenth shorter for the entry's 12 m span), with these of its own:

- the neck: a long, slender path rising steeply from the chest, the head
  joint at its top;
- the head: one skin along an axis pitched down to the beak's tip, rings
  square to it, a small skull narrowing over the whole length to a long,
  straight, pointed beak, the mouth line along its side;
- a short, low crest over the back of the skull;
- every colour from the entry's materials.

The library rig's wing spreads are a plain pitch (wing_l 2.404, panel_l
-2.182), not the pteranodon's solved turn, and they are left as they are: the
outer wing is built in flight and turned back through those angles, so at
rest the finger runs up and back along the arm and its membrane lies flat
against the flank in front of it.
"""
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import pteranodon as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, UP, full_ring, hash3, mix, path_frames, place, rgb, seat_eye, skin, surface_hit, unit  # noqa: E402

NAME = "quetzalcoatlus"
TITLE = "Quetzalcoatlus"
GAME_CREATURE = "quetzalcoatlus"
SCALE = 3.0  # the pteranodon's metres to this one: about 2.4 m at the shoulder, 5 m at the head
ORGANIC = base.ORGANIC
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

_RIG = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "library", "creatures",
                                   "quetzalcoatlus.json"), encoding="utf-8"))["rig"]
SPREAD = {b["name"]: tuple(b.get("spread") or (0.0, 0.0, 0.0)) for b in _RIG["bones"]}

# library/creatures/quetzalcoatlus.json
FUR = rgb(184, 184, 190)
BELLY = rgb(218, 216, 214)
WING = rgb(96, 92, 102)
BEAKC = rgb(206, 192, 160)
MOUTH = rgb(70, 52, 48)
CRESTC = rgb(178, 62, 48)
CLAW = rgb(44, 40, 40)
SHANK = rgb(150, 148, 156)
EYE = rgb(20, 16, 14)
COLOURS = dict(
    BODY=FUR, BODY_DARK=mix(FUR, SHANK, 0.6) * 0.92, CHEST=BELLY, NECK_COL=FUR, FACE=FUR, CHEEK=mix(FUR, SHANK, 0.5),
    CREST=CRESTC, CREST_DARK=CRESTC * 0.82, CREST_TIP=mix(CRESTC, MOUTH, 0.4), BEAK=BEAKC, BEAK_DARK=BEAKC * 0.88,
    JAW=mix(BEAKC, BELLY, 0.3), MOUTH=MOUTH, MEMBRANE=WING, MEMBRANE_SHADE=WING * 0.82,
    MEMBRANE_UNDER=mix(WING, FUR, 0.3), SPAR=mix(WING, SHANK, 0.5), LIMB=SHANK, LIMB_DARK=SHANK * 0.82, CLAW=CLAW,
    LID=mix(FUR, SHANK, 0.5) * 0.7, EYE=EYE,
)
ACCENTS = [EYE, CLAW, MOUTH]

# the finger a tenth shorter: the pteranodon's planform at this SCALE spans 13.5 m
FINGER_K = 0.9
OUTER = [(L * FINGER_K, c * 0.85, th, sp) for L, c, th, sp in base.OUTER]  # a slenderer wing
FINGER_LEN = base.FINGER_LEN * FINGER_K


def tone(c, a, b, k=0.35):
    return mix(a, b, k * (0.5 + 0.5 * hash3(np.asarray(c) * 17.0)))


# ---------------------------------------------------------------- neck
# A long, stiff neck from inside the chest steeply up and a little forward to
# under the back of the skull: (z, y), half-width, half-depth (front to back).
NECK = [
    ((-0.25, 0.84), 0.110, 0.165),
    ((-0.33, 0.98), 0.080, 0.110),
    ((-0.41, 1.14), 0.064, 0.080),
    ((-0.48, 1.30), 0.056, 0.066),
    ((-0.54, 1.45), 0.052, 0.060),
    ((-0.59, 1.58), 0.052, 0.060),
    ((-0.63, 1.68), 0.056, 0.064),  # inside the skull's back
]
FAR_NECK = (0, 2, 4, 6)


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for (z, y), _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.neck_half(w, d, level))) for p, (t, u, v), (_, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        # the throat down the front paler; v points to the neck's back
        k = min(max(i, 0), len(path) - 1)
        back = float((c - path[k]) @ fr[k][2])
        return tone(c, BELLY, FUR, 0.3) if back < -0.03 else tone(c, FUR, base.BODY_DARK)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.06, end=path[-1] + fr[-1][0] * 0.03,
         jitter=0.002 if level == 0 else 0.0, seed=4, organic=ORGANIC)


# ---------------------------------------------------------------- head
# One skin along an axis from the back of the skull down to the beak's tip:
# s, half-width, height above the axis, below it.
HEAD_BACK = np.array([0.0, 1.70, -0.62])
HEAD_NOSE = np.array([0.0, 1.20, -1.36])  # the beak's tip: 0.89 m (2.7 m in game) down and forward
HEAD = [
    (-0.06, 0.050, 0.060, 0.056),  # inside the neck's end
    (0.00, 0.066, 0.084, 0.074),
    (0.08, 0.072, 0.094, 0.080),  # the eyes, at the widest
    (0.18, 0.064, 0.090, 0.078),  # the beak's root, deep
    (0.36, 0.050, 0.072, 0.062),
    (0.56, 0.037, 0.053, 0.045),
    (0.76, 0.023, 0.034, 0.028),
    (0.92, 0.010, 0.016, 0.013),
]
FAR_HEAD = (0, 2, 3, 5, 7)
BEAK_FROM = 0.16  # the beak's colour from here forward
EYE_S = 0.085
EYE_UP = 0.042
EYE_R = (0.022, 0.016)


def head_at(s):
    return (HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s) * SCALE


def _at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, level=0):
    pts = [(0.0, a), (0.62 * w, 0.84 * a), (w, 0.18 * a), (0.96 * w, -0.08 * b), (0.70 * w, -0.66 * b), (0.0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [_at(s) for s, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w, a, b, level))) for p, (t, u, v), (_, w, a, b) in zip(path, fr, rows)]
    ss = [s for s, *_ in rows]
    mouth_j = 3 if level == 0 else 2  # the profile point on the mouth line

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        k = len(rings[0])
        p = min(j, k - j) if j else 0
        if s >= BEAK_FROM:
            if p == mouth_j:
                return mix(MOUTH, BEAKC, 0.35)
            if p > mouth_j:
                return tone(c, COLOURS["JAW"], COLOURS["BEAK_DARK"], 0.3)
            return tone(c, BEAKC, COLOURS["BEAK_DARK"], 0.3)
        if p >= mouth_j:
            return tone(c, BELLY, FUR, 0.3)
        return tone(c, FUR, COLOURS["CHEEK"], 0.4)

    skin(m, rings, col, start="flat", end=HEAD_NOSE, jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a dark almond in a lid, seated by a ray in from the side, looking
    # out and a little forward
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([_at(EYE_S - 0.02), _at(EYE_S + 0.02)])[0]
    n = 6 if level == 0 else 4
    for side in (-1, 1):
        c0 = _at(EYE_S) + v * EYE_UP
        c, nrm = surface_hit(HV, HT, c0 + np.array([side * 0.4, 0.0, 0.0]), np.array([-side, 0.0, 0.0]))
        if c is None:
            continue
        look = unit(np.array([side * 0.85, 0.05, -0.50]))
        o = unit(nrm * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n) * EYE_R[0], math.sin(2 * math.pi * q / n) * EYE_R[1]) for q in range(n)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.002)
        skin(m, [outer, lid], lambda c_, i, j: EYE if i >= 1 else COLOURS["LID"], start="flat",
             end=lid.mean(0) + o * 0.004)


def beak(m, level):
    """The beak is the head skin's front here."""


# ---------------------------------------------------------------- crest
# A short, low blade over the back of the skull, lens sections across it,
# its foot sunk in the skull; front edge along the skull's top, rising back.
def crest(m, level):
    t_, u_, v_ = path_frames([_at(0.0), _at(0.1)])[0]
    top = lambda s: _at(s) + v_ * float(np.interp(s, [h[0] for h in HEAD], [h[2] for h in HEAD]))  # noqa: E731
    front, back = top(0.22), top(-0.02)
    peak = back + v_ * 0.07 - t_ * 0.07  # the crest's tip, up and back over the skull's back
    ts = [-0.15, 0.25, 0.65, 0.92] if level == 0 else [-0.15, 0.5, 0.92]
    th = [0.016, 0.013, 0.008, 0.004] if level == 0 else [0.016, 0.010, 0.004]
    rings = []
    for t, h in zip(ts, th):
        f = front + (peak - front) * t
        b = back + (peak - back) * t
        if t < 0:
            f, b = f - v_ * 0.02, b - v_ * 0.02
        q1, q3 = f + (b - f) * 0.3, f + (b - f) * 0.7
        X1 = np.array([h, 0.0, 0.0])
        rings.append(np.array([f, q1 + X1, q3 + X1, b, q3 - X1, q1 - X1]) if level == 0
                     else np.array([f, (q1 + q3) / 2 + X1, b, (q1 + q3) / 2 - X1]))

    def col(c, i, j):
        return tone(c, CRESTC, COLOURS["CREST_DARK"], 0.45) if i < len(ts) - 1 else COLOURS["CREST_TIP"]

    skin(m, rings, col, start="flat", end=peak + v_ * 0.004)


# ---------------------------------------------------------------- rig
# The library rig's bones (no beak bone), joints before SCALE, blends before SCALE
_BONES = [
    ("body", None, (0.0, 0.82, -0.05), 0.0),
    ("neck", "body", (0.0, 0.92, -0.30), 0.12),
    ("head", "neck", (0.0, 1.62, -0.58), 0.06),
    ("leg_fl", "body", tuple(base.J_SHOULDER), 0.0),
    ("wing_l", "leg_fl", tuple(base.J_KNUCKLE), 0.0),
    ("panel_l", "wing_l", tuple(base.J_KNUCKLE), 0.0),
    ("leg_fr", "body", tuple(base.mirror(base.J_SHOULDER, 1)), 0.0),
    ("wing_r", "leg_fr", tuple(base.mirror(base.J_KNUCKLE, 1)), 0.0),
    ("panel_r", "wing_r", tuple(base.mirror(base.J_KNUCKLE, 1)), 0.0),
    ("leg_hl", "body", tuple(base.J_HIP), 0.10),
    ("leg_hl_low", "leg_hl", tuple(base.J_KNEE), 0.08),
    ("leg_hr", "body", tuple(base.mirror(base.J_HIP, 1)), 0.10),
    ("leg_hr_low", "leg_hr", tuple(base.mirror(base.J_KNEE, 1)), 0.08),
    ("tail", "body", (0.0, 0.76, 0.27), 0.06),
]
BONES = [(b, p, j, L * SCALE) for b, p, j, L in _BONES]
# Stalking prey on the ground: the graze motor drops the neck 1.3 rad; the
# head lifts 0.6 on it so the beak comes down at a slant, its tip touching at
# the nibble's top (measured by shots/faceted/quetzalcoatlus/spread_poses.py:
# 4 cm up at -0.6). Near 0 the beak hangs vertical and its tip swings back up.
FEED = {"feed_head": -0.6}
HEAD_FOCUS = tuple(head_at(0.3))

NAMES = dict(COLOURS, SPREAD=SPREAD, SCALE=SCALE, OUTER=OUTER, FINGER_LEN=FINGER_LEN, _BONES=_BONES,
             neck=neck, head=head, beak=beak, crest=crest)


def build(level=0, head_turn=0.0, rest=False, pose=None):
    V, T, C = swapped(base, NAMES, base.build, level, head_turn, rest, pose)
    BONES[:] = [(b, p, j, L * SCALE) for b, p, j, L in _BONES]
    return V, T, C


def flight_pose(open_=1.0, inner_up=0.04, tip_up=0.05):
    return swapped(base, NAMES, base.flight_pose, open_, inner_up, tip_up)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
    V, T, C = build(0, pose="flight")
    print("flight extent", np.round(V.min(0), 2), np.round(V.max(0), 2))

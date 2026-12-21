"""Pteranodon, traced from refs/pteranodon_standing_sheet.jpeg (standing on all
fours: front, side, top, three-quarter) and refs/pteranodon_sheet.jpeg (in
flight: front, top and two three-quarters; its top panel turned a quarter left
is refs/pteranodon_flying_top.png).

The game's pteranodon (library/creatures/pteranodon.json) is a pterosaur rig of
plan quadruped whose rest pose stands on the ground and which flies by easing
each bone to its `spread` angle (anim/flight.rs `compose_spread`,
docs/ANIMATION.md "Pterosaurs"). Nothing else folds the wings: there is no
`fold` for this rig (compose_spread leaves the pose's fold at 0), so folded
twins would never be drawn while it stands, and the wing has to be one shape
that reads both ways. So, per side:

- leg_fl: the arm from the shoulder down and forward to the knuckle and the
  hand on the ground, with the inner membrane hanging from the shoulder's roll
  axis as a curtain behind it, down to the hand: the standing sheet's folded
  plate. The spread roll (-pi/2 on the left) turns arm and curtain out level;
  the curtain's root edge lies along the roll axis, inside the body.
- wing_l: the wing finger and the outer membrane, built in flight and turned
  back to rest through the spread angles. The spread is not a plain pitch:
  wing_spreads() works it out so that at rest the finger runs up and back at
  FOLD_UP, leaning in over the back, and its membrane folds down and back
  below it rather than standing up in front of it as a board (a plain pitch
  can only do the latter). The library rig carries those angles; of the Euler
  triples for the turn, opening() picks the one whose opening keeps the wing up.
- panel_l: empty. Its spread opens on its own path, so membrane on it tore
  away from the curtain mid-opening; the curtain's foot is on leg_fl instead.
- beak: empty too. The beak bone has role head in the rig, so the game adds
  every peck and look to it on top of the head's: tagged to it, the beak
  turned twice as far as the head (pointing down into the chest when it
  pecked). The beak is part of the head here.

Arm, membranes and finger are rigid on their bones: a sheet turning 90 degrees
through a blend would crumple.

Proportions follow the standing side view: body, neck, head, crest, legs and
the folded finger (1.65 m). The flying top view is scaled by the glide pose's
beak-to-toes length, so it gives the planform at its own proportion: a span of
4.5 m. Height matches the voxel pteranodon (crest 1.8 m up); its span is
5.76 m. A real Pteranodon longiceps spans about 6 m and stood about as tall,
so the span is about 0.75x and the height about 1x.
"""
import contextlib
import io
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
from kit import *  # noqa: E402,F401,F403

NAME = "pteranodon"
TITLE = "Pteranodon"
GAME_CREATURE = "pteranodon"
SCALE = 1.0
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 1.20, -0.85)
# The flight sheet is scaled by the glide pose's beak-to-toes length (run
# this file: "flight extent"), so its span is the sheet's own proportion.
TOP_NOSE, TOP_LEN = -1.549, 2.318
REFS = {
    "side": dict(image="refs/pteranodon_standing_sheet.jpeg", crop=(1490, 80, 2380, 800), nose_px=18, rump_px=815,
                 ground_px=708, nose_z=-1.45, length=2.03, bg="corner"),
    # the flying top view turned so the beak points left; scaled by the span
    # (half-span 2.80 m over 657 px), placed by the beak tip in the glide
    "top": dict(image="refs/pteranodon_flying_top.png", bg="sat", nose_px=13, rump_px=689, mid_px=674,
                length=TOP_LEN, nose_z=TOP_NOSE, build=dict(pose="flight")),
}

# Colours from the sheets (medians over patches of the side panel).
BODY = rgb(142, 110, 86)
BODY_DARK = rgb(116, 92, 80)
CHEST = rgb(204, 180, 140)
NECK_COL = rgb(150, 118, 90)
FACE = rgb(156, 124, 96)
CHEEK = rgb(128, 100, 84)
CREST = rgb(200, 100, 70)
CREST_DARK = rgb(164, 80, 62)
CREST_TIP = rgb(140, 74, 58)
BEAK = rgb(222, 180, 110)
BEAK_DARK = rgb(196, 152, 96)
JAW = rgb(206, 178, 128)
MOUTH = rgb(118, 70, 54)
MEMBRANE = rgb(172, 128, 94)
MEMBRANE_SHADE = rgb(132, 102, 84)
MEMBRANE_UNDER = rgb(150, 116, 92)
SPAR = rgb(124, 96, 78)
LIMB = rgb(130, 104, 88)
LIMB_DARK = rgb(108, 88, 80)
CLAW = rgb(58, 46, 40)
LID = rgb(92, 68, 54)
EYE = rgb(20, 16, 14)
ACCENTS = [EYE, CLAW, MOUTH]
# Glowing veins (the ember drake): ring segments of the outer and inner
# membranes painted VEIN, by index (0 is between the first two rings).
OUTER_VEINS = ()
INNER_VEINS = ()
VEIN = None
BELLY_GLOW = None  # a glowing throat and belly (the ember drake)


def tone(c, base, dark, k=0.35):
    return mix(base, dark, k * (0.5 + 0.5 * hash3(c * 17.0)))


# The library rig's spread angles (pitch, yaw, roll): flight eases each bone to these.
_RIG = json.load(open(os.path.join(HERE, "..", "..", "library", "creatures", "pteranodon.json"), encoding="utf-8"))["rig"]
SPREAD = {b["name"]: tuple(b.get("spread") or (0.0, 0.0, 0.0)) for b in _RIG["bones"]}


def euler_yxz(pitch, yaw, roll):
    """glam EulerRot::YXZ, as the game turns a bone in its parent's frame."""
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


# ---------------------------------------------------------------- body
# Vertical sections: z, top, bottom, half-width. Top from the side view's back
# line; the belly is hidden by the folded wing there, so it is the 3/4 view's;
# widths from the front panel (a deep, broad chest, narrow hips).
BODY_RINGS = [
    (-0.46, 0.90, 0.68, 0.090),
    (-0.38, 1.00, 0.62, 0.135),
    (-0.27, 1.055, 0.58, 0.160),
    (-0.15, 1.065, 0.57, 0.160),
    (0.03, 1.005, 0.575, 0.145),
    (0.20, 0.915, 0.62, 0.110),
    (0.30, 0.845, 0.65, 0.080),
]
BODY_END = (0.0, 0.75, 0.37)
FAR_BODY = (0, 2, 4, 6)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.62 * w, top - 0.06 * d), (0.97 * w, top - 0.30 * d), (w, top - 0.55 * d),
           (0.80 * w, top - 0.84 * d), (0.40 * w, top - 0.98 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    if BELLY_GLOW is not None and c[1] < 0.70 and c[2] < 0.26 and abs(c[0]) < 0.12:  # a glowing underside
        return BELLY_GLOW
    if c[1] < 0.80 and c[2] < 0.05 and abs(c[0]) < 0.13:  # the cream chest and belly
        return tone(c, CHEST, BODY, 0.25)
    return tone(c, BODY, BODY_DARK)


def body(m, level):
    rows = BODY_RINGS if level == 0 else [BODY_RINGS[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(t, b, w, level))]) for z, t, b, w in rows]
    skin(m, rings, body_colour, start=(0.0, 0.82, -0.50), end=BODY_END, jitter=0.004 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- tail
TAIL = [(0.26, 0.76, 0.035), (0.36, 0.68, 0.026), (0.47, 0.56, 0.014)]
TAIL_TIP = (0.0, 0.43, 0.59)


def tail(m, level):
    path = [np.array([0.0, y, z]) for z, y, _ in TAIL]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r * 1.2, math.pi / 4 if n == 4 else 0.5)) for p, (t, u, v), (_, _, r) in zip(path, fr, TAIL)]
    skin(m, rings, lambda c, *_: tone(c, BODY, BODY_DARK), start=path[0] - fr[0][0] * 0.04, end=TAIL_TIP)


# ---------------------------------------------------------------- neck
# A short thick neck rising steeply from the chest to the back of the skull:
# a path from inside the body to inside the head, rings square to it.
NECK = [  # point (z, y), half-width, half-depth (across the neck, front to back)
    ((-0.25, 0.84), 0.115, 0.175),
    ((-0.35, 0.95), 0.095, 0.150),
    ((-0.43, 1.06), 0.080, 0.125),
    ((-0.49, 1.15), 0.075, 0.105),
    ((-0.55, 1.22), 0.070, 0.090),
]
FAR_NECK = (0, 2, 4)


def neck_half(w, d, level=0):
    pts = [(0, d), (0.65 * w, 0.80 * d), (w, 0.10 * d), (0.75 * w, -0.65 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for (z, y), _, _ in rows]
    fr = path_frames(path)
    # v is square to the neck, toward its back (the crest side)
    rings = []
    for p, (t, u, v), (_, w, d) in zip(path, fr, rows):
        rings.append(place(p, u, v, full_ring(neck_half(w, d, level))))

    def col(c, i, j):
        if BELLY_GLOW is not None and c[1] < 1.02 and c[2] < -0.36:
            return BELLY_GLOW
        # the cream throat down the front
        front = c[2] < float(np.interp(c[1], [0.80, 1.20], [-0.36, -0.53]))
        return tone(c, CHEST, NECK_COL, 0.3) if front else tone(c, NECK_COL, BODY_DARK)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.06, end=path[-1] + fr[-1][0] * 0.04,
         jitter=0.003 if level == 0 else 0.0, seed=4, organic=ORGANIC)


# ---------------------------------------------------------------- head
# Vertical slices of the skull behind the beak: z, top, bottom, half-width.
# Its top runs under the crest; the eye sits high at z -0.72.
SKULL = [
    (-0.50, 1.31, 1.13, 0.060),
    (-0.55, 1.35, 1.06, 0.092),
    (-0.63, 1.38, 1.03, 0.110),
    (-0.76, 1.38, 1.015, 0.102),
    (-0.90, 1.33, 0.99, 0.072),
]
FAR_SKULL = (0, 2, 4)
EYE_AT = np.array([0.0, 1.316, -0.718])
EYE_R = (0.036, 0.028)


def skull_half(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.04 * d), (0.95 * w, top - 0.30 * d), (w, top - 0.58 * d),
           (0.70 * w, top - 0.90 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def skull_colour(c, i, j):
    if c[1] < 1.13 and c[2] < -0.58:
        return tone(c, JAW, FACE, 0.3)
    if c[1] > 1.36:
        return tone(c, CREST_DARK, FACE, 0.4)
    return tone(c, FACE, CHEEK)


def head_at(s):
    """views.py's eye finder: the eye at s = EYE_S."""
    return EYE_AT + np.array([0.0, 0.0, (s - EYE_S) * 0.3])


EYE_S = 0.5
EYE_UP = 0.0
HEAD_BACK = np.array([0.0, 1.22, -0.50])
HEAD_NOSE = np.array([0.0, 0.88, -1.445])


def head(m, level):
    rows = SKULL if level == 0 else [SKULL[i] for i in FAR_SKULL]
    rings = [np.array([(x, y, z) for x, y in full_ring(skull_half(t, b, w, level))]) for z, t, b, w in rows]
    skin(m, rings, skull_colour, start=(0.0, 1.21, -0.47), end="flat", jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    # Eyes: a dark almond in a lid, looking out and a little forward.
    n = 6 if level == 0 else 4
    for side in (-1, 1):
        c, nrm = surface_hit(HV, HT, EYE_AT + np.array([side * 0.4, 0.0, 0.0]), np.array([-side, 0.0, 0.0]))
        look = unit(np.array([side * 0.85, 0.05, -0.50]))
        o = unit(nrm * 0.5 + look * 0.5)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n) * EYE_R[0], math.sin(2 * math.pi * q / n) * EYE_R[1]) for q in range(n)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.002)
        # one shell: the lid's rim, and a dark dome over the lid ring
        skin(m, [outer, lid], lambda c, i, j: EYE if i >= 1 else LID, start="flat", end=lid.mean(0) + o * 0.004)


# The beak: vertical slices from inside the skull to the tip, z, top, bottom,
# half-width. Its upper line runs straight on from the crest's front edge;
# a point on each side at the mouth line splits the yellow upper bill from
# the pale lower jaw (the sheet holds it a little open; closed here).
BEAK_ROWS = [
    (-0.80, 1.36, 1.02, 0.080),
    (-0.90, 1.335, 0.99, 0.072),
    (-1.10, 1.170, 0.930, 0.052),
    (-1.32, 0.985, 0.868, 0.028),
]
BEAK_TIP = (0.0, 0.878, -1.445)
FAR_BEAK = (0, 2, 3)


def mouth_y(z):
    return 0.878 + (z + 1.445) * 0.42


def beak_half(z, top, bot, w, level=0):
    mo = mouth_y(z)
    pts = [(0, top), (0.70 * w, top - 0.12 * (top - bot)), (w, mo + 0.35 * (top - mo)), (0.92 * w, mo),
           (0.60 * w, bot + 0.25 * (mo - bot)), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def beak(m, level):
    rows = BEAK_ROWS if level == 0 else [BEAK_ROWS[i] for i in FAR_BEAK]
    rings = [np.array([(x, y, z) for x, y in full_ring(beak_half(z, t, b, w, level))]) for z, t, b, w in rows]

    def col(c, i, j):
        mo = mouth_y(c[2])
        if c[1] < mo - 0.004:
            return tone(c, JAW, BEAK_DARK, 0.25)
        return tone(c, BEAK, BEAK_DARK, 0.3)

    skin(m, rings, col, start="flat", end=BEAK_TIP, seed=3)


# The crest: a blade from the forehead up and back, between a front edge (the
# face line carried on) and a back edge, lens sections across it, sunk into
# the skull at its base.
CREST_FRONT = (np.array([0.0, 1.377, -0.858]), np.array([0.0, 1.785, -0.221]))
CREST_BACK = (np.array([0.0, 1.372, -0.514]), np.array([0.0, 1.785, -0.221]))
CREST_T = [-0.12, 0.10, 0.50, 0.86]
CREST_THICK = [0.034, 0.028, 0.018, 0.008]


def crest(m, level):
    ts = CREST_T if level == 0 else [CREST_T[i] for i in (0, 2, 3)]
    th = CREST_THICK if level == 0 else [CREST_THICK[i] for i in (0, 2, 3)]
    rings = []
    for t, h in zip(ts, th):
        f = CREST_FRONT[0] + (CREST_FRONT[1] - CREST_FRONT[0]) * t
        b = CREST_BACK[0] + (CREST_BACK[1] - CREST_BACK[0]) * t
        if t < 0:
            f, b = f + np.array([0.0, -0.05, 0.02]), b + np.array([0.0, -0.05, -0.02])
        q1, q3 = f + (b - f) * 0.3, f + (b - f) * 0.7
        X1 = np.array([h, 0.0, 0.0])
        rings.append(np.array([f, q1 + X1, q3 + X1, b, q3 - X1, q1 - X1]) if level == 0
                     else np.array([f, (q1 + q3) / 2 + X1, b, (q1 + q3) / 2 - X1]))

    def col(c, i, j):
        t = (c[1] - 1.37) / (1.785 - 1.37)
        if t > 0.72:
            return tone(c, CREST_TIP, CREST_DARK, 0.3)
        return tone(c, CREST, CREST_DARK, 0.45)

    skin(m, rings, col, start="flat", end=CREST_FRONT[1] + np.array([0.0, 0.01, 0.006]))


# ---------------------------------------------------------------- the wing
# Joints at rest, left side (x < 0). The shoulder sits inside the body at
# mid-depth: the curtain's root edge runs back along its roll axis.
J_SHOULDER = np.array([-0.08, 0.80, -0.26])
J_ELBOW = np.array([-0.20, 0.53, -0.43])
J_KNUCKLE = np.array([-0.28, 0.30, -0.53])  # the wing finger's hinge, low ahead of the chest
HAND = [np.array([-0.30, 0.15, -0.62]), np.array([-0.32, 0.025, -0.72])]  # down and forward to the fingers on the ground


def mirror(p, side):
    """A left-side point on the given side (-1 left, 1 right)."""
    p = np.array(p, float)
    if side > 0:
        p[..., 0] = -p[..., 0]
    return p


def arm_roll(side):
    return SPREAD["leg_fl" if side < 0 else "leg_fr"]


def R_arm(side, open_=1.0):
    p, y, r = arm_roll(side)
    return euler_yxz(p * open_, y * open_, r * open_)


def R_finger(side):
    p, y, r = SPREAD["wing_l" if side < 0 else "wing_r"]
    return euler_yxz(p, y, r)


def finger_rest(p_flight, side):
    """A point of the outer wing, given in flight (body frame), at rest."""
    S, K = mirror(J_SHOULDER, side), mirror(J_KNUCKLE, side)
    Ra = R_arm(side)
    Kf = S + Ra @ (K - S)
    return K + (Ra @ R_finger(side)).T @ (np.asarray(p_flight) - Kf)


def knuckle_flight(side):
    S, K = mirror(J_SHOULDER, side), mirror(J_KNUCKLE, side)
    return S + R_arm(side) @ (K - S)


# The arm: shoulder (inside the body) to elbow, forearm to the knuckle, the
# hand forward onto the ground. Radii and how flat each ring is.
ARM = [(J_SHOULDER + np.array([0.03, 0.04, 0.02]), 0.066), (J_ELBOW, 0.058),
       (J_KNUCKLE, 0.048), (HAND[0], 0.036), (HAND[1], 0.024)]
FAR_ARM = (0, 1, 2, 4)


def arm(m, level, side):
    rows = ARM if level == 0 else [ARM[i] for i in FAR_ARM]
    path = [mirror(p, side) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.4)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] < 0.035:
            return CLAW
        return tone(c, LIMB, LIMB_DARK)

    tip = mirror(np.array([-0.34, 0.01, -0.82]), side)
    skin(m, rings, col, start="flat", end=tip, organic=0.5 * ORGANIC, seed=7 + side)


def membrane_ring(lead, chord_dir, normal, chord, thick, spar, level=0):
    """A closed section of membrane: a round spar at the leading edge, thinning
    to the trailing edge. Points from the leading edge over the top and back."""
    c, n = chord_dir, normal
    if level == 0:
        pts = [lead - c * spar, lead + n * spar, lead + c * (spar * 2.0 + 0.30 * chord) + n * thick,
               lead + c * chord, lead + c * (spar * 2.0 + 0.30 * chord) - n * thick, lead - n * spar]
    else:
        pts = [lead - c * spar, lead + c * 0.4 * chord + n * thick, lead + c * chord, lead + c * 0.4 * chord - n * thick]
    return np.array(pts)


def membrane_colour(c, i, j, level, normal_up, veins=()):
    """Upper surface tan, lower surface paler; the spar darker."""
    top_n = 3 if level == 0 else 2
    if j == 0 or j == (5 if level == 0 else 3):
        return tone(c, SPAR, LIMB_DARK, 0.3)
    if VEIN is not None and i in veins:
        return VEIN
    upper = j < top_n
    if upper == normal_up:
        return tone(c, MEMBRANE, MEMBRANE_SHADE, 0.55)
    return tone(c, MEMBRANE_UNDER, MEMBRANE, 0.4)


# The inner membrane at rest: stations by height from the shoulder's roll axis
# down to the knuckle. Each is the arm's point at that height and the trailing
# edge's z there; the curtain lies in the plane through the axis and the
# knuckle, so in flight it is a flat sheet behind the arm.
INNER = [  # y, trailing z, thickness: the trailing edge runs from the hip down to the hand, as the sheet's folded plate does
    (0.80, 0.38, 0.016),
    (0.62, 0.34, 0.013),
    (0.46, 0.14, 0.011),
    (0.33, -0.12, 0.010),
]
# The curtain's foot, below the knuckle and behind the hand, just outside it.
# It turns with the arm, as the rest of the curtain does: the panel_l bone is
# left empty, since its spread opens on a path of its own and tore a shared edge.
PANEL = [(0.31, -0.12, 0.009), (0.06, -0.06, 0.007)]
PANEL_OUT = 0.016  # below the knuckle, behind the hand


def curtain_x(y):
    S, K = J_SHOULDER, J_KNUCKLE
    return S[0] + (y - S[1]) * (K[0] - S[0]) / (K[1] - S[1])


def arm_z(y):
    """z of the arm's back edge at height y, rest pose."""
    ys = [J_KNUCKLE[1], J_ELBOW[1], J_SHOULDER[1]]
    zs = [J_KNUCKLE[2], J_ELBOW[2], J_SHOULDER[2]]
    return float(np.interp(y, ys, zs)) + 0.025


def curtain(m, level, side, rows, out=0.0):
    d = unit(np.array([J_KNUCKLE[0] - J_SHOULDER[0], J_KNUCKLE[1] - J_SHOULDER[1], 0.0]))
    nrm = mirror(np.array([-d[1], d[0], 0.0]), side)  # out of the curtain, toward the body's outside at rest
    if nrm[0] * side < 0:
        nrm = -nrm
    rings = []
    for y, tz, th in rows:
        lead = mirror(np.array([curtain_x(y), y, arm_z(y) if y >= J_KNUCKLE[1] else J_KNUCKLE[2] + 0.04 + (J_KNUCKLE[1] - y) * 0.3]), side)
        rings.append(membrane_ring(lead + nrm * out, np.array([0.0, 0.0, 1.0]), nrm, tz - lead[2], th, 0.018, level))
    # in flight the curtain's outside faces down: its "upper" ring side is the underside
    veins = INNER_VEINS if rows is INNER and level == 0 else ()
    skin(m, rings, lambda c, i, j: membrane_colour(c, i, j, level, normal_up=True, veins=veins), start="flat", end="flat")


# The outer wing in flight, body frame, from the knuckle: the finger's
# direction (out, a little back and down), and per station along it the
# chord (square to the finger, back), thickness and spar radius. The chord
# is narrow by the knuckle: folded, it lies up in front of the finger.
FINGER_LEN = 1.65
FINGER_SWEEP = math.radians(16.0)  # back from straight out
FINGER_DROOP = math.radians(0.0)  # down from the arm's plane
OUTER = [  # along the finger (m), chord, half-thickness, spar radius
    (0.00, 0.40, 0.014, 0.034),
    (0.18, 0.50, 0.013, 0.030),
    (0.42, 0.52, 0.012, 0.026),
    (0.66, 0.45, 0.010, 0.022),
    (0.92, 0.37, 0.008, 0.018),
    (1.16, 0.29, 0.007, 0.014),
    (1.38, 0.19, 0.005, 0.011),
    (1.54, 0.08, 0.004, 0.008),
]
FAR_OUTER = (0, 2, 3, 5, 6)


def finger_frame(side):
    """Finger direction, chord direction and the membrane's upper normal, in flight."""
    a = R_arm(side) @ mirror(unit(J_KNUCKLE - J_SHOULDER), side)  # the arm's direction in flight
    out = unit(np.array([a[0], 0.0, 0.0]))
    up_plane = unit(np.cross(np.array([0.0, 0.0, 1.0]), out)) * (-1 if side < 0 else 1)  # up in the wing's plane
    if up_plane[1] < 0:
        up_plane = -up_plane
    f = unit(out * math.cos(FINGER_SWEEP) * math.cos(FINGER_DROOP) + np.array([0.0, 0.0, math.sin(FINGER_SWEEP)])
             - UP * math.sin(FINGER_DROOP))
    chord = unit(np.array([0.0, 0.0, 1.0]) - f * f[2])
    up = unit(np.cross(chord, f)) if side < 0 else unit(np.cross(f, chord))
    if up[1] < 0:
        up = -up
    return f, chord, up


def outer_wing(m, level, side):
    rows = OUTER if level == 0 else [OUTER[i] for i in FAR_OUTER]
    f, chord, up = finger_frame(side)
    K = knuckle_flight(side)
    rings = []
    for L, c, th, sp in rows:
        lead = K + f * L
        rings.append(np.array([finger_rest(p, side) for p in membrane_ring(lead, chord, up, c, th, sp, level)]))
    tip = finger_rest(K + f * FINGER_LEN, side)
    start = finger_rest(K - f * 0.03 + chord * 0.03, side)

    veins = OUTER_VEINS if level == 0 else ()
    skin(m, rings, lambda c, i, j: membrane_colour(c, i, j, level, normal_up=True, veins=veins), start=start, end=tip)


# The folded finger at rest: up and back at FOLD_UP along the flank, leaning
# FOLD_IN in over the back, and the membrane folded down and back below it
# (FOLD_TILT from straight in toward the body), a plate from the hand up to
# the tip as on the sheet.
# wing_spreads() is the finger's and panel's spread for this fold; the library
# rig carries it (run this file to check they agree).
FOLD_UP = math.radians(39.0)
FOLD_IN = math.radians(20.0)
FOLD_TILT = math.radians(70.0)


def euler_of(R):
    """(pitch, yaw, roll) of a rotation, glam EulerRot::YXZ."""
    x = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    return (x, math.atan2(R[0, 2], R[2, 2]), math.atan2(R[1, 0], R[1, 1]))


def wing_spreads():
    """The left finger's and panel's spread angles that open the fold onto
    finger_frame()'s wing; the panel's undoes the finger's, so it turns with the arm."""
    f, chord, _ = finger_frame(-1)
    d = np.array([math.sin(FOLD_IN), math.cos(FOLD_IN) * math.sin(FOLD_UP), math.cos(FOLD_IN) * math.cos(FOLD_UP)])
    inward = unit(np.array([1.0, 0.0, 0.0]) - d * d[0])
    n = np.cross(d, inward)  # up and forward, square to the finger
    e = unit(inward * math.cos(FOLD_TILT) - n * math.sin(FOLD_TILT))
    rest = np.stack([d, e, np.cross(d, e)], 1)
    fly = np.stack([f, chord, np.cross(f, chord)], 1)
    Q = R_arm(-1).T @ fly @ rest.T
    return opening(euler_of(Q), d), euler_of(Q.T)


def opening(e, d):
    """Of the Euler triples equal to e, the one whose straight-line opening
    (compose_spread scales each angle by `open`) keeps the finger's tip
    highest on the way: another swings the wing down past the feet."""
    x, y, z = e
    tau = 2 * math.pi
    cands = [(x, y + tau * m, z + tau * n) for m in (-1, 0, 1) for n in (-1, 0, 1)]
    cands += [(math.pi - x + tau * k, y + math.pi + tau * m, z + math.pi + tau * n)
              for k in (-1, 0) for m in (-2, -1, 0) for n in (-2, -1, 0)]
    S, K = J_SHOULDER, J_KNUCKLE
    tip = d * FINGER_LEN
    ar = arm_roll(-1)

    def score(c):
        low = 9.0
        for t in np.linspace(0.0, 1.0, 21):
            Ra = euler_yxz(*(a * t for a in ar))
            p = S + Ra @ (K - S) + Ra @ euler_yxz(*(a * t for a in c)) @ tip
            low = min(low, p[1])
        return low - 0.01 * float(np.abs(c).sum())
    return max(cands, key=score)


def finger_dir_rest(side=-1):
    f, _, _ = finger_frame(side)
    K = knuckle_flight(side)
    return unit(finger_rest(K + f, side) - mirror(J_KNUCKLE, side))


# ---------------------------------------------------------------- hind legs
# Hip inside the body, a thigh down and back to the knee, a shin down to the
# ankle and a foot forward on the ground; splayed out as the front panel shows.
HIND = [  # point, radius
    (np.array([-0.07, 0.76, 0.10]), 0.080),
    (np.array([-0.10, 0.68, 0.15]), 0.080),
    (np.array([-0.16, 0.44, 0.25]), 0.050),
    (np.array([-0.21, 0.07, 0.27]), 0.030),
    (np.array([-0.23, 0.025, 0.19]), 0.030),
]
HIND_TOE = np.array([-0.24, 0.01, 0.07])
FAR_HIND = (0, 2, 3, 4)
J_HIP = np.array([-0.09, 0.70, 0.11])
J_KNEE = np.array([-0.16, 0.44, 0.23])


def hind_leg(m, level, side):
    rows = HIND if level == 0 else [HIND[i] for i in FAR_HIND]
    path = [mirror(p, side) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.4)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] < 0.03 and c[2] < 0.12:
            return CLAW
        return tone(c, LIMB, LIMB_DARK) if c[1] < 0.62 else tone(c, BODY, BODY_DARK)

    skin(m, rings, col, start="flat", end=mirror(HIND_TOE, side), organic=0.5 * ORGANIC, seed=11 + side)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}

# Bone, parent, joint (rest pose, metres before SCALE), blend (metres before
# SCALE; export.py reads blends on the scaled model, so they are scaled below).
_BONES = [
    ("body", None, (0.0, 0.82, -0.05), 0.0),
    ("neck", "body", (0.0, 0.88, -0.28), 0.10),
    ("head", "neck", (0.0, 1.20, -0.53), 0.08),
    ("beak", "head", (0.0, 1.17, -0.84), 0.12),
    ("leg_fl", "body", tuple(J_SHOULDER), 0.0),
    ("wing_l", "leg_fl", tuple(J_KNUCKLE), 0.0),
    ("panel_l", "wing_l", tuple(J_KNUCKLE), 0.0),
    ("leg_fr", "body", tuple(mirror(J_SHOULDER, 1)), 0.0),
    ("wing_r", "leg_fr", tuple(mirror(J_KNUCKLE, 1)), 0.0),
    ("panel_r", "wing_r", tuple(mirror(J_KNUCKLE, 1)), 0.0),
    ("leg_hl", "body", tuple(J_HIP), 0.10),
    ("leg_hl_low", "leg_hl", tuple(J_KNEE), 0.08),
    ("leg_hr", "body", tuple(mirror(J_HIP, 1)), 0.10),
    ("leg_hr_low", "leg_hr", tuple(mirror(J_KNEE, 1)), 0.08),
    ("tail", "body", (0.0, 0.76, 0.27), 0.06),
]


def bones():
    return [(b, p, j, L * SCALE) for b, p, j, L in _BONES]


BONES = bones()


def marks():
    out = [("body", "body", body, ()), ("tail", "tail", tail, ()), ("neck", "neck+head", neck, ()),
           ("head", "head", head, ()), ("beak", "head", beak, ()), ("crest", "head:rigid", crest, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        out += [(f"arm_{s}", f"leg_f{s}:rigid", arm, (side,)),
                (f"inner_{s}", f"leg_f{s}:rigid", curtain, (side, INNER)),
                (f"panel_{s}", f"leg_f{s}:rigid", curtain, (side, PANEL, PANEL_OUT)),
                (f"outer_{s}", f"wing_{s}:rigid", outer_wing, (side,)),
                (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", hind_leg, (side,))]
    return out


def build(level=0, head_turn=0.0, rest=False, pose=None):
    BONES[:] = bones()
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    V = V * SCALE
    if pose is not None and not rest:
        V, T, C = posed(V, T, C, pose)
    return V, T, C


# ---------------------------------------------------------------- posing
def flight_pose(open_=1.0, inner_up=0.04, tip_up=0.05):
    """anim/flight.rs `compose_spread` in a glide: every bone at its spread
    angle times `open_`, the forelimb's roll lifted by the beat, the finger
    flexed by the tip's."""
    pose = {}
    for b, sp in SPREAD.items():
        pose[b] = tuple(a * open_ for a in sp)
    for s, sd in (("l", -1.0), ("r", 1.0)):
        p, y, r = pose[f"leg_f{s}"]
        pose[f"leg_f{s}"] = (p, y, r + sd * inner_up * open_)
        p, y, r = pose[f"wing_{s}"]
        pose[f"wing_{s}"] = (p, y, r - sd * tip_up * open_)
    return pose


def posed(V, T, C, pose):
    """The built mesh posed as the game poses the exported file (posed.py's sums)."""
    import export  # noqa: E402
    import posed as P  # noqa: E402
    if pose == "flight":
        pose = flight_pose()
    mod = sys.modules[__name__]
    with contextlib.redirect_stdout(io.StringIO()):
        tri_bone, weight = export.bind(mod, V, T)
    data = {"joints": {b: [float(x) for x in JOINTS[b]] for b, _, _, _ in BONES}, "colours": [], "near": {}}
    cols = []
    for k, (t, b) in enumerate(zip(T, tri_bone)):
        p = data["near"].setdefault(b, {"map": {}, "v": [], "w": [], "t": [], "c": []})
        for i in t:
            if i not in p["map"]:
                p["map"][i] = len(p["w"])
                p["v"].extend(float(x) for x in V[i])
                p["w"].append(weight(b, i))
            p["t"].append(p["map"][i])
        p["c"].append(k)
        cols.append([float(x) * 255 for x in C[k]])
    data["colours"] = cols
    parents = {b: p for b, p, _, _ in BONES}
    PV, PT, PC = P.pose_mesh(data, "near", pose, parents)
    return PV, PT, PC


if __name__ == "__main__":
    w, pn = wing_spreads()
    print("wing_l spread", np.round(w, 4), "panel_l", np.round(pn, 4), "library:", SPREAD["wing_l"], SPREAD["panel_l"])
    print("finger at rest (left):", np.round(finger_dir_rest(-1), 3),
          f"{math.degrees(math.atan2(finger_dir_rest(-1)[1], finger_dir_rest(-1)[2])):.1f} deg up from back")
    print("finger tip at rest:", np.round(mirror(J_KNUCKLE, -1) + finger_dir_rest(-1) * FINGER_LEN, 3))
    print("knuckle in flight:", np.round(knuckle_flight(-1), 3))
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
    V, T, C = build(0, pose="flight")
    print("flight extent", np.round(V.min(0), 3), np.round(V.max(0), 3))

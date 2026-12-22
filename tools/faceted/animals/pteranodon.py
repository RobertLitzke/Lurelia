"""Pteranodon, from three sheets: refs/pteranodon_standing_sheet.jpeg, refs/pteranodon_sheet.jpeg
and refs/pteranodon_flying_top.png.

Reworked 2026-12-21, after it was found to look awkward both standing and
flying. Its rig (library/creatures/pteranodon.json) is a quadruped that flies
by its bones' `spread` angles (anim/flight.rs `compose_spread`):

- standing: the body slopes from high shoulders to low hips as the standing
  sheet draws it, the elbow behind the shoulder and the hand ahead of it. The
  folded wing is its own small mesh, a slim pleated blade up the flank
  (`build_folded`), since a rigid sheet can't fold: turned back whole, it
  hung to the ground between the legs.
- flying: the parts' directions are given in the world (`FLY_*`), and
  `spreads()` solves the rig's angles from them. The arm has an elbow, the
  finger curves back and down to its tip, the legs and feet trail.
- panel_l is the membrane behind the arm. It hangs on the finger's bone so it
  folds away with it, and turns back by as much, so it keeps with the forearm.
- beak: empty. The beak bone has role head in the rig, so the game adds
  every peck and look to it on top of the head's: tagged to it, the beak
  turned twice as far as the head. The beak is part of the head here.

After changing a joint or a FLY_ direction, run this file: it says which of
the library rig's spreads no longer agree.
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


def tone(c, base, dark, k=0.35):
    return mix(base, dark, k * (0.5 + 0.5 * hash3(c * 17.0)))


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
# Rings square to a line from the high shoulders down to the low hips: point
# (z, y), half-width, half-depth. The slope is the standing side view's back.
BODY_RINGS = [
    ((-0.42, 0.835), 0.085, 0.110),
    ((-0.355, 0.825), 0.135, 0.180),
    ((-0.25, 0.790), 0.168, 0.222),
    ((-0.12, 0.732), 0.170, 0.222),
    ((0.02, 0.664), 0.150, 0.190),
    ((0.15, 0.594), 0.122, 0.150),
    ((0.25, 0.535), 0.088, 0.108),
]
BODY_START = (0.0, 0.84, -0.47)
BODY_END = (0.0, 0.49, 0.34)
FAR_BODY = (0, 2, 4, 6)


def section(w, d, level=0):
    pts = [(0, d), (0.62 * w, 0.88 * d), (0.97 * w, 0.40 * d), (w, -0.10 * d),
           (0.80 * w, -0.68 * d), (0.40 * w, -0.96 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    line = float(np.interp(c[2], [-0.42, 0.25], [0.80, 0.50]))
    if c[1] < line - 0.03 and c[2] < 0.12 and abs(c[0]) < 0.13:  # the cream chest and belly
        return tone(c, CHEST, BODY, 0.25)
    return tone(c, BODY, BODY_DARK)


def body(m, level):
    rows = BODY_RINGS if level == 0 else [BODY_RINGS[i] for i in FAR_BODY]
    path = [np.array([0.0, y, z]) for (z, y), _, _ in rows]
    rings = [place(p, u, v, full_ring(section(w, d, level))) for p, (t, u, v), (_, w, d) in zip(path, path_frames(path), rows)]
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.004 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- tail
TAIL = [(0.24, 0.55, 0.045), (0.36, 0.495, 0.030), (0.47, 0.445, 0.016)]
TAIL_TIP = (0.0, 0.40, 0.58)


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


# ---------------------------------------------------------------- the limbs, standing
# Left side (x < 0). Standing it goes on all fours, the elbow behind the
# shoulder and the hand planted ahead of it, as the standing sheet shows.
J_SHOULDER = np.array([-0.11, 0.84, -0.22])
J_ELBOW = np.array([-0.30, 0.655, -0.02])
J_KNUCKLE = np.array([-0.375, 0.165, -0.47])  # the wing finger's hinge, low at the wrist
HAND_TIP = np.array([-0.415, 0.012, -0.60])
J_HIP = np.array([-0.085, 0.585, 0.20])
J_KNEE = np.array([-0.18, 0.36, 0.10])
J_ANKLE = np.array([-0.21, 0.095, 0.29])
TOE = np.array([-0.25, 0.012, 0.07])

# ---------------------------------------------------------------- the flight pose
# Which way each part points in a glide, in the world: x out to the side, y up,
# z back. spreads() turns these into the rig's `spread` angles.
BODY_PITCH = -0.28          # the body slopes 27 degrees standing; this leaves it 11 degrees nose-up
FLY_HUMERUS = (0.95, 0.20, 0.16)
FLY_FOREARM = (0.84, 0.13, -0.50)
FLY_NECK = 20.0             # degrees above level, along the neck
FLY_HEAD = -13.0            # and along the beak
FLY_THIGH = (-0.26, 0.93)   # y, z
FLY_SHIN = (0.02, 1.0)
FLY_FOOT = (-0.16, 0.98)
# The wing finger, bent evenly along its length: its sweep back from straight
# out and its rise, degrees, at the knuckle and at the tip.
FINGER_LEN = 1.62
FINGER_SWEEP = (4.0, 38.0)
FINGER_RISE = (7.0, -12.0)
# Chords straight back from the leading edge: along the arm (share of the way
# from shoulder to elbow, then elbow to knuckle) and along the finger (share
# of its length); with half-thickness and spar radius.
INNER = [  # bone (0 upper arm, 1 forearm), share along it, chord, thickness, spar
    (0, 0.0, 0.70, 0.014, 0.030),
    (0, 0.55, 0.60, 0.012, 0.026),
    (1, 0.0, 0.52, 0.011, 0.026),
    (1, 0.5, 0.56, 0.010, 0.026),
    (1, 1.13, 0.63, 0.009, 0.026),  # past the knuckle, under the finger's own membrane
]
OUTER = [  # share of FINGER_LEN, chord, thickness, spar
    (-0.02, 0.645, 0.010, 0.034),
    (0.14, 0.590, 0.010, 0.031),
    (0.30, 0.520, 0.009, 0.027),
    (0.47, 0.430, 0.008, 0.023),
    (0.64, 0.330, 0.007, 0.019),
    (0.80, 0.215, 0.006, 0.014),
    (0.92, 0.100, 0.005, 0.010),
]
FAR_OUTER = (0, 2, 4, 5)
CAMBER = 0.10  # how far the trailing edge hangs below the leading one, a share of the chord


def mirror(p, side):
    """A left-side point on the given side (-1 left, 1 right)."""
    p = np.array(p, float)
    if side > 0:
        p[..., 0] = -p[..., 0]
    return p


def euler_of(R):
    """(pitch, yaw, roll) of a rotation, glam EulerRot::YXZ."""
    x = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    return (x, math.atan2(R[0, 2], R[2, 2]), math.atan2(R[1, 0], R[1, 1]))


def wrap(a):
    return (a + math.pi) % (2 * math.pi) - math.pi


def side_angle(d):
    """The pitch of a direction seen from the side, from straight down, positive toward the front."""
    return math.atan2(-d[2], -d[1])


def roll_then_yaw(rest, to):
    """(0, yaw, roll) turning direction `rest` onto `to`: with no pitch, the
    stroke's roll adds onto the arm's own."""
    rest, to = unit(np.asarray(rest, float)), unit(np.asarray(to, float))
    rho = math.hypot(rest[0], rest[1])
    y = max(-rho, min(rho, to[1]))
    x = -math.sqrt(max(rho * rho - y * y, 0.0))  # the left wing opens to -x
    roll = wrap(math.atan2(y, x) - math.atan2(rest[1], rest[0]))
    yaw = wrap(math.atan2(to[0], to[2]) - math.atan2(x, rest[2]))
    return (0.0, yaw, roll)


def between(a, b):
    """The least turn from direction a to direction b, as a matrix."""
    a, b = unit(np.asarray(a, float)), unit(np.asarray(b, float))
    v, c = np.cross(a, b), float(a @ b)
    K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + K + K @ K / (1.0 + c)


def body_turn():
    return euler_yxz(BODY_PITCH, 0.0, 0.0)


def finger_path(shares):
    """Points along the flying finger from the knuckle, and its direction at each (world frame, left)."""
    n = 60
    t = np.linspace(0.0, 1.0, n + 1)

    def way(u):
        s = math.radians(FINGER_SWEEP[0] + (FINGER_SWEEP[1] - FINGER_SWEEP[0]) * max(u, 0.0) ** 1.1)
        r = math.radians(FINGER_RISE[0] + (FINGER_RISE[1] - FINGER_RISE[0]) * max(u, 0.0))
        return np.array([-math.cos(s) * math.cos(r), math.sin(r), math.sin(s) * math.cos(r)])
    pts = [np.zeros(3)]
    for a, b in zip(t[:-1], t[1:]):
        pts.append(pts[-1] + way((a + b) / 2) * FINGER_LEN / n)
    pts = np.array(pts)
    at = [np.array([np.interp(s, t, pts[:, k]) for k in range(3)]) if s >= 0 else way(0.0) * s * FINGER_LEN for s in shares]
    return at, [way(s) for s in shares]


# The finger folded at rest: up and back along the flank from the wrist. The
# folded wing is drawn by `blade` (build_folded); this is the way the spread
# wing swings out from as it opens.
FOLD_UP = math.radians(40.0)
FOLD_IN = math.radians(6.0)
FOLD_TILT = math.radians(-75.0)  # the membrane above the finger, clear of the ground


def spreads():
    """Every bone's `spread` (pitch, yaw, roll) for the flight pose above."""
    Rb = body_turn()
    out = {"body": (BODY_PITCH, 0.0, 0.0)}
    bones = {b: np.array(j) for b, _, j, _ in _BONES}
    # neck and head
    nd = bones["head"] - bones["neck"]
    neck_rest = math.degrees(math.atan2(nd[1], -nd[2]))
    hd = HEAD_NOSE - HEAD_BACK
    head_rest = math.degrees(math.atan2(hd[1], -hd[2]))
    neck = math.radians(FLY_NECK - neck_rest)
    head = math.radians(FLY_HEAD - head_rest)
    out["neck"] = (neck - BODY_PITCH, 0.0, 0.0)
    out["head"] = (head - neck, 0.0, 0.0)
    # hind legs, trailing
    turn = BODY_PITCH
    for b, a, z, fly in (("leg_hl", J_HIP, J_KNEE, FLY_THIGH), ("leg_hl_low", J_KNEE, J_ANKLE, FLY_SHIN), ("foot_hl", J_ANKLE, TOE, FLY_FOOT)):
        t = side_angle((0.0, *fly)) - side_angle(z - a)
        t = t - 2 * math.pi if t > 0.3 else t + 2 * math.pi if t < -math.pi else t  # swung back, never up over the front
        out[b] = (t - turn, 0.0, 0.0)
        turn = t
    # the arm: the upper arm by roll and yaw, the forearm by the least turn
    out["leg_fl"] = roll_then_yaw(J_ELBOW - J_SHOULDER, Rb.T @ (np.array(FLY_HUMERUS) * (-1, 1, 1)))
    Rh = euler_yxz(*out["leg_fl"])
    Qf = between(J_KNUCKLE - J_ELBOW, Rh.T @ Rb.T @ (np.array(FLY_FOREARM) * (-1, 1, 1)))
    out["leg_fl_low"] = euler_of(Qf)
    arm = Rb @ Rh @ Qf
    # the finger, from its fold onto finger_path()'s start
    _, (f,) = finger_path([0.0])
    chord = unit(np.array([0.0, 0.0, 1.0]) - f * f[2])
    d = np.array([math.sin(FOLD_IN), math.cos(FOLD_IN) * math.sin(FOLD_UP), math.cos(FOLD_IN) * math.cos(FOLD_UP)])
    inward = unit(np.array([1.0, 0.0, 0.0]) - d * d[0])
    e = unit(inward * math.cos(FOLD_TILT) - np.cross(d, inward) * math.sin(FOLD_TILT))
    rest = np.stack([d, e, np.cross(d, e)], 1)
    fly = np.stack([f, chord, np.cross(f, chord)], 1)
    Q = arm.T @ fly @ rest.T
    out["wing_l"] = opening(euler_of(Q), d, out)
    # the arm's membrane hangs on the finger's bone but keeps with the forearm
    out["panel_l"] = euler_of(Q.T)
    for b in list(out):
        if b.endswith(("_l", "_fl", "_hl", "_fl_low", "_hl_low")):
            p, y, r = out[b]
            out[right(b)] = (p, -y, -r)
    return {b: tuple(round(float(a), 4) + 0.0 for a in v) for b, v in out.items()}


def right(b):
    return b.replace("_fl", "_fr").replace("_hl", "_hr") if "_fl" in b or "_hl" in b else b[:-1] + "r"


def opening(e, d, arm):
    """Of the Euler triples equal to e, the one whose straight-line opening
    (compose_spread scales each angle by `open`) keeps the finger's tip
    highest on the way: another swings the wing down past the feet."""
    x, y, z = e
    tau = 2 * math.pi
    cands = [(x, y + tau * m, z + tau * n) for m in (-1, 0, 1) for n in (-1, 0, 1)]
    cands += [(math.pi - x + tau * k, y + math.pi + tau * m, z + math.pi + tau * n)
              for k in (-1, 0) for m in (-2, -1, 0) for n in (-2, -1, 0)]
    tip = d * FINGER_LEN

    def score(c):
        low = 9.0
        for t in np.linspace(0.0, 1.0, 21):
            Rh = euler_yxz(*(a * t for a in arm["leg_fl"]))
            Rf = Rh @ euler_yxz(*(a * t for a in arm["leg_fl_low"]))
            K = J_SHOULDER + Rh @ (J_ELBOW - J_SHOULDER) + Rf @ (J_KNUCKLE - J_ELBOW)
            p = K + Rf @ euler_yxz(*(a * t for a in c)) @ tip
            low = min(low, p[1])
        return low - 0.01 * float(np.abs(c).sum())
    return max(cands, key=score)


def flight_frames():
    """The left arm in a glide: where the shoulder, elbow and knuckle are and
    how the arm and finger bones have turned (world frame)."""
    sp = spreads()
    Rb = body_turn()
    B = np.array(_BONES[0][2])
    S = B + Rb @ (J_SHOULDER - B)
    Rh = Rb @ euler_yxz(*sp["leg_fl"])
    E = S + Rh @ (J_ELBOW - J_SHOULDER)
    Rf = Rh @ euler_yxz(*sp["leg_fl_low"])
    K = E + Rf @ (J_KNUCKLE - J_ELBOW)
    return S, E, K, Rf, Rf @ euler_yxz(*sp["wing_l"])


# ---------------------------------------------------------------- the arm
# Two skins that overlap at the elbow: it bends at a right angle standing, and
# export.py's cut square to the forearm would give the forearm the whole arm.
UPPER_ARM = [  # point, radius: heavy at the shoulder
    (J_SHOULDER + np.array([0.035, 0.035, -0.02]), 0.088),
    (J_SHOULDER + (J_ELBOW - J_SHOULDER) * 0.45, 0.076),
    (J_ELBOW + (J_ELBOW - J_SHOULDER) * 0.06, 0.054),
]
FOREARM = [
    (J_ELBOW - (J_KNUCKLE - J_ELBOW) * 0.05, 0.050),
    (J_ELBOW + (J_KNUCKLE - J_ELBOW) * 0.22, 0.057),
    (J_ELBOW + (J_KNUCKLE - J_ELBOW) * 0.72, 0.040),
    (J_KNUCKLE, 0.045),
    (J_KNUCKLE + (HAND_TIP - J_KNUCKLE) * 0.62, 0.036),
]
FAR_FOREARM = (0, 1, 3)


def limb_colour(c, i, j):
    return tone(c, BODY, BODY_DARK) if c[1] > 0.60 else tone(c, LIMB, LIMB_DARK)


def limb(m, level, side, rows, end, seed):
    path = [mirror(p, side) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 6 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.4)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]
    skin(m, rings, limb_colour, start="flat", end=end, organic=0.5 * ORGANIC, seed=seed)


def upper_arm(m, level, side):
    end = J_ELBOW + (J_ELBOW - J_SHOULDER) * 0.16
    limb(m, level, side, UPPER_ARM if level == 0 else UPPER_ARM[::2], mirror(end, side), 7)


def forearm(m, level, side):
    limb(m, level, side, FOREARM if level == 0 else [FOREARM[i] for i in FAR_FOREARM], mirror(HAND_TIP, side), 8)


def fingers(m, level, side):
    """Three short clawed fingers spread on the ground ahead of the wrist."""
    palm = J_KNUCKLE + (HAND_TIP - J_KNUCKLE) * 0.62
    for a in ((-0.55, 0.0, 0.55) if level == 0 else (0.0,)):
        d = np.array([-0.25 - math.sin(a), 0.0, -math.cos(a)])
        d = unit(d)
        tip = np.array([palm[0], 0.010, palm[2]]) + d * 0.155
        mid = palm * 0.45 + tip * 0.55 + UP * 0.012
        path = [mirror(p, side) for p in (palm + UP * 0.004, mid)]
        fr = path_frames(path, flip_up=False)
        rings = [place(p, u, v, poly(3 if level else 4, r, r, 0.5)) for p, (t, u, v), r in zip(path, fr, (0.026, 0.017))]
        skin(m, rings, lambda c, i, j: CLAW if i >= 1 else tone(c, LIMB, LIMB_DARK), start="flat", end=mirror(tip, side))


# ---------------------------------------------------------------- the spread wing
def membrane_ring(lead, back, normal, chord, thick, spar, level=0):
    """A closed section of membrane: a spar at the leading edge, thinning to
    the trailing edge. Points from the leading edge over the top and back."""
    if level == 0:
        pts = [lead - back * spar, lead + normal * spar, lead + back * (spar * 2.0 + 0.42 * chord) + normal * thick,
               lead + back * chord, lead + back * (spar * 2.0 + 0.42 * chord) - normal * thick, lead - normal * spar]
    else:
        pts = [lead - back * spar, lead + back * 0.4 * chord + normal * thick, lead + back * chord, lead + back * 0.4 * chord - normal * thick]
    return np.array(pts)


def membrane_colour(c, j, level):
    """The upper side tan, the lower side paler; the spar darker."""
    if j == 0 or j == (5 if level == 0 else 3):
        return tone(c, SPAR, LIMB_DARK, 0.3)
    if j < (3 if level == 0 else 2):
        return tone(c, MEMBRANE, MEMBRANE_SHADE, 0.55)
    return tone(c, MEMBRANE_UNDER, MEMBRANE, 0.4)


def spread_skin(m, level, side, leads, rows, turn, joint_fly, tip=None):
    """A membrane built in the glide's own frame and turned back to rest with
    its bone: `turn` the bone's turn in the glide, `joint_fly` where the
    knuckle is in it."""
    back = unit(np.array([0.0, -CAMBER, 1.0]))

    def rest(p):
        return mirror(J_KNUCKLE + (np.atleast_2d(p) - joint_fly) @ turn, side)
    rings = []
    for lead, (chord, th, sp) in zip(leads, rows):
        ring = rest(membrane_ring(lead, back, unit(np.cross(back, np.array([-1.0, 0.0, 0.0]))) * -1.0, chord, th, sp, level))
        rings.append(ring)
    skin(m, rings, lambda c, i, j: membrane_colour(c, j, level), start="flat", end="flat" if tip is None else rest(tip)[0])


def inner_wing(m, level, side):
    S, E, K, Rf, _ = flight_frames()
    rows = INNER if level == 0 else [INNER[i] for i in (0, 2, 4)]
    leads = [S + (E - S) * t if b == 0 else E + (K - E) * t for b, t, *_ in rows]
    spread_skin(m, level, side, leads, [r[2:] for r in rows], Rf, K)


def outer_wing(m, level, side):
    _, _, K, _, Rw = flight_frames()
    rows = OUTER if level == 0 else [OUTER[i] for i in FAR_OUTER]
    at, _ = finger_path([r[0] for r in rows] + [1.0])
    spread_skin(m, level, side, [K + p for p in at[:-1]], [r[1:] for r in rows], Rw, K, tip=K + at[-1])


# ---------------------------------------------------------------- the folded wing
# Standing, the finger folds back up the flank with the membrane pleated along
# it: a slim blade from the wrist, past the elbow, to a point over the rump.
# Drawn in place of the spread wing as it folds (build_folded; anim/mod.rs).
BLADE = [  # the finger's edge (below), the membrane's edge (above), how deep the pleats
    ((-0.385, 0.155, -0.455), (-0.375, 0.260, -0.420), 0.022),
    ((-0.410, 0.265, -0.190), (-0.365, 0.480, -0.130), 0.030),
    ((-0.400, 0.430, 0.130), (-0.320, 0.665, 0.130), 0.030),
    ((-0.365, 0.660, 0.360), (-0.285, 0.815, 0.310), 0.022),
    ((-0.320, 0.930, 0.540), (-0.275, 1.000, 0.490), 0.012),
]
BLADE_TIP = (-0.285, 1.21, 0.70)
FAR_BLADE = (0, 2, 3)


def blade(m, level, side):
    rows = BLADE if level == 0 else [BLADE[i] for i in FAR_BLADE]
    rings = []
    for lo, hi, dp in rows:
        lo, hi = np.array(lo), np.array(hi)
        out = np.array([-1.0, 0.0, 0.0])
        at = lambda t, o: lo + (hi - lo) * t + out * o  # noqa: E731
        pts = [at(0.0, 0.0), at(0.10, dp), at(0.36, dp * 0.35), at(0.62, dp * 0.95), at(1.0, 0.0), at(0.5, -dp * 0.7)] if level == 0 \
            else [at(0.0, 0.0), at(0.35, dp), at(1.0, 0.0), at(0.5, -dp * 0.6)]
        rings.append(mirror(np.array(pts), side))

    def col(c, i, j):
        if j == 0 or j == (5 if level == 0 else 3) and c[1] < 0.2:
            return tone(c, SPAR, LIMB_DARK, 0.3)
        return tone(c, MEMBRANE, MEMBRANE_SHADE, 0.9 if j % 2 else 0.3)

    skin(m, rings, col, start="flat", end=mirror(np.array(BLADE_TIP), side))


def web(m, level, side):
    """The slack of the arm's membrane, tucked between the elbow and the flank."""
    rows = [((-0.330, 0.44, -0.20), (-0.385, 0.36, -0.10), (-0.24, 0.44, -0.06)),
            ((-0.285, 0.655, 0.02), (-0.345, 0.60, 0.09), (-0.13, 0.62, 0.06)),
            ((-0.18, 0.70, 0.14), (-0.26, 0.60, 0.20), (-0.10, 0.60, 0.18))]
    skin(m, [mirror(np.array(r), side) for r in rows], lambda c, i, j: tone(c, MEMBRANE_SHADE, MEMBRANE, 0.6), start="flat", end="flat")


# ---------------------------------------------------------------- hind legs
HIND = [  # point, radius
    (np.array([-0.065, 0.63, 0.20]), 0.090),
    (np.array([-0.125, 0.51, 0.165]), 0.082),
    (np.array([-0.166, 0.40, 0.118]), 0.060),  # just above the knee
    (J_KNEE, 0.052),
    (np.array([-0.193, 0.26, 0.175]), 0.042),
    (J_ANKLE, 0.028),
]
FAR_HIND = (0, 2, 3, 5)


def hind_leg(m, level, side):
    rows = HIND if level == 0 else [HIND[i] for i in FAR_HIND]
    path = [mirror(p, side) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 6 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.4)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: tone(c, LIMB, LIMB_DARK) if c[1] < 0.40 else tone(c, BODY, BODY_DARK), start="flat", end="flat",
         organic=0.5 * ORGANIC, seed=11)


def foot(m, level, side):
    """The long foot: from the heel forward and down onto the toes."""
    heel = J_ANKLE + np.array([0.0, 0.006, 0.012])
    ball = J_ANKLE + (TOE - J_ANKLE) * 0.6 + UP * 0.004
    path = [mirror(p, side) for p in (heel, ball)]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, w, h, 0.5)) for p, (t, u, v), (w, h) in zip(path, fr, ((0.031, 0.031), (0.046, 0.020)))]
    skin(m, rings, lambda c, i, j: CLAW if c[2] < TOE[2] + 0.055 else tone(c, LIMB, LIMB_DARK), start="flat", end=mirror(TOE, side))


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def limb_bones():
    """The limbs' and wings' bones for the joints above, both sides."""
    out = []
    for side in (-1, 1):
        f, h, w = ("fl", "hl", "l") if side < 0 else ("fr", "hr", "r")
        at = lambda p: tuple(float(x) for x in mirror(p, side))  # noqa: E731
        out += [(f"leg_{f}", "body", at(J_SHOULDER), 0.08), (f"leg_{f}_low", f"leg_{f}", at(J_ELBOW), 0.07),
                (f"wing_{w}", f"leg_{f}_low", at(J_KNUCKLE), 0.0), (f"panel_{w}", f"wing_{w}", at(J_KNUCKLE), 0.0),
                (f"leg_{h}", "body", at(J_HIP), 0.10), (f"leg_{h}_low", f"leg_{h}", at(J_KNEE), 0.07),
                (f"foot_{h}", f"leg_{h}_low", at(J_ANKLE), 0.0)]
    return out


# Bone, parent, joint (rest pose, metres before SCALE), blend (metres before
# SCALE; export.py reads blends on the scaled model, so they are scaled below).
_BONES = [
    ("body", None, (0.0, 0.76, -0.12), 0.0),
    ("neck", "body", (0.0, 0.88, -0.28), 0.12),
    ("head", "neck", (0.0, 1.20, -0.53), 0.08),
    ("beak", "head", (0.0, 1.17, -0.84), 0.12),
    ("tail", "body", (0.0, 0.52, 0.28), 0.06),
] + limb_bones()


def bones():
    return [(b, p, j, L * SCALE) for b, p, j, L in _BONES]


BONES = bones()

# Feeding, the neck swings out over the hands with the beak lifted off the
# chest (motors.rs `graze`).
FEED = {"feed_neck": 1.25, "feed_head": -0.7}


def marks():
    out = [("body", "body", body, ()), ("tail", "tail", tail, ()), ("neck", "neck+head", neck, ()),
           ("head", "head", head, ()), ("beak", "head", beak, ()), ("crest", "head:rigid", crest, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        out += [(f"arm_{s}", f"leg_f{s}:rigid", upper_arm, (side,)),
                (f"forearm_{s}", f"leg_f{s}_low:rigid", forearm, (side,)),
                (f"fingers_{s}", f"leg_f{s}_low:rigid", fingers, (side,)),
                (f"inner_{s}", f"panel_{s}:rigid", inner_wing, (side,)),
                (f"outer_{s}", f"wing_{s}:rigid", outer_wing, (side,)),
                (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", hind_leg, (side,)),
                (f"foot_{s}", f"foot_h{s}:rigid", foot, (side,))]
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


def build_folded(level=0):
    """The folded wings, each on its wing bone (export.py `folded`)."""
    m = Model()
    for side in (-1, 1):
        m.tag = f"wing_{'l' if side < 0 else 'r'}"
        blade(m, level, side)
        web(m, level, side)
    V, T, C = m.arrays()
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- posing
def flight_pose(open_=1.0):
    """anim/flight.rs `compose_spread` in a level glide."""
    return {b: tuple(a * open_ for a in sp) for b, sp in spreads().items()}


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


def report(creature, build_=None, spreads_=None):
    """Whether the library rig's spreads are this module's, and the sizes."""
    rig = json.load(open(os.path.join(HERE, "..", "..", "library", "creatures", f"{creature}.json"), encoding="utf-8"))["rig"]
    mine = (spreads_ or spreads)()
    for b in rig["bones"]:
        a, z = tuple(b.get("spread") or (0, 0, 0)), mine.get(b["name"], (0, 0, 0))
        if max(abs(p - q) for p, q in zip(a, z)) > 1e-3:
            print("library spread differs:", b["name"], a, "should be", z)
    for lv in (0, 1):
        V, T, C = (build_ or build)(lv)
        print(f"level {lv}: {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
    V, T, C = (build_ or build)(0, pose="flight")
    print("flight extent", np.round(V.min(0), 3), np.round(V.max(0), 3))


if __name__ == "__main__":
    report(GAME_CREATURE)

"""River otter, traced from refs/otter_sheet.jpg (the user's four-view sheet of it
walking; refs/otter_back_sheet.jpg shows it floating on its back, for the
belly's colour).

Started from the skunk (skunk.py), on the same kind of rig as the skunk and
raccoon: one bone a leg, ear and tail bones, no neck bone. Against the skunk:
a long body, highest over the hips with a dip behind the shoulders, a long
thick neck carrying the head high, a broad flat head with small round ears set
low and far back, short legs on broad webbed paws, and a thick tail tapering
to a point. Brown, lighter over the back, with cream cheeks, chin and throat
running down into the chest, and a pale tan belly.

The user's budget: 800-900 triangles near.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "otter"
TITLE = "River otter"
GAME_CREATURE = "otter"  # the library creature compare.py sets it against
SCALE = 1.0  # traced at a real otter's size (0.75 m nose to rump, 1.0 m with the tail), as the voxel otter is
HEAD_FOCUS = tuple(np.array([0.0, 0.40, -0.36]) * SCALE)  # where views.py and compare.py aim their head shots
ORGANIC = 1.0
# The side panel's shadow closes the gap under the belly: a floor cut 15 px
# above the soles. The top panel's lower half is lost in its cast shadow, so its
# mask is the upper half (by saturation) mirrored about the midline.
REFS = {
    "side": dict(image="refs/otter_sheet.jpg", crop=(1080, 60, 1960, 580), nose_px=18, rump_px=640,
                 ground_px=505, nose_z=-0.45, length=0.75, floor_cut=490, bg="corner"),
    "top": dict(image="refs/otter_sheet.jpg", mask="refs/otter_top_mask.png", crop=(150, 620, 1050, 940),
                nose_px=22, rump_px=665, mid_px=232, nose_z=-0.45, length=0.75),
}


COAT = rgb(124, 88, 66)         # the brown flank
COAT_LIGHT = rgb(150, 114, 88)  # the lighter facets over the back
COAT_DARK = rgb(96, 66, 50)
BELLY = rgb(164, 134, 106)      # the pale tan belly (the back-float sheet)
CREAM = rgb(224, 204, 174)      # cheeks, chin, throat
CHEST = rgb(184, 158, 130)
LEG = rgb(94, 68, 54)
PAW = rgb(88, 62, 48)
CLAW = rgb(206, 190, 164)
EAR_IN = rgb(84, 56, 40)
NOSE = rgb(50, 38, 32)
LID = rgb(40, 30, 26)
EYE = rgb(12, 10, 10)
ACCENTS = [NOSE, LID, EYE, CLAW, CREAM]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, back, belly, half-width, keel: the back from the side view, widths from the top view
    (-0.200, 0.360, 0.150, 0.080, 0.45),  # chest front, low: the neck rises out of it
    (-0.160, 0.390, 0.128, 0.094, 0.45),
    (-0.120, 0.392, 0.120, 0.100, 0.50),  # the dip behind the shoulders
    (-0.070, 0.378, 0.122, 0.100, 0.55),
    (-0.020, 0.386, 0.132, 0.101, 0.58),
    (0.040, 0.405, 0.132, 0.104, 0.58),
    (0.090, 0.410, 0.122, 0.104, 0.55),   # the hips, highest
    (0.140, 0.405, 0.115, 0.100, 0.52),
    (0.190, 0.390, 0.128, 0.090, 0.50),
    (0.235, 0.362, 0.150, 0.074, 0.50),
    (0.270, 0.330, 0.180, 0.054, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a round back, full sides, a rounded belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.60 * w, top - 0.05 * d), (0.94 * w, top - 0.25 * d), (w, top - 0.50 * d),
                (0.90 * w, top - 0.74 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.13 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def throat_line(z):
    """The cream's upper edge down the throat into the chest (side view)."""
    return float(np.interp(z, [-0.32, -0.27, -0.22, -0.17, -0.12], [0.380, 0.345, 0.300, 0.240, 0.200]))


def throat(c):
    """On the cream of the throat and chest: under the line and toward the front, not down the sides."""
    x, y, z = c
    return y < throat_line(z) and abs(x) < 0.050 + 0.4 * (throat_line(z) - y)


def body_colour(c, *_):
    x, y, z = c
    if z < -0.10 and throat(c):
        return mix(CHEST, CREAM, smooth(-0.14, -0.20, z))
    col = mix(COAT, BELLY, smooth(0.20, 0.15, y))
    col = mix(col, COAT_LIGHT, 0.45 * smooth(0.33, 0.40, y))
    return mix(col, COAT_DARK if hash3(np.array([x, y, z]) * 7.7) < 0 else COAT_LIGHT,
               0.22 * abs(hash3(np.array([x, y, z]) * 9.1)))  # the painted mottle


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: body_colour(c), start=(0, 0.30, -0.205), end=(0, 0.26, 0.285),
         jitter=0.0015 if level == 0 else 0.001, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    tone = 0.03 + 0.06 * ORGANIC
    m.add(V, T, [np.clip(body_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: a long thick neck rising from the shoulders into the head
    (-0.150, 0.405, 0.160, 0.082),  # its root, inside the shoulders, stays with the body
    (-0.195, 0.445, 0.160, 0.084),
    (-0.235, 0.468, 0.200, 0.079),
    (-0.265, 0.478, 0.250, 0.077),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[k] for k in (0, 2, 3)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        if throat(c):
            return CREAM
        return mix(COAT, COAT_LIGHT, 0.4 * smooth(0.42, 0.47, c[1]))

    skin(m, rings, col, start="flat", end="flat", jitter=0.0015 if level == 0 else 0.0008, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.410, -0.250])
HEAD_NOSE = np.array([0.0, 0.393, -0.452])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (top * w, 0.98 * a), (brow * w + 0.5 * ruff, 0.82 * a), (w + 1.1 * ruff, 0.22 * a), (0.98 * w + 0.9 * ruff, -0.25 * b),
           (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw, ruff, top.
# A broad flat skull, full cheeks, a short blunt muzzle with a broad black nose.
HEAD = [  # in metres, from the side and top views' outlines
    (0.05, (0.078, 0.068, 0.085, 0.92, 1.00, 0.004, 0.80)),
    (0.20, (0.082, 0.076, 0.085, 0.94, 1.02, 0.004, 0.80)),
    (0.35, (0.078, 0.073, 0.082, 0.96, 1.02, 0.002, 0.78)),
    (0.50, (0.070, 0.069, 0.075, 1.00, 1.00, 0.0, 0.72)),
    (0.63, (0.064, 0.060, 0.069, 0.98, 1.00, 0.0, 0.66)),
    (0.76, (0.056, 0.045, 0.063, 0.96, 0.98, 0.0, 0.60)),
    (0.88, (0.046, 0.024, 0.050, 0.94, 0.92, 0.0, 0.60)),
    (0.96, (0.030, 0.010, 0.028, 0.92, 0.84, 0.0, 0.60)),
]


def head_s(z):
    return (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])


def face_colour(c):
    x, y, z = c
    s = head_s(z)
    ay = HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * s  # the head axis here
    if s >= 0.91 and y > ay - 0.012 and abs(x) < 0.024:
        return NOSE
    # cream below a line that runs from the nose's top under the eye and back down the cheek
    edge = ay + float(np.interp(s, [0.0, 0.30, 0.55, 0.80, 1.0], [-0.050, -0.012, 0.004, 0.012, 0.010]))
    if y < edge or (s > 0.82 and y < ay + 0.014):
        return CREAM
    return mix(COAT, COAT_LIGHT, 0.5 * smooth(ay + 0.03, ay + 0.06, y))


EYE_S = 0.55
EYE_UP = 0.020  # the eye's centre above the head axis, as on the sheet


def head(m, level):
    rows = [HEAD[i] for i in (0, 1, 3, 4, 6, 7)] if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.002,
         jitter=0.0012 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    tone = 0.03 + 0.06 * 0.6 * ORGANIC
    m.add(V, T, [np.clip(face_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])

    # Eyes: a faceted almond, black, seated high on the head and looking forward and out
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.45 + v * 0.15)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.0105, y * 0.0084 - 0.0014 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.0005, depth=0.003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0018)
    return t, u, v


EAR_BASE = np.array([0.060, 0.440, -0.262])
EAR_TIP = np.array([0.078, 0.476, -0.254])


def ear(m, level, side):
    """A small round ear, low and far back on the head, cupped open to the side."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.70 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs deep into the skull, so the ear stays attached when the head turns
    rows = [(-0.50, 0.012, 0.007), (0.35, 0.020, 0.007), (0.90, 0.011, 0.004)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        return EAR_IN if j == 1 else COAT

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far hind stands forward of the near one (leg()).


FORE = [
    (0.068, -0.140, 0.320, 0.036, 0.050, 0.050),  # top of the shoulder, inside the body
    (0.085, -0.150, 0.220, 0.044, 0.055, 0.050),  # upper arm
    (0.086, -0.160, 0.120, 0.035, 0.040, 0.040),  # elbow
    (0.084, -0.165, 0.055, 0.030, 0.033, 0.033),  # forearm
    (0.082, -0.170, 0.022, 0.028, 0.030, 0.030),  # wrist
    (0.082, -0.192, 0.008, 0.036, 0.060, 0.030),  # the broad paw, the claws in front
    (0.082, -0.195, 0.0, 0.036, 0.065, 0.030),    # sole: toes at z -0.26
]


HIND = [
    (0.072, 0.170, 0.330, 0.040, 0.060, 0.060),   # hip, inside the body
    (0.090, 0.180, 0.220, 0.050, 0.060, 0.060),   # haunch and thigh
    (0.090, 0.200, 0.120, 0.036, 0.045, 0.050),   # stifle
    (0.088, 0.225, 0.060, 0.028, 0.030, 0.030),   # running down and back to the heel
    (0.086, 0.235, 0.025, 0.025, 0.028, 0.028),   # ankle
    (0.086, 0.212, 0.008, 0.036, 0.062, 0.035),   # the foot, flat from heel to toes
    (0.086, 0.212, 0.0, 0.036, 0.066, 0.035),     # sole: toes at 0.146, heel at 0.247
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 3, 5, 6) if level == 0 else (0, 2, 5, 6)
    rows = [rows[i] for i in keep]
    # the far hind stands forward of the near one, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (-0.02, 0.30)) if fore else ((0.0, 1.0) if side < 0 else (-0.09, 0.30))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return CLAW if c[2] < path[-1][2] - 0.75 * rows[-1][4] else PAW
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 0.20), c[2]])), smooth(0.16, 0.28, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.003, end="flat", jitter=0.0015 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down and back to the tip, half-depth, half-width
    ((0.0, 0.255, 0.250), 0.075, 0.075),
    ((0.0, 0.215, 0.300), 0.068, 0.058),
    ((0.0, 0.170, 0.340), 0.058, 0.044),
    ((0.0, 0.122, 0.380), 0.044, 0.034),
    ((0.0, 0.094, 0.420), 0.033, 0.028),
    ((0.0, 0.075, 0.460), 0.025, 0.022),
    ((0.0, 0.064, 0.500), 0.017, 0.016),
    ((0.0, 0.058, 0.535), 0.010, 0.009),
]


def tail(m, level):
    """Thick at the root and tapering to a point, the thick end part of the rump."""
    rows = [TAIL[i] for i in (0, 1, 2, 3, 5, 7)] if level == 0 else [TAIL[i] for i in (0, 2, 4, 7)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, wx, wy, math.pi / 2)) for p, (t, u, v), (_, wy, wx) in zip(path, fr, rows)]

    def col(c, i, j):
        lit = smooth(-0.01, 0.02, (c - path[min(max(i, 0), len(path) - 1)]) @ np.array([0, 1.0, 0]))
        return mix(COAT_DARK, COAT, 0.6 * lit)

    end = path[-1] + (path[-1] - path[-2]) * 0.5
    skin(m, rings, col, start="flat", end=tuple(end), jitter=0.0012 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the base of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.33, -0.17])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.32, 0.42, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# With no neck bone the graze motor tips the head alone; the head joint sits
# low at the neck's root, so the whole neck swings down with the head.
FEED = {"feed_head": 1.35, "feed_crouch": 0.0}

# How it lies on its back afloat (feedback: its own pose, as on the back sheet),
# in place of swim.rs's pose by role: per bone (pitch, yaw, roll), in the
# body's frame, which is upside down once rolled. So the legs, hanging, point
# at the sky; + pitch swings a leg toward the head and lowers the head into
# the water, - pitch raises it. The head lifts to look along the chest, the
# fore paws fold onto the chest, the hind legs lie back beside the tail, a
# little splayed with the feet up, and the tail trails flat.
BACK_POSE = {
    "head": (-0.95, 0.0, 0.0),
    "leg_fl": (0.60, 0.0, 0.35),
    "leg_fr": (0.60, 0.0, -0.35),
    "leg_hl": (-0.95, 0.0, -0.22),
    "leg_hr": (-0.95, 0.0, 0.22),
    "tail": (-0.65, 0.0, 0.0),
}

# The game's rig (library/creatures/otter.json "rig", the raccoon's and the
# skunk's bones and roles): one bone a leg and no neck bone. Joints in metres
# at the traced size (build() applies SCALE), and the blend past each joint.
BONES = [
    ("body", None, (0.0, 0.27, 0.02), 0.0),
    ("head", "body", (0.0, 0.25, -0.190), 0.05),  # low at the neck's root, so the neck swings down with the head (FEED)
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.01),
    ("ear_r", "head", tuple(EAR_BASE), 0.01),
    ("leg_fl", "body", (-0.085, 0.30, -0.145), 0.05),
    ("leg_fr", "body", (0.085, 0.30, -0.145), 0.05),
    ("leg_hl", "body", (-0.090, 0.30, 0.180), 0.05),
    ("leg_hr", "body", (0.090, 0.30, 0.180), 0.05),
    ("tail", "body", (0.0, 0.26, 0.255), 0.03),
]


def build(level=0, head_turn=18.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl", leg, (-1, True, rest)), ("fore_r", "leg_fr", leg, (1, True, rest)),
              ("hind_l", "leg_hl", leg, (-1, False, rest)), ("hind_r", "leg_hr", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

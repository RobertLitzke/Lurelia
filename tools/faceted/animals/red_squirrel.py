"""Red squirrel, traced from refs/red_squirrel_sheet.jpg (the user's four-view
sheet, standing on all fours).

Started from the prairie dog (prairie_dog.py): body rings, neck slices, head
rows, traced leg tables, at a real red squirrel's size (0.21 m nose to rump).
A slim rust-red tree squirrel: a round head with big dark eyes, tall ears
ending in dark tufts, a cream chest and muzzle, short fore legs, a big
folded haunch with long hind feet, and a plume of a tail rising from the
rump and curling over at the top.

The game's red squirrel is `like` squirrel and takes its rig (plan
"hopper"): one bone a leg, ear bones, a tail bone and no neck bone, so the
neck skin blends from the body into the head and each ear rides its own bone.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "red_squirrel"
TITLE = "Red squirrel"
GAME_CREATURE = "red_squirrel"
HEAD_FOCUS = (0.0, 0.165, -0.135)  # after SCALE
# Traced at a real red squirrel's size; the voxel one is about 1.6x as long
# and twice as tall to the tail tip. The user chose 1.5 (2026-12-13), so it still reads
# at a distance in the trees.
SCALE = 1.5
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/red_squirrel_sheet.jpg", crop=(1110, 70, 1890, 590), nose_px=20, rump_px=552,
                 ground_px=497, nose_z=-0.12, length=0.21, floor_cut=475, bg="rows"),
    # The top panel is at the side's scale; its cast shadow widens the lower edge.
    "top": dict(image="refs/red_squirrel_sheet.jpg", crop=(160, 700, 1020, 970), nose_px=22, rump_px=556,
                mid_px=135, nose_z=-0.12, length=0.21, bg="rows"),
}


COAT = rgb(190, 110, 64)       # rust red
COAT_TOP = rgb(198, 124, 78)   # lighter along the back
COAT_DARK = rgb(156, 80, 46)   # creases, the haunch's shade
CREAM = rgb(224, 204, 174)     # chest, belly
FACE = rgb(198, 126, 78)
MUZZLE = rgb(220, 196, 166)    # the pale muzzle, cheeks and chin
PAW = rgb(160, 90, 58)
CLAW = rgb(56, 38, 30)
TAIL = rgb(192, 114, 66)
TAIL_DARK = rgb(140, 68, 40)   # the plume's shaded underside
EAR_IN = rgb(112, 64, 46)
TUFT = rgb(118, 58, 36)        # the dark ear tufts
NOSE = rgb(72, 46, 36)
LID = rgb(50, 34, 26)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, NOSE, CLAW]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top and front views
    (-0.072, 0.110, 0.072, 0.020, 0.55),  # chest front, under the head
    (-0.062, 0.119, 0.054, 0.030, 0.50),
    (-0.048, 0.122, 0.046, 0.035, 0.50),  # the shoulder
    (-0.030, 0.118, 0.043, 0.035, 0.55),
    (-0.008, 0.116, 0.041, 0.034, 0.60),
    (0.015, 0.119, 0.040, 0.037, 0.62),
    (0.036, 0.119, 0.040, 0.043, 0.64),   # the haunch, full
    (0.055, 0.112, 0.042, 0.045, 0.66),
    (0.071, 0.100, 0.046, 0.042, 0.64),
    (0.083, 0.085, 0.051, 0.033, 0.62),
    (0.091, 0.068, 0.057, 0.018, 0.60),
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.14 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.10, 0.12, y))
    # the cream chest, broad in front, and a narrow strip along the belly
    under = smooth(0.050, 0.044, y) * smooth(0.022, 0.012, abs(x))
    chest = smooth(-0.045, -0.065, z) * smooth(0.100, 0.085, y) * smooth(0.024, 0.014, abs(x))
    col = mix(col, CREAM, max(under, chest))
    crease = smooth(0.006, 0.0, abs(z - 0.030)) * smooth(0.06, 0.08, y) * smooth(0.11, 0.09, y)
    shade = smooth(0.04, 0.08, z) * smooth(0.09, 0.06, y) * smooth(0.02, 0.04, abs(x))
    return mix(col, COAT_DARK, max(0.3 * crease, 0.5 * shade))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.092, -0.078), end=(0, 0.062, 0.095), jitter=0.0005 if level == 0 else 0.0004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the shoulders up into the back of the head
    (-0.040, 0.118, 0.060, 0.030),
    (-0.050, 0.123, 0.068, 0.028),
    (-0.058, 0.126, 0.076, 0.025),
    (-0.064, 0.127, 0.082, 0.022),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        return mix(CREAM, COAT, smooth(0.090, 0.105, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.106, -0.068), jitter=0.0006 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.106, -0.060])


HEAD_NOSE = np.array([0.0, 0.095, -0.121])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.96 * a), (brow * w, 0.72 * a), (w, 0.18 * a), (0.99 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A round skull, full cheeks, a short blunt muzzle
    (-0.10, (0.022, 0.020, 0.030, 0.92, 0.98)),  # carries the skull back to the poll over the neck
    (0.05, (0.025, 0.027, 0.031, 0.92, 1.00)),
    (0.25, (0.026, 0.030, 0.027, 0.92, 1.02)),
    (0.42, (0.026, 0.029, 0.023, 0.94, 1.02)),  # the cheeks and eyes, widest (the front panel's width)
    (0.58, (0.022, 0.027, 0.021, 0.94, 1.00)),
    (0.73, (0.018, 0.022, 0.016, 0.94, 0.96)),
    (0.86, (0.013, 0.015, 0.011, 0.92, 0.92)),
    (0.96, (0.008, 0.009, 0.006, 0.90, 0.90)),
]


EYE_S = 0.44


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:
            return NOSE if side_j <= 1 else MUZZLE
        s = ss[max(i, 0)]
        low = (4 <= side_j) if level == 0 else (3 <= side_j)
        if low:
            # cream cheeks and chin from under the eye forward
            return mix(FACE, MUZZLE, smooth(0.30, 0.60, s) if side_j < half - 1 else 1.0)
        if s >= 0.78 and side_j >= 2:
            return MUZZLE  # the pale muzzle reaches up the sides of the nose
        top = side_j <= 1
        return mix(COAT_TOP, FACE, smooth(0.10, 0.50, s)) if top else FACE

    skin(m, rings, col, start=head_at(-0.22), end=head_at(1.0) + fr[-1][2] * 0.0008, jitter=0.0003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: big and dark, high on the side of the head, looking out more
    # than forward (it is prey), with a forward share so they show head-on.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[3][1]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.45 + v * 0.10)
        c0 = head_at(EYE_S) + v * (0.30 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.2, -u * side)  # seated from straight out, then turned
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.20 * max(0.0, x)  # an almond a little pointed toward the nose
            ring.append((x * 0.0078, y * 0.0064 - 0.0007 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0003, sink=0.0004, depth=0.0008)
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.0014)
    return t, u, v


# Tall ears at the back of the skull, pointing up and a little out and back,
# each ending in a dark tuft (the sheet's tips)
EAR_BASE = np.array([0.015, 0.128, -0.070])
EAR_TIP = np.array([0.027, 0.165, -0.063])


def ear(m, level, side):
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))  # the hollow opens forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # s along the ear, half-width, thickness: sunk in the skull, broad, then the tuft narrowing to a point
    rows = [(-0.34, 0.005, 0.003), (0.05, 0.012, 0.004), (0.40, 0.012, 0.004), (0.68, 0.007, 0.0032),
            (0.86, 0.0035, 0.0025)]
    if level:
        rows = [rows[0], rows[2], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c - face * th * 0.2, c - across * w + face * th * 0.45,
                               c - across * 0.6 * w - face * th, c + across * 0.6 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if f > 0.62:
            return TUFT
        return EAR_IN if j == 1 and 0.0 < f < 0.6 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.08)


# ------------------------------------------------------------------ legs
# From the side view: x, z, y, lateral half-width, front reach, back reach.
# The near legs; the far fore stands a little back and the far hind forward.


FORE = [
    (0.022, -0.044, 0.092, 0.013, 0.017, 0.017),  # inside the shoulder
    (0.025, -0.040, 0.060, 0.010, 0.012, 0.012),  # elbow
    (0.023, -0.043, 0.034, 0.008, 0.008, 0.009),  # forearm
    (0.021, -0.046, 0.015, 0.007, 0.007, 0.007),  # wrist
    (0.020, -0.054, 0.005, 0.008, 0.019, 0.008),  # paw, the long toes in front
    (0.020, -0.055, 0.0, 0.008, 0.020, 0.008),    # sole: toes at z -0.075
]


HIND = [
    (0.030, 0.050, 0.090, 0.015, 0.026, 0.026),  # the haunch mass, inside the body's outline
    (0.034, 0.056, 0.062, 0.017, 0.030, 0.028),  # thigh, the folded haunch
    (0.037, 0.066, 0.034, 0.012, 0.020, 0.018),  # the fold of the shank
    (0.038, 0.072, 0.015, 0.009, 0.012, 0.010),  # above the heel
    (0.038, 0.062, 0.005, 0.010, 0.025, 0.021),  # foot
    (0.038, 0.062, 0.0, 0.010, 0.026, 0.021),    # sole: heel at z 0.083, toes at 0.036
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (0, 1, 3, 4, 5)]
    stride, top = ((0.0, 1.0) if side < 0 else (0.010, 0.08)) if fore else ((0.0, 1.0) if side < 0 else (-0.025, 0.09))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            # the claws: dark facets on the front of the paw
            return CLAW if c[2] < path[-1][2] - 0.7 * rows[-1][4] else PAW
        return mix(PAW, body_colour(np.array([c[0], max(c[1], 0.06), c[2]])), smooth(0.02, 0.05, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.002, end="flat", jitter=0.0, seed=3 + side + (0 if fore else 4),
         organic=0.8 * ORGANIC)


# The plume, from inside the rump straight up behind the back, over at the
# top and hanging back down at the tip: centre, half-depth in the side view
# (its width across is a little less).
TAIL_PATH = [
    ((0.0, 0.056, 0.080), 0.010),
    ((0.0, 0.070, 0.100), 0.021),
    ((0.0, 0.097, 0.105), 0.027),
    ((0.0, 0.125, 0.102), 0.027),
    ((0.0, 0.152, 0.106), 0.026),
    ((0.0, 0.168, 0.121), 0.025),
    ((0.0, 0.168, 0.141), 0.024),
    ((0.0, 0.153, 0.156), 0.020),
    ((0.0, 0.134, 0.162), 0.013),
    ((0.0, 0.122, 0.162), 0.006),
]


def tail(m, level):
    rows = TAIL_PATH if level == 0 else [TAIL_PATH[i] for i in (0, 2, 4, 6, 8, 9)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = []
    for r, (p, (t, u, v), (_, w)) in enumerate(zip(path, fr, rows)):
        pts = poly(sides, w * 1.0, w, math.pi / 2)
        if level == 0 and 1 <= r < len(rows) - 1:
            # shaggy: points pushed alternately out and in, as the painting's locks
            pts = [(x * (1.0 + 0.10 * (-1) ** (q + r)), y * (1.0 + 0.10 * (-1) ** (q + r))) for q, (x, y) in enumerate(pts)]
        rings.append(place(p, u, v, pts))

    def col(c, i, j):
        # the shaded inside of the curl and the lower stem run darker
        inner = smooth(0.0, -0.010, (c - path[min(max(i, 0), len(path) - 1)]) @ fr[min(max(i, 0), len(fr) - 1)][2])
        return mix(TAIL, TAIL_DARK, 0.55 * inner + 0.25 * smooth(0.12, 0.08, c[1]))

    end = path[-1] + (path[-1] - path[-2]) * 0.6
    skin(m, rings, col, start="flat", end=tuple(end), jitter=0.0006 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head and ears about the top of the neck, the neck by a share
    growing with height."""
    pivot = np.array([0.0, 0.09, -0.045])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.09, 0.12, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Feeding: no neck bone, so the head pitches alone, about a joint low at the
# back of the head, nose down to the ground ahead of the fore paws.
FEED = {"feed_head": 1.0}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/squirrel.json "rig", plan "hopper",
# which red_squirrel takes through `like`): one bone a leg, ear bones, a tail
# bone, no neck bone. Joints in metres at the traced size (build() applies
# SCALE), and the blend past each.
BONES = [
    ("body", None, (0.0, 0.080, 0.000), 0.0),
    ("head", "body", (0.0, 0.094, -0.046), 0.022),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.006),
    ("ear_r", "head", tuple(EAR_BASE), 0.006),
    ("leg_fl", "body", (-0.024, 0.082, -0.042), 0.014),
    ("leg_fr", "body", (0.024, 0.082, -0.042), 0.014),
    ("leg_hl", "body", (-0.032, 0.082, 0.052), 0.018),
    ("leg_hr", "body", (0.032, 0.082, 0.052), 0.018),
    ("tail", "body", (0.0, 0.070, 0.082), 0.010),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

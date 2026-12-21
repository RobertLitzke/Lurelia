"""Marmot, traced from refs/marmot_sheet.jpeg (the user's four-view sheet).

Started from the prairie dog (prairie_dog.py), whose rig the game's marmot
shares bone for bone (one bone a leg, no neck or ear bones). Traced at 0.55 m
nose to rump: a long heavy body carried low, the belly a hand off the ground,
a big blunt head with a pale muzzle, small round ears, short legs with long
claws, and a bushy tail that droops nearly to the ground with a dark tip.
The user asked for it a little darker than the sheet: every coat colour is the
sheet's at DARKEN.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "marmot"
TITLE = "Marmot"
GAME_CREATURE = "marmot"
HEAD_FOCUS = (0.0, 0.30, -0.22)  # after SCALE
# Traced at a real marmot's size (0.55 m nose to rump).
SCALE = 1.0
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/marmot_sheet.jpeg", crop=(1470, 210, 2560, 790), nose_px=27, rump_px=860,
                 ground_px=566, nose_z=-0.31, length=0.55, bg="sat"),
}


DARKEN = 0.86  # feedback: a bit darker than the sheet
COAT = rgb(190, 142, 94) * DARKEN       # grizzled brown
COAT_TOP = rgb(176, 130, 86) * DARKEN   # the back
COAT_DARK = rgb(140, 100, 66) * DARKEN  # creases
CREAM = rgb(150, 110, 76) * DARKEN      # the darker brown under the belly and down the chest
FACE = rgb(170, 128, 88) * DARKEN
MUZZLE = rgb(222, 204, 176) * DARKEN    # the pale muzzle and chin
PAW = rgb(128, 94, 66) * DARKEN
CLAW = rgb(48, 38, 32)
TAIL_TIP = rgb(64, 48, 38)
EAR_IN = rgb(110, 78, 56)
NOSE = rgb(48, 38, 34)
MOUTH = rgb(86, 62, 48)
LID = rgb(44, 32, 26)
EYE = rgb(14, 11, 9)
ACCENTS = [LID, EYE, NOSE, CLAW, TAIL_TIP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the front panel
    (-0.175, 0.300, 0.190, 0.055, 0.55),  # chest front, under the head
    (-0.150, 0.350, 0.150, 0.080, 0.50),
    (-0.110, 0.355, 0.115, 0.092, 0.50),  # the shoulder
    (-0.060, 0.335, 0.090, 0.098, 0.55),
    (0.000, 0.322, 0.078, 0.102, 0.60),
    (0.060, 0.330, 0.075, 0.108, 0.62),
    (0.120, 0.326, 0.080, 0.110, 0.64),   # the haunch, full
    (0.170, 0.310, 0.088, 0.104, 0.64),
    (0.205, 0.285, 0.098, 0.090, 0.62),
    (0.230, 0.250, 0.110, 0.064, 0.60),
    (0.245, 0.210, 0.125, 0.032, 0.60),
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.14 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.27, 0.33, y))
    # the darker brown under the belly and down the chest
    under = smooth(0.17, 0.11, y)
    chest = smooth(-0.11, -0.16, z) * smooth(0.28, 0.22, y)
    col = mix(col, CREAM, max(under, chest))
    crease = smooth(0.02, 0.0, abs(z - 0.08)) * smooth(0.15, 0.20, y) * smooth(0.30, 0.25, y)
    return mix(col, COAT_DARK, 0.3 * crease)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.25, -0.185), end=(0, 0.17, 0.252), jitter=0.0015 if level == 0 else 0.001,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the shoulders up into the back of the head
    (-0.100, 0.345, 0.150, 0.085),
    (-0.130, 0.355, 0.170, 0.082),
    (-0.155, 0.360, 0.200, 0.075),
    (-0.170, 0.360, 0.225, 0.068),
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
        return mix(CREAM, COAT, smooth(0.24, 0.29, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.31, -0.18), jitter=0.002 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.300, -0.140])


HEAD_NOSE = np.array([0.0, 0.285, -0.305])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.96 * a), (brow * w, 0.72 * a), (w, 0.18 * a), (0.99 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw: a broad flat-topped skull, full cheeks, a blunt muzzle
    (0.00, (0.070, 0.062, 0.085, 0.92, 0.98)),
    (0.18, (0.080, 0.072, 0.085, 0.92, 1.02)),
    (0.36, (0.080, 0.066, 0.078, 0.92, 1.04)),  # the cheeks, widest
    (0.55, (0.068, 0.056, 0.068, 0.94, 1.00)),
    (0.72, (0.056, 0.047, 0.058, 0.94, 0.96)),
    (0.86, (0.044, 0.034, 0.046, 0.92, 0.92)),
    (0.96, (0.030, 0.024, 0.034, 0.90, 0.90)),
]


EYE_S = 0.55


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5, 6)]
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
            return mix(FACE, MUZZLE, smooth(0.40, 0.70, s) if side_j < half - 1 else 1.0)
        if s >= 0.80 and side_j >= 2:
            return MUZZLE  # the pale muzzle reaches up the sides of the nose
        top = side_j <= 1
        return mix(COAT_TOP, FACE, smooth(0.10, 0.50, s)) if top else FACE

    skin(m, rings, col, start=head_at(-0.12), end=head_at(1.0) + fr[-1][2] * 0.002, jitter=0.0012 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: big and dark, high on the side of the head, looking out more
    # than forward (it is prey), with a forward share so they show head-on.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[3][1]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.40 + v * 0.10)
        c0 = head_at(EYE_S) + v * (0.50 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)  # seated from straight out, then turned
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)  # an almond a little pointed toward the nose
            ring.append((x * 0.0150, y * 0.0110 - 0.0016 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0007, sink=0.0010, depth=0.0020)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.0030)
    return t, u, v


# Small round ears set flat against the back of the skull, opening out and forward
EAR_BASE = np.array([0.052, 0.358, -0.150])
EAR_TIP = np.array([0.070, 0.375, -0.146])


def ear(m, level, side):
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.7 * side, 0.0, -1.0]))  # the hollow opens out and forward
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.45, 0.009, 0.007), (0.10, 0.016, 0.007), (0.55, 0.016, 0.007), (0.95, 0.007, 0.005)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c - face * th * 0.2, c - across * w + face * th * 0.45,
                               c - across * 0.6 * w - face * th, c + across * 0.6 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j == 1 and 0.0 < f < 0.9 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.05)


# ------------------------------------------------------------------ legs
# From the side view: x, z, y, lateral half-width, front reach, back reach.
# The near legs; the far fore stands a little back and the far hind forward.


FORE = [  # the prairie dog's at the marmot's size, from the side columns
    (0.055, -0.135, 0.225, 0.036, 0.045, 0.045),  # inside the shoulder
    (0.068, -0.137, 0.150, 0.032, 0.038, 0.036),  # elbow
    (0.066, -0.130, 0.080, 0.025, 0.025, 0.026),  # forearm
    (0.062, -0.127, 0.032, 0.022, 0.022, 0.022),  # wrist
    (0.060, -0.133, 0.012, 0.026, 0.048, 0.022),  # paw, the long claws in front
    (0.060, -0.137, 0.0, 0.026, 0.052, 0.022),    # sole
]


HIND = [
    (0.055, 0.130, 0.220, 0.040, 0.066, 0.066),  # the haunch mass, inside the body's outline
    (0.074, 0.140, 0.160, 0.046, 0.066, 0.062),  # thigh
    (0.080, 0.158, 0.105, 0.034, 0.040, 0.040),  # knee, shank
    (0.082, 0.195, 0.052, 0.026, 0.026, 0.029),  # above the heel
    (0.082, 0.198, 0.018, 0.029, 0.058, 0.026),  # foot
    (0.082, 0.198, 0.0, 0.029, 0.064, 0.026),    # sole: heel at z 0.224, toes at 0.134
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (0, 1, 3, 4, 5)]
    stride, top = ((0.0, 1.0) if side < 0 else (0.02, 0.21)) if fore else ((0.0, 1.0) if side < 0 else (-0.07, 0.24))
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
            return CLAW if c[2] < path[-1][2] - 0.6 * rows[-1][4] else PAW
        return mix(PAW, body_colour(np.array([c[0], max(c[1], 0.16), c[2]])), smooth(0.07, 0.16, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.005, end="flat", jitter=0.0, seed=3 + side + (0 if fore else 4),
         organic=0.8 * ORGANIC)


TAIL = [  # bushy: from inside the rump, back and down nearly to the ground, to the dark tip
    ((0.0, 0.230, 0.210), 0.026),
    ((0.0, 0.200, 0.250), 0.036),
    ((0.0, 0.150, 0.280), 0.040),
    ((0.0, 0.105, 0.310), 0.038),
    ((0.0, 0.082, 0.340), 0.032),
    ((0.0, 0.074, 0.362), 0.024),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 5
    rings = [place(p, u, v, poly(sides, w * 1.1, w * 0.85, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(COAT_TOP, TAIL_TIP, smooth(0.315, 0.345, c[2]))

    skin(m, rings, col, start="flat", end=(0.0, 0.070, 0.382), jitter=0.0015 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head and ears about the top of the neck, the neck by a share
    growing with height."""
    pivot = np.array([0.0, 0.27, -0.09])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.27, 0.35, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Grazing: no neck bone, so the head pitches alone, and the crouch does
# nothing on one-bone legs. The head drops 1.0 rad, nose down to the grass
# ahead of the fore paws (the rabbit's 0.7 barely lowered it).
FEED = {"feed_head": 1.0}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/marmot.json "rig", plan
# "quadruped"): one bone a leg, no neck or ear bones. The body joint sits at
# the hips, where `sit_up` tips the body up onto the haunches. Joints in
# metres at the traced size (build() applies SCALE), and the blend past each.
BONES = [
    ("body", None, (0.0, 0.126, 0.198), 0.0),
    ("head", "body", (0.0, 0.310, -0.130), 0.036),
    ("leg_fl", "body", (-0.058, 0.205, -0.135), 0.036),
    ("leg_fr", "body", (0.058, 0.205, -0.135), 0.036),
    ("leg_hl", "body", (-0.072, 0.170, 0.150), 0.045),
    ("leg_hr", "body", (0.072, 0.170, 0.150), 0.045),
    ("tail", "body", (0.0, 0.210, 0.218), 0.018),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "head", ear, (-1,)), ("ear_r", "head", ear, (1,))]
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

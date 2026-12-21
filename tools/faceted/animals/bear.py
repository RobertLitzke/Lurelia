"""Brown bear, traced from refs/bear_sheet.jpg (the user's four-view sheet).

Built like the rabbit and coyote: body rings, neck slices, head rows, traced
leg tables, organic facets. A bear: a shoulder hump, a broad skull with a
stop before a long tan muzzle, small round ears set wide, thick shaggy legs
on plantigrade paws with pale claws painted on, a shaggy fringe under the
belly, a stub of a tail.

The user's sheet is a brown bear; the game's `bear` is a black bear (near-black
coat, tan muzzle), and the user had the mesh recoloured to it. `SPECS` paints the
spectacled bear's cream markings (spectacled_bear.py). Its rig splits the body at
a `hips` bone, which the body skin blends into.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bear"
TITLE = "Bear"
GAME_CREATURE = "bear"
HEAD_FOCUS = (0.0, 0.80, -0.88)  # after SCALE
# Traced at a big brown bear's size (1.91 m nose to rump, 1.21 m at the
# hump). The user wants mesh animals the voxel creature's size: the voxel bear is
# 1.65 m long and 1.0 m tall, so 0.87.
SCALE = 0.87
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/bear_sheet.jpg", crop=(1060, 120, 1770, 590), nose_px=22, rump_px=680,
                 ground_px=440, nose_z=-1.18, length=1.9, floor_cut=430),
    "top": dict(image="refs/bear_sheet.jpg", crop=(140, 740, 860, 990), nose_px=20, rump_px=680,
                mid_px=105, nose_z=-1.18, length=1.91, bg="rows"),
}


# A black bear (library/creatures/bear.json: bear 36,28,24, muzzle 210,180,140).
# Kept a little off true black, with a sheen over the back, so the facets
# still read in game light.
COAT = rgb(54, 44, 38)         # the black sides
COAT_LIGHT = rgb(88, 72, 62)   # the sheen over the back and shoulders
HUMP = rgb(38, 30, 26)
DARK = rgb(28, 22, 20)         # legs and the shaggy fringe
BELLY = rgb(34, 27, 24)
FACE = rgb(56, 45, 39)
MUZZLE = rgb(196, 164, 124)    # the tan muzzle
EAR_IN = rgb(24, 19, 17)
PAW = rgb(30, 24, 21)
CLAW = rgb(160, 150, 134)
SPECS = None                   # cream for the spectacled bear's markings; None on the black bear
NOSE = rgb(38, 32, 30)
LID = rgb(34, 24, 20)
EYE = rgb(12, 9, 8)
ACCENTS = [NOSE, LID, EYE, CLAW]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top view
    (-0.62, 0.86, 0.50, 0.20, 0.55),  # chest front: low on top, the neck skin makes the front of the hump
    (-0.52, 1.04, 0.42, 0.26, 0.55),  # (a full-height front stood up as a stub when the neck dropped to feed)
    (-0.42, 1.21, 0.40, 0.29, 0.55),  # the hump
    (-0.30, 1.20, 0.39, 0.30, 0.58),
    (-0.18, 1.15, 0.39, 0.28, 0.60),  # behind the shoulder
    (-0.05, 1.12, 0.38, 0.27, 0.64),
    (0.08, 1.12, 0.37, 0.28, 0.66),
    (0.20, 1.14, 0.38, 0.27, 0.66),
    (0.32, 1.12, 0.40, 0.28, 0.64),   # the haunch
    (0.44, 1.08, 0.44, 0.28, 0.62),
    (0.55, 0.99, 0.48, 0.26, 0.60),
    (0.64, 0.91, 0.54, 0.21, 0.60),
    (0.71, 0.82, 0.62, 0.12, 0.60),
]


def section(top, bot, w, keel, level):
    """A broad round back, full sides, a deep shaggy belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.58 * w, top - 0.04 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.46 * d),
                (0.94 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.84 * w, top - 0.12 * d), (w, top - 0.46 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(BELLY, COAT, smooth(0.45, 0.62, y))
    col = mix(col, COAT_LIGHT, 0.55 * smooth(0.98, 1.12, y))
    col = mix(col, HUMP, 0.6 * smooth(1.10, 1.18, y) * smooth(-0.20, -0.32, z))  # the dark hump
    col = mix(col, DARK, 0.5 * smooth(0.50, 0.42, y))  # the fringe
    if SPECS is not None:
        # the cream bib down the throat onto the chest, ragged at its edges
        bib = smooth(-0.50, -0.60, z) * smooth(0.95, 0.85, y) * smooth(0.12, 0.06, abs(c[0]))
        col = mix(col, SPECS, bib * (0.75 + 0.25 * hash3(c * 11.0)))
    return col


WIDE = 1.1  # the front panel's shaggy flanks stand out past the top view's outline


def body(m, level):
    rows = [(z, t, b, w * WIDE, k) for z, t, b, w, k in BODY]
    rows = rows if level == 0 else [rows[i] for i in (0, 2, 4, 6, 8, 10, 12)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # the shaggy fringe: the lower side points in and out, ring by ring
            half = [(x * (1 + 0.06 * (1 if (i + q) % 2 else -1)), y) if q >= len(half) - 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 0.80, -0.64), end=(0, 0.72, 0.74), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width
    (-0.40, 1.19, 0.58, 0.22),
    (-0.50, 1.17, 0.56, 0.23),
    (-0.60, 1.15, 0.60, 0.21),
    (-0.68, 1.11, 0.64, 0.19),
    (-0.77, 1.06, 0.68, 0.165),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.82), (w, a * 0.10), (w * 0.94, -b * 0.45), (w * 0.58, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 1, 3, 4)]
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:  # a shaggy ruff (0.07 spiked along the crest when the neck dropped to feed)
            half = [(x * (1 + 0.035 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    def col(c, *_):
        col = mix(DARK, COAT, smooth(0.70, 0.85, c[1]))
        if SPECS is not None:  # the cream throat, from the jaw down to the bib
            col = mix(col, SPECS, smooth(0.80, 0.72, c[1]) * smooth(0.12, 0.05, abs(c[0])))
        return mix(col, COAT_LIGHT, 0.45 * smooth(1.02, 1.12, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.89, -0.80), jitter=0.008 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.91, -0.74])


HEAD_NOSE = np.array([0.0, 0.84, -1.18])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, top=0.80, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin.
    `top` is how far out the flat top runs: under 0.5 tents the muzzle's bridge."""
    pts = [(0, a), (top * w, 0.97 * a), (brow * w, 0.74 * a), (w, 0.18 * a), (0.98 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw, flat top. A broad skull, a stop, a long muzzle
    (0.02, (0.160, 0.160, 0.200, 0.90, 1.00, 0.75)),
    (0.18, (0.180, 0.200, 0.215, 0.92, 1.04, 0.75)),   # the cheeks
    (0.33, (0.178, 0.212, 0.190, 0.94, 1.02, 0.75)),
    (0.45, (0.158, 0.218, 0.160, 0.98, 0.96, 0.70)),   # the brow over the eyes
    (0.56, (0.122, 0.190, 0.140, 0.96, 0.92, 0.55)),   # the stop
    (0.66, (0.098, 0.160, 0.135, 0.92, 0.92, 0.42)),
    (0.78, (0.086, 0.100, 0.125, 0.92, 0.92, 0.40)),   # the muzzle
    (0.90, (0.072, 0.058, 0.090, 0.92, 0.90, 0.45)),
    (0.97, (0.052, 0.040, 0.052, 0.92, 0.90, 0.50)),
]


EYE_S = 0.53


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 7, 8)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h[:5], top=h[5], level=level)))
             for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2
    lip = 6 if level == 0 else 4

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:
            return NOSE if side_j <= 3 else MUZZLE
        s = ss[max(i, 0)]
        if s >= 0.90 and side_j <= 2:
            return NOSE  # the nose pad over the top of the muzzle's end
        base = mix(FACE, MUZZLE, smooth(0.58, 0.72, s))
        if s < 0.6:
            base = mix(base, COAT_LIGHT, 0.3 * (side_j <= 1))
        if s >= 0.70 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.6)  # the mouth line
        if SPECS is not None:
            # the spectacled bear's mask: a cream muzzle, cream arcs over and
            # round each eye running down the cheeks to the throat
            f = side_j if level == 0 else (0, 2, 3, 4, 6, 7, 8)[side_j]
            # (the eye sits on the dark band f == 2: cream above it on the
            # brow and below it on the cheek makes the spectacle)
            ring = 0.42 <= s <= 0.62 and f in (1, 3)
            line = 0.36 <= s <= 0.47 and f in (4, 5)
            if s >= 0.66 or ring or line or (f >= 6 and s >= 0.25):
                return mix(SPECS, MUZZLE, 0.3 * smooth(0.7, 0.9, s))
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: small and dark, set forward on the face at the stop
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = 0.20
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.70 - t * 0.60 + v * 0.10)  # a predator's eyes, well forward
        c0 = head_at(EYE_S) + v * (0.42 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.024, y * 0.021 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.005)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.008)
    return t, u, v


EAR_BASE = np.array([0.135, 1.065, -0.80])
EAR_TIP = np.array([0.185, 1.195, -0.81])


def ear(m, level, side):
    """A small round ear, cupped forward, set wide on the back of the skull."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.60 * side, 0.0, -1.0]))  # forward and out: round from the side too
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root sunk in the skull, a round cup, a round top
    rows = [(-0.40, 0.035, 0.030), (0.0, 0.060, 0.035), (0.35, 0.070, 0.032), (0.68, 0.060, 0.027), (0.92, 0.032, 0.018)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15, c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th, c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.0 < f < 0.85:
            return EAR_IN
        return mix(FACE, COAT_LIGHT, 0.3 * smooth(0.5, 1.0, f))

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0, organic=0.0)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).


FORE = [
    (0.17, -0.44, 1.00, 0.08, 0.12, 0.12),   # top of the shoulder blade, inside the hump
    (0.21, -0.46, 0.80, 0.12, 0.17, 0.16),   # the shoulder mass
    (0.22, -0.45, 0.58, 0.115, 0.15, 0.15),  # upper arm to the elbow
    (0.21, -0.44, 0.40, 0.10, 0.14, 0.13),   # the forearm, shaggy behind
    (0.20, -0.45, 0.24, 0.088, 0.12, 0.11),
    (0.19, -0.47, 0.12, 0.080, 0.10, 0.09),  # wrist
    (0.19, -0.51, 0.05, 0.090, 0.15, 0.09),  # paw
    (0.19, -0.52, 0.0, 0.090, 0.17, 0.09),   # sole
]


HIND = [
    (0.17, 0.40, 1.00, 0.09, 0.14, 0.14),    # hip
    (0.19, 0.42, 0.80, 0.11, 0.20, 0.15),    # the haunch, inside the rump's outline
    (0.21, 0.47, 0.58, 0.115, 0.17, 0.15),   # thigh
    (0.21, 0.55, 0.40, 0.10, 0.13, 0.12),    # stifle and gaskin
    (0.20, 0.58, 0.24, 0.088, 0.11, 0.10),
    (0.19, 0.58, 0.12, 0.080, 0.10, 0.09),   # ankle
    (0.19, 0.55, 0.05, 0.090, 0.15, 0.10),   # the long hind foot
    (0.19, 0.54, 0.0, 0.090, 0.17, 0.10),
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 2, 3, 5, 6, 7)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand as painted: the fore back, the hind forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.16, 0.85)) if fore else ((0.0, 1.0) if side < 0 else (-0.28, 0.85))
    if rest:
        stride = 0.0
    path = [np.array([(x + 0.015) * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 7 if level == 0 else 5
    rings = []
    for i, (p, (t, u, v), (x, z, y, w, f, b)) in enumerate(zip(path, path_frames(path, flip_up=False), rows)):
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides
            ca, sa = math.cos(ang), math.sin(ang)
            reach = b if sa > 0 else f
            shag = 1.0 + (0.08 * (1 if (i + q) % 2 else -1) if level == 0 and 2 <= i <= 4 else 0.0)  # shaggy
            pts.append((w * ca * shag, reach * sa * shag))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            # pale claws along the front of the paw (painted, not modelled)
            front = (c[2] - path[-1][2]) < -0.12
            return mix(PAW, CLAW, 0.6) if front and c[1] < 0.03 else PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.55), c[2]]))
        return mix(DARK, body_c, smooth(0.50, 0.85, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # a stub at the back of the rump
    ((0.0, 0.80, 0.66), 0.035),
    ((0.0, 0.79, 0.715), 0.038),
    ((0.0, 0.765, 0.75), 0.026),
]


def tail(m, level):
    path = [np.array(p) for p, _ in TAIL]
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, w * 1.1, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, TAIL)]
    skin(m, rings, lambda *_: mix(COAT, DARK, 0.3), start="flat", end=(0.0, 0.74, 0.77), seed=7)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.90, -0.50])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.55, -0.75, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Feeding as the coyote does: the neck joint low at the withers swings
# the head down ahead of the chest, the head lifts a little on the neck and
# the legs bend. With the joint high in the hump the head tucked under the
# chest, and a big head lift to undo it looked awkward.
FEED = {"feed_head": -0.45, "feed_crouch": 0.05}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bear.json): bone, parent, joint in metres
# at the traced size (build() applies SCALE), blend. The body skin splits at
# `hips`; the lower leg bones start at the elbow and the knee, where a bear's
# legs fold when it sits and lies.
BONES = [
    ("body", None, (0.0, 0.80, -0.05), 0.0),
    ("hips", "body", (0.0, 0.85, 0.25), 0.25),
    ("neck", "body", (0.0, 0.72, -0.46), 0.30),  # low at the withers, as the coyote's: the head swings down ahead of the chest
    ("head", "neck", (0.0, 0.90, -0.74), 0.09),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("ear_r", "head", tuple(EAR_BASE), 0.04),
    ("leg_fl", "body", (-0.20, 0.86, -0.45), 0.18),
    ("leg_fl_low", "leg_fl", (-0.215, 0.50, -0.445), 0.10),
    ("leg_fr", "body", (0.20, 0.86, -0.45), 0.18),
    ("leg_fr_low", "leg_fr", (0.215, 0.50, -0.445), 0.10),
    ("leg_hl", "body", (-0.20, 0.86, 0.42), 0.18),
    ("leg_hl_low", "leg_hl", (-0.215, 0.48, 0.52), 0.10),
    ("leg_hr", "body", (0.20, 0.86, 0.42), 0.18),
    ("leg_hr_low", "leg_hr", (0.215, 0.48, 0.52), 0.10),
    ("tail", "hips", (0.0, 0.80, 0.68), 0.03),
]


def build(level=0, head_turn=20.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body+hips", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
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

"""Polar bear, traced from refs/polar_bear_sheet.jpg (the user's four-view sheet).

Started as a copy of cave_bear.py (bear.py's parts, tags and rig, with its
`hips` bone), retraced at the voxel polar bear's size: 2.48 m nose to tail
tip, 1.47 m at the shoulder. The sheet's bear is long-necked and long-bodied
with a small, Roman-nosed head, a low shoulder hump, shaggy fringes on the
belly, throat and leg backs, and black nose, eyes and claws. The far fore and
far hind legs both step forward of the near ones, as on the cave bear sheet.

The sheet's coat is near the backdrop's value and no `--bg` cut it, so the
side view uses a hand-cut mask (refs/polar_bear_side_mask.png: the backdrop
fitted round the panel, flood-filled from the border and walled by the
outline strokes, then the floor shadow between the paws cleared), and the
top view the upper half of its own mask mirrored about the midline
(refs/polar_bear_top_mask.png).

The library's polar bear (library/creatures/polar_bear.json) is `like: bear`
at scale 1.5 and takes the bear's rig, so the joints below carry the bear's
bone names.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "polar_bear"
TITLE = "Polar bear"
GAME_CREATURE = "polar_bear"
# Traced at 2.48 m nose to tail tip and 1.47 m at the shoulder: the voxel
# polar bear as compare.py bakes it is 2.48 m long and 1.50 m tall, and the
# sheet's proportions match it, so the trace is already the voxel size.
SCALE = 1.0
HEAD_FOCUS = (0.0, 1.12 * SCALE, -1.28 * SCALE)  # after SCALE
ORGANIC = 1.0
K = 1.47 / 1.257  # this trace against the bear's: the colour bands below are the bear's, in its metres
REFS = {
    "side": dict(image="refs/polar_bear_sheet.jpg", mask="refs/polar_bear_side_mask.png", crop=(1040, 150, 1800, 590),
                 nose_px=29, rump_px=725, ground_px=423, nose_z=-1.54, length=2.48),
    "top": dict(image="refs/polar_bear_sheet.jpg", mask="refs/polar_bear_top_mask.png", crop=(140, 660, 880, 990),
                nose_px=22, rump_px=718, mid_px=202, nose_z=-1.54, length=2.48),
}


# Medians over patches of the sheet's side panel: cream white, the lit back
# near white, the shaded flanks and leg backs a warm grey-cream, the belly and
# far legs in cool blue-grey shade, a greyer muzzle and black nose and claws.
COAT = rgb(216, 205, 180)        # the sides
COAT_LIGHT = rgb(240, 233, 214)  # the lit back and shoulders
HUMP = rgb(232, 224, 203)
DARK = rgb(194, 182, 158)        # legs and the shaggy fringe
BELLY = rgb(182, 186, 186)       # the underside in shade, cool
FACE = rgb(229, 220, 198)
MUZZLE = rgb(204, 199, 185)      # the muzzle, a little grey
EAR_IN = rgb(104, 93, 78)
PAW = rgb(204, 192, 168)
CLAW = rgb(38, 36, 36)           # black claws, painted on the paw's front
NOSE = rgb(32, 30, 31)
LID = rgb(44, 40, 38)
EYE = rgb(12, 10, 10)
ACCENTS = [NOSE, LID, EYE, CLAW]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top view
    (-0.80, 1.16, 0.74, 0.30, 0.55),  # chest front: low on top, the neck skin makes the front of the hump
    (-0.68, 1.28, 0.63, 0.36, 0.55),  # (a full-height front stood up as a stub on the bear when it fed)
    (-0.56, 1.40, 0.57, 0.40, 0.55),  # the low hump's front: the neck skin stands over it
    (-0.42, 1.45, 0.54, 0.42, 0.58),
    (-0.27, 1.42, 0.52, 0.43, 0.60),  # behind the shoulder
    (-0.12, 1.37, 0.50, 0.44, 0.64),
    (0.03, 1.38, 0.48, 0.44, 0.66),
    (0.18, 1.40, 0.47, 0.42, 0.66),   # the flank hollow before the haunch
    (0.36, 1.40, 0.49, 0.46, 0.64),   # the haunch: the body fills it
    (0.52, 1.38, 0.53, 0.46, 0.62),
    (0.66, 1.31, 0.59, 0.41, 0.60),
    (0.79, 1.20, 0.67, 0.31, 0.60),
    (0.89, 1.06, 0.81, 0.16, 0.60),
]


def section(top, bot, w, keel, level):
    """A broad round back, full sides, a deep shaggy belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.58 * w, top - 0.04 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.46 * d),
                (0.94 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.84 * w, top - 0.12 * d), (w, top - 0.46 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1] / K, c[2] / K
    col = mix(BELLY, COAT, smooth(0.45, 0.62, y))
    col = mix(col, COAT_LIGHT, 0.55 * smooth(0.98, 1.12, y))
    col = mix(col, HUMP, 0.5 * smooth(1.12, 1.20, y) * smooth(-0.20, -0.32, z))  # the darker hump
    col = mix(col, DARK, 0.5 * smooth(0.50, 0.42, y))  # the fringe
    return col


WIDE = 1.0  # the top view's outline already takes in the shaggy flanks (the front panel's, wider still, is drawn close up)
# The skin's own shag (ring points pushed in and out), halved now that hair
# cards carry the shagginess (it was 0.06 on the belly, 0.035 on the neck, 0.08
# on the legs). Near level only, as before.
SHAG_BODY, SHAG_NECK, SHAG_LEG = 0.03, 0.02, 0.04


def body(m, level):
    rows = [(z, t, b, w * WIDE, k) for z, t, b, w, k in BODY]
    rows = rows if level == 0 else [rows[i] for i in (0, 2, 4, 6, 8, 10, 12)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # the shaggy fringe: the lower side points in and out, ring by ring
            half = [(x * (1 + SHAG_BODY * (1 if (i + q) % 2 else -1)), y) if q >= len(half) - 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 0.88, -0.80), end=(0, 0.89, 0.92), jitter=0.010 if level == 0 else 0.006,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: a long neck, the crest rising evenly into the withers
    (-0.52, 1.44, 0.68, 0.36),
    (-0.66, 1.41, 0.67, 0.35),
    (-0.80, 1.38, 0.74, 0.31),
    (-0.92, 1.33, 0.81, 0.26),
    (-1.02, 1.25, 0.91, 0.18),  # into the head, smaller than its back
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
        if level == 0 and i > 0:  # a shaggy ruff (0.07 spiked along the bear's crest when the neck dropped to feed)
            half = [(x * (1 + SHAG_NECK * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    def col(c, *_):
        y = c[1] / K
        col = mix(DARK, COAT, smooth(0.70, 0.85, y))
        return mix(col, COAT_LIGHT, 0.45 * smooth(1.02, 1.12, y))

    skin(m, rings, col, start="flat", end=(0, 1.08, -1.06), jitter=0.010 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.11, -0.99])


HEAD_NOSE = np.array([0.0, 1.02, -1.54])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, top=0.80, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin.
    `top` is how far out the flat top runs: under 0.5 tents the muzzle's bridge."""
    pts = [(0, a), (top * w, 0.97 * a), (brow * w, 0.74 * a), (w, 0.18 * a), (0.98 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw, flat top. A small skull, no stop, a long Roman nose
    (0.02, (0.178, 0.190, 0.215, 0.90, 1.00, 0.72)),
    (0.18, (0.190, 0.196, 0.180, 0.92, 1.02, 0.72)),   # the cheeks
    (0.33, (0.184, 0.188, 0.162, 0.94, 0.98, 0.70)),
    (0.45, (0.164, 0.172, 0.155, 0.96, 0.94, 0.64)),   # the brow over the eyes
    (0.56, (0.140, 0.145, 0.158, 0.95, 0.92, 0.52)),   # no stop: the bridge runs straight on
    (0.66, (0.126, 0.120, 0.152, 0.93, 0.92, 0.42)),
    (0.78, (0.104, 0.088, 0.138, 0.92, 0.92, 0.40)),   # the muzzle, deep to the chin
    (0.90, (0.084, 0.058, 0.100, 0.92, 0.90, 0.45)),
    (0.97, (0.064, 0.040, 0.056, 0.92, 0.90, 0.50)),
]


EYE_S = 0.545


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
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.005 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: small and dark, set forward on the face at the stop (a six-point almond)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = 0.215  # the sheet's eye sits 0.09 m above the head's axis
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.70 - t * 0.60 + v * 0.10)  # a predator's eyes, well forward
        c0 = head_at(EYE_S) + v * (0.42 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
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
            ring.append((x * 0.024, y * 0.020 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.005, sink=0.004, depth=0.006)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.010)
    return t, u, v


EAR_BASE = np.array([0.165, 1.26, -1.03])
EAR_TIP = np.array([0.245, 1.37, -1.05])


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
    e, d = 0.95, 1.0  # the sheet's ears are small and round
    rows = [(-0.40, 0.035 * e, 0.030 * d), (0.0, 0.062 * e, 0.035 * d), (0.35, 0.070 * e, 0.032 * d),
            (0.68, 0.062 * e, 0.027 * d), (0.92, 0.038 * e, 0.018 * d)]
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
    (0.24, -0.52, 1.20, 0.11, 0.15, 0.15),    # top of the shoulder blade, inside the hump and behind the neck joint
    (0.30, -0.52, 1.00, 0.16, 0.21, 0.21),    # the shoulder mass
    (0.32, -0.44, 0.74, 0.155, 0.19, 0.21),   # upper arm to the elbow, shaggy behind
    (0.325, -0.38, 0.50, 0.145, 0.18, 0.19),  # the forearm
    (0.325, -0.40, 0.30, 0.14, 0.17, 0.17),
    (0.32, -0.44, 0.16, 0.13, 0.14, 0.13),    # wrist
    (0.315, -0.52, 0.06, 0.155, 0.19, 0.17),  # paw
    (0.315, -0.52, 0.0, 0.155, 0.17, 0.16),   # sole
]


HIND = [
    (0.22, 0.45, 1.16, 0.11, 0.17, 0.17),    # hip, inside the rump
    (0.28, 0.50, 1.00, 0.15, 0.26, 0.20),    # the haunch, inside the rump's outline
    (0.30, 0.56, 0.74, 0.16, 0.24, 0.22),    # thigh
    (0.31, 0.60, 0.50, 0.15, 0.22, 0.22),    # stifle and the shaggy gaskin
    (0.31, 0.68, 0.30, 0.14, 0.18, 0.18),
    (0.305, 0.72, 0.16, 0.13, 0.16, 0.16),   # ankle and heel
    (0.305, 0.69, 0.06, 0.15, 0.20, 0.19),   # the long hind foot
    (0.305, 0.71, 0.0, 0.15, 0.16, 0.15),
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 2, 3, 5, 6, 7)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand as painted: both step forward of the near ones
    stride, top = ((0.0, 1.0) if side < 0 else (-0.12, 1.07)) if fore else ((0.0, 1.0) if side < 0 else (-0.33, 1.07))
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
            shag = 1.0 + (SHAG_LEG * (1 if (i + q) % 2 else -1) if level == 0 and 2 <= i <= 4 else 0.0)  # shaggy
            pts.append((w * ca * shag, reach * sa * shag))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            # black claws along the front of the paw (painted, not modelled)
            front = (c[2] - path[-1][2]) < -0.11
            return CLAW if front and c[1] < 0.06 else PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.55 * K), c[2]]))
        return mix(DARK, body_c, smooth(0.50, 0.85, c[1] / K))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.007 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # a stub at the back of the rump
    ((0.0, 1.13, 0.80), 0.048),
    ((0.0, 1.11, 0.88), 0.054),
    ((0.0, 1.07, 0.93), 0.034),
]


def tail(m, level):
    path = [np.array(p) for p, _ in TAIL]
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, w * 1.1, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, TAIL)]
    skin(m, rings, lambda *_: mix(COAT, DARK, 0.3), start="flat", end=(0.0, 1.04, 0.955), seed=7)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.10, -0.66])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.72, -0.98, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Feeding as the bear's (and the coyote's): the neck joint low at the withers
# swings the head down ahead of the chest, the head lifts a little on the
# neck and the legs bend a little.
FEED = {"feed_head": -0.4, "feed_crouch": 0.05}


RANGES = {}
TAGS = []
JOINTS = {}

# The bear's rig (library/creatures/bear.json, which polar_bear takes through
# `like`): bone, parent, joint in metres at the traced size (build() applies
# SCALE), blend. The lower leg bones start at the elbow and the knee.
BONES = [
    ("body", None, (0.0, 1.00, -0.06), 0.0),
    ("hips", "body", (0.0, 1.05, 0.30), 0.31),
    ("neck", "body", (0.0, 0.84, -0.60), 0.38),  # low in the chest: the head swings down ahead of the fore paws
    ("head", "neck", (0.0, 1.07, -0.97), 0.11),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.05),
    ("ear_r", "head", tuple(EAR_BASE), 0.05),
    ("leg_fl", "body", (-0.29, 1.08, -0.52), 0.23),
    ("leg_fl_low", "leg_fl", (-0.33, 0.62, -0.42), 0.12),
    ("leg_fr", "body", (0.29, 1.08, -0.52), 0.23),
    ("leg_fr_low", "leg_fr", (0.33, 0.62, -0.42), 0.12),
    ("leg_hl", "body", (-0.28, 1.08, 0.50), 0.23),
    ("leg_hl_low", "leg_hl", (-0.31, 0.60, 0.60), 0.12),
    ("leg_hr", "body", (0.28, 1.08, 0.50), 0.23),
    ("leg_hr_low", "leg_hr", (0.31, 0.60, 0.60), 0.12),
    ("tail", "hips", (0.0, 1.10, 0.83), 0.04),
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



# ------------------------------------------------------------------ hair cards
# Shaggy hair as sprite cards (2026-12-17, after the mammoth's), cast
# onto the rest mesh by hair.py and put on the bone each skin triangle is
# exported to. A full coat: a short dense under-layer laid close along the
# skin everywhere on the body and neck, then longer hair over it that hangs
# from the flanks and belly, a ruff over the neck and shoulders lying back
# and down, shorter over the back and rump, long hair down the backs of the
# legs, and short wool over the back of the skull and the cheeks.

HAIR_ROOT = (DARK, BELLY, mix(DARK, COAT, 0.4))
HAIR_TIP = (COAT, COAT_LIGHT, mix(COAT, COAT_LIGHT, 0.5), mix(COAT, HUMP, 0.5))


def bear_hair(seed=17):
    import hair
    coat = hair.Coat(sys.modules[__name__], seed=seed)
    J = coat.J
    rows = sorted([(z, t, b) for z, t, b, *_ in BODY] + [(z, t, b) for z, t, b, _ in NECK if z < BODY[0][0]])
    zs, tops, bots = (np.array(c) for c in zip(*rows))
    mid = lambda z: float((np.interp(z, zs, tops) + np.interp(z, zs, bots)) / 2)  # noqa: E731
    shoulder = J["leg_fl"][2] + 0.10  # behind this the ruff gives way to the flank's hair
    trunk = {"body", "hips", "neck"}

    def under(p, n, bone):
        if bone not in trunk:
            return None
        return dict(ln=0.17, w=0.22, col=HAIR_TIP if n[1] > 0.2 else HAIR_ROOT, lean=(0.0, -1.0, 0.6), out_k=0.3,
                    twist=0.15, flat=True, sink=0.012)

    def over(p, n, bone):
        if bone not in trunk:
            return None
        ruff = p[2] < shoulder + coat.r(-0.05, 0.05)
        if n[1] < -0.4:  # the belly: hanging straight down
            return dict(ln=0.22, w=0.22, col=HAIR_ROOT, lean=(0.0, -1.0, 0.1), out_k=0.0, twist=1.0, sink=0.025)
        if n[1] > 0.55:  # the back: short, lying back (the ruff a little longer)
            return dict(ln=0.24 if ruff else 0.16, w=0.24, col=HAIR_TIP, lean=(n[0], -0.3, 1.0), out_k=0.2, flat=True,
                        sink=0.015)
        if ruff:  # the ruff over the neck and shoulders: lying back and down, standing off a little
            return dict(ln=0.32, w=0.24, col=HAIR_TIP if p[1] > 1.0 else HAIR_ROOT, lean=(n[0] * 0.2, -1.0, 0.7),
                        out_k=0.35, sink=0.02)
        low = p[1] < 0.85  # the flanks: longer low down, hanging
        return dict(ln=0.27 if low else 0.21, w=0.24, col=HAIR_ROOT if low else HAIR_TIP, lean=(n[0] * 0.1, -1.0, 0.2),
                    out_k=0.15, sink=0.02)

    zall = np.arange(min(zs) - 0.02, max(zs) - 0.04, 0.08)
    coat.sweep([(0.0, mid(z), z) for z in zall], np.arange(-168.0, 168.1, 13.0), under, jit=0.025)
    coat.sweep([(0.0, mid(z), z) for z in zall + 0.04], np.arange(-170.0, 170.1, 16.0), over, jit=0.03)
    # the rump and the front of the hump, which rings round the body meet edge-on
    for d, c in (((0.0, -0.5, -1.0), (0.0, 1.0, 0.75)), ((0.0, -0.55, 1.0), (0.0, 1.35, -0.72))):
        coat.grid(d, c, 0.42, 0.35, 0.06, under)
        coat.grid(d, c, 0.42, 0.35, 0.09, over)
    # the withers under the neck's skin, which a feeding neck uncovers
    coat.hide("neck", "head", "ear_l", "ear_r")
    coat.sweep([(0.0, mid(z), z) for z in np.arange(BODY[0][0], shoulder + 0.12, 0.06)], np.arange(-90.0, 90.1, 12.0),
               under, jit=0.02)
    coat.hide()
    # the crest of the neck, which stretches when it feeds: a closer row
    coat.sweep([(0.0, mid(z), z) for z in np.arange(NECK[-1][0], BODY[2][0], 0.045)], np.arange(-60.0, 60.1, 9.0),
               under, jit=0.015)
    # wool on the back of the skull and the cheeks, short, clear of the eyes
    def wool(p, n, bone):
        if bone not in ("head", "neck") or not coat.clear(p, 0.08) or n[1] < -0.6:
            return None
        if p[2] < HEAD_BACK[2] - 0.22:  # the muzzle stays smooth
            return None
        return dict(ln=0.14, w=0.14, col=HAIR_TIP, lean=(n[0] * 0.5, -0.6, 1.0), out_k=0.35, twist=0.4, flat=True,
                    sink=0.01)
    for z in np.arange(HEAD_BACK[2] + 0.02, HEAD_BACK[2] - 0.24, -0.05):
        coat.sweep([(0.0, HEAD_BACK[1] + 0.02, z)], np.arange(-120.0, 120.1, 18.0), wool, jit=0.0)
    # long hair down the backs of the legs: the forearm behind the elbow, the thigh and gaskin
    for b in ("leg_fl", "leg_fr", "leg_hl", "leg_hr"):
        c = J[b]
        sx = 1.0 if c[0] > 0 else -1.0
        lo = b + "_low"

        def back(p, n, bone, b=b, lo=lo):
            if bone not in (b, lo) or p[1] < 0.22:
                return None
            return dict(ln=0.26, w=0.17, col=HAIR_ROOT, lean=(0.0, -1.0, 0.35), out_k=0.25, twist=0.4, sink=0.02)
        # behind and out to the side; none on the inside or the front of the shin
        ang = [a for a in np.arange(60.0, 300.1, 20.0) if math.sin(math.radians(a)) * sx > -0.4]
        coat.sweep([(c[0], y, J[lo][2]) for y in np.arange(0.30, c[1] - 0.15, 0.07)], ang, back, axis="y", reach=1.0,
                   jit=0.02)
    return coat.result()


FEATHERS, _SIDES = bear_hair()


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    import hair
    print(len(FEATHERS), "hair cards:", hair.counts(FEATHERS))

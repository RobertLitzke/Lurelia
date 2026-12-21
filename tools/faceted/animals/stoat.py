"""Stoat, traced from refs/stoat_sheet.jpg (the user's four-view sheet, the summer
coat: brown back, cream throat, chest and belly with a sharp line between,
black tail tip).

Started from the otter (otter.py). library/creatures/stoat.json is `like:
otter` at scale 0.42 with no rig of its own, so it takes the otter's rig: one
bone a leg, ear and tail bones, no neck bone (the head hangs off the body at
the neck's root). Against the otter: a long low body, a long neck rising
steeply from the chest to a small flat head held high, round ears, longer
thinner legs, and a thin tail with a bushy black tip.

The side panel is cut by saturation with the black tail tip added back by
darkness (refs/stoat_side_mask.png); the top panel the same way
(refs/stoat_top_mask.png). Both masks are made by the scratch script that
segment()s the panel with `--bg sat` and adds the dark pixels behind the rump.

Budget: the voxel stoat bakes to 552 triangles near, under the 609 floor, so
aim just over 609.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "stoat"
TITLE = "Stoat"
GAME_CREATURE = "stoat_summer"  # the summer coat; the library `stoat` is the ermine (ermine.py)
# Traced at a big male stoat's size (0.27 m nose to rump, 0.36 m with the
# tail). The voxel stoat (the otter at 0.42) is 0.43 m long with its tail,
# about 1.19x: SCALE goes about halfway.
SCALE = 1.10
HEAD_FOCUS = tuple(np.array([0.0, 0.165, -0.125]) * SCALE)  # where views.py and compare.py aim their head shots
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/stoat_sheet.jpg", mask="refs/stoat_side_mask.png", crop=(1080, 100, 1920, 580),
                 nose_px=20, rump_px=621, ground_px=468, nose_z=-0.165, length=0.27, bg="sat"),
    "top": dict(image="refs/stoat_sheet.jpg", mask="refs/stoat_top_mask.png", crop=(140, 750, 1010, 960),
                nose_px=19, rump_px=645, mid_px=82, nose_z=-0.165, length=0.27),
}


COAT = rgb(178, 120, 78)        # the brown flank
COAT_LIGHT = rgb(198, 148, 104)  # the lighter facets over the back
COAT_DARK = rgb(140, 88, 56)
CREAM = rgb(226, 208, 176)      # chin, throat, chest, belly
CHEST = rgb(214, 194, 160)
LEG = rgb(150, 100, 66)
PAW = rgb(214, 188, 152)
TIP = rgb(38, 34, 34)            # the black tail tip
EAR_IN = rgb(140, 92, 66)
NOSE = rgb(30, 26, 26)
LID = rgb(40, 30, 26)
EYE = rgb(12, 10, 10)
ACCENTS = [NOSE, LID, EYE, TIP, CREAM]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, back, belly, half-width, keel: the back from the side view, widths from the top view
    (-0.090, 0.130, 0.078, 0.024, 0.45),  # chest front, low: the neck rises out of it
    (-0.068, 0.138, 0.062, 0.031, 0.45),
    (-0.045, 0.134, 0.058, 0.032, 0.50),  # behind the shoulders
    (-0.015, 0.131, 0.057, 0.030, 0.55),
    (0.015, 0.136, 0.058, 0.031, 0.58),
    (0.045, 0.135, 0.063, 0.034, 0.55),
    (0.068, 0.126, 0.068, 0.036, 0.52),   # the haunch
    (0.088, 0.114, 0.074, 0.033, 0.50),
    (0.104, 0.100, 0.082, 0.022, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a round back, full sides, a rounded belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.60 * w, top - 0.05 * d), (0.94 * w, top - 0.25 * d), (w, top - 0.50 * d),
                (0.90 * w, top - 0.74 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.13 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def cream_edge(y):
    """The z of the cream's back edge down the front of the neck and chest (side view)."""
    return float(np.interp(y, [0.060, 0.075, 0.085, 0.100, 0.120, 0.150, 0.175],
                           [-0.068, -0.076, -0.084, -0.091, -0.099, -0.106, -0.112]))


def belly_line(z):
    """The cream belly's upper edge along the side, ending before the haunch."""
    return float(np.interp(z, [-0.09, -0.06, 0.0, 0.03, 0.05, 0.06], [0.086, 0.076, 0.072, 0.070, 0.064, 0.0]))


def front(c):
    """On the cream of the throat and chest: ahead of the edge, and toward the front, not down the sides."""
    x, y, z = c
    return z < cream_edge(y) and abs(x) < 0.012 + 0.9 * (cream_edge(y) - z)


def body_colour(c, *_):
    x, y, z = c
    if front(c) or (z < 0.06 and y < belly_line(z)):
        return mix(CHEST, CREAM, smooth(0.07, 0.10, y))
    col = mix(COAT, COAT_LIGHT, 0.45 * smooth(0.115, 0.135, y))
    return mix(col, COAT_DARK if hash3(np.array([x, y, z]) * 21) < 0 else COAT_LIGHT,
               0.22 * abs(hash3(np.array([x, y, z]) * 25)))  # the painted mottle


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: body_colour(c), start=(0, 0.105, -0.094), end=(0, 0.092, 0.112),
         jitter=0.0005 if level == 0 else 0.0003, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    tone = 0.03 + 0.06 * ORGANIC
    m.add(V, T, [np.clip(body_colour(c) * (1 + tone * hash3(c * 9)), 0, 1) for c in (V[t].mean(0) for t in T)])


# ------------------------------------------------------------------ neck, head


# A long neck rising steeply (about 65 degrees) from the chest into the head:
# rings square to its line, as the vicuna's. Centre (z, y), half-depth across
# the slope (crest to throat), half-width.
NECK = [
    ((-0.070, 0.104), 0.032, 0.026),  # its root, inside the chest, stays with the body
    ((-0.086, 0.128), 0.027, 0.023),
    ((-0.096, 0.150), 0.025, 0.022),
    ((-0.103, 0.170), 0.021, 0.022),  # inside the back of the head
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[k] for k in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for (z, y), _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(neck_half(a, w, a))) for p, (t, u, v), (_, a, w) in zip(path, fr, rows)]

    def col(c, *_):
        if front(c):
            return CREAM
        return mix(COAT, COAT_LIGHT, 0.4 * smooth(0.15, 0.18, c[1]))

    skin(m, rings, col, start="flat", end="flat", jitter=0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.170, -0.092])
HEAD_NOSE = np.array([0.0, 0.158, -0.165])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (top * w, 0.99 * a), (brow * w + 0.5 * ruff, 0.92 * a), (w + 1.1 * ruff, 0.22 * a), (0.98 * w + 0.9 * ruff, -0.25 * b),
           (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw, ruff, top.
# A flat skull, broad at the ears, tapering to a short pointed muzzle.
HEAD = [  # in metres, from the side and top views' outlines
    (0.05, (0.025, 0.019, 0.023, 0.86, 0.95, 0.0, 0.80)),
    (0.20, (0.028, 0.023, 0.025, 0.88, 0.92, 0.0, 0.80)),
    (0.35, (0.029, 0.022, 0.025, 0.86, 0.88, 0.0, 0.78)),
    (0.50, (0.026, 0.019, 0.022, 0.80, 0.86, 0.0, 0.72)),
    (0.63, (0.022, 0.014, 0.018, 0.74, 0.86, 0.0, 0.66)),
    (0.76, (0.016, 0.010, 0.015, 0.96, 0.94, 0.0, 0.60)),
    (0.88, (0.012, 0.006, 0.010, 0.94, 0.90, 0.0, 0.60)),
    (0.96, (0.008, 0.004, 0.006, 0.92, 0.84, 0.0, 0.60)),
]


def head_s(z):
    return (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])


def face_colour(c):
    x, y, z = c
    s = head_s(z)
    ay = HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * s  # the head axis here
    if s >= 0.94 and y > ay - 0.003 and abs(x) < 0.006:
        return NOSE
    # cream below a line from the upper lip back under the eye and down behind the cheek
    edge = ay + float(np.interp(s, [0.0, 0.20, 0.40, 0.60, 0.85, 1.0], [-0.022, -0.016, -0.006, -0.004, -0.004, -0.003]))
    if y < edge:
        return CREAM
    return mix(COAT, COAT_LIGHT, 0.5 * smooth(ay + 0.010, ay + 0.020, y))


EYE_S = 0.575
EYE_UP = 0.0075  # the eye's centre above the head axis, as on the sheet
EYE_X = 0.0120  # its distance off the midline (front panel)


def head(m, level):
    rows = [HEAD[i] for i in (0, 2, 4, 6, 7)] if level == 0 else [HEAD[i] for i in (0, 2, 4, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.001,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    tone = 0.03 + 0.06 * 0.6 * ORGANIC
    m.add(V, T, [np.clip(face_colour(c) * (1 + tone * hash3(c * 9)), 0, 1) for c in (V[t].mean(0) for t in T)])

    # Eyes: a faceted almond, black, seated high on the head and looking forward and out
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # the sheet's eyes sit on the upper front of the face, 1.5 cm either
        # side of the midline (front and top panels), looking forward and out
        look = unit(u * side * 0.70 + t * 0.70 + v * 0.15)
        out = unit(u * side * 0.60 + t * 0.45 + v * 0.45)
        c0 = head_at(EYE_S) + v * EYE_UP + u * side * EYE_X
        c, n = surface_hit(HV, HT, c0 + out * 0.05, -out)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.0065, y * 0.0050 - 0.0008 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0004, sink=0.0003, depth=0.0015)
        mid = lid.mean(0)
        if level == 0:  # far: the dark diamond alone
            skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0010)
    return t, u, v


EAR_BASE = np.array([0.019, 0.180, -0.101])
EAR_TIP = np.array([0.029, 0.199, -0.097])


def ear(m, level, side):
    """A small round ear at the back of the skull, cupped open forward and out."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.35 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs deep into the skull, so the ear stays attached when the head turns
    rows = [(-0.45, 0.006, 0.003), (0.35, 0.011, 0.003), (0.78, 0.010, 0.0025)]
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
    (0.016, -0.060, 0.118, 0.014, 0.022, 0.022),  # top of the shoulder, inside the body
    (0.021, -0.063, 0.080, 0.014, 0.020, 0.021),  # upper arm, down to the elbow
    (0.024, -0.066, 0.055, 0.011, 0.012, 0.013),  # elbow
    (0.023, -0.068, 0.032, 0.009, 0.009, 0.009),  # forearm
    (0.023, -0.069, 0.012, 0.008, 0.008, 0.008),  # wrist
    (0.023, -0.074, 0.004, 0.010, 0.017, 0.009),  # the paw, toes in front
    (0.023, -0.075, 0.0, 0.010, 0.018, 0.009),    # sole: toes at z -0.093
]


HIND = [
    (0.017, 0.064, 0.110, 0.017, 0.024, 0.020),   # hip, inside the body
    (0.026, 0.068, 0.075, 0.018, 0.027, 0.022),   # haunch and thigh
    (0.026, 0.078, 0.048, 0.012, 0.015, 0.015),   # stifle
    (0.025, 0.096, 0.026, 0.008, 0.009, 0.010),   # hock, back and down
    (0.024, 0.092, 0.010, 0.007, 0.009, 0.009),   # ankle
    (0.024, 0.084, 0.004, 0.010, 0.017, 0.011),   # the foot, flat from heel to toes
    (0.024, 0.084, 0.0, 0.010, 0.017, 0.011),     # sole: toes at 0.067, heel at 0.095
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 3, 5, 6) if level == 0 else (0, 1, 5, 6)
    rows = [rows[i] for i in keep]
    # the far hind stands forward of the near one, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.0, 0.11)) if fore else ((0.0, 1.0) if side < 0 else (-0.030, 0.11))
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
            return PAW
        if fore and c[2] < -0.066 and abs(c[0]) < 0.024 and c[1] > 0.05:
            return CHEST  # the cream runs down the inside front of the upper fore leg
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 0.10), c[2] if fore else max(c[2], 0.06)])),
                   smooth(0.05, 0.10, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.001, end="flat", jitter=0.0005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down and back to the tip, half-depth, half-width
    ((0.0, 0.090, 0.086), 0.010, 0.010),
    ((0.0, 0.086, 0.106), 0.012, 0.009),
    ((0.0, 0.067, 0.122), 0.013, 0.010),
    ((0.0, 0.053, 0.140), 0.013, 0.012),
    ((0.0, 0.042, 0.158), 0.014, 0.014),  # the black tip begins, bushier
    ((0.0, 0.034, 0.177), 0.012, 0.012),
    ((0.0, 0.028, 0.193), 0.003, 0.003),
]
TIP_FROM = 0.150  # z where the black tip starts


def tail(m, level):
    """Thin, rooted inside the rump, hanging down and back to a bushy black tip."""
    rows = [TAIL[i] for i in (0, 1, 3, 4, 5, 6)] if level == 0 else [TAIL[i] for i in (0, 2, 4, 6)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 5
    rings = [place(p, u, v, poly(sides, wx, wy, math.pi / 2)) for p, (t, u, v), (_, wy, wx) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[2] > TIP_FROM:
            return TIP
        lit = smooth(-0.004, 0.006, (c - path[min(max(i, 0), len(path) - 1)]) @ np.array([0, 1.0, 0]))
        return mix(COAT_DARK, COAT, 0.4 + 0.6 * lit)

    end = path[-1] + (path[-1] - path[-2]) * 0.4
    skin(m, rings, col, start="flat", end=tuple(end), jitter=0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the base of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.110, -0.075])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.115, 0.165, p[1])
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
FEED = {"feed_head": 1.65, "feed_crouch": 0.0}  # the nose touches at the top of the graze nibble (+0.08)

# The otter rig floats on its back; the stoat's entry has back_float false,
# so the otter's BACK_POSE isn't carried.

# The game's rig (library/creatures/otter.json "rig"): one bone a leg and no
# neck bone. Joints in metres at the traced size (build() applies SCALE), and
# the blend past each joint in game metres.
BONES = [
    ("body", None, (0.0, 0.100, 0.0), 0.0),
    ("head", "body", (0.0, 0.100, -0.074), 0.02),  # low at the neck's root, so the neck swings down with the head (FEED)
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.004),
    ("ear_r", "head", tuple(EAR_BASE), 0.004),
    ("leg_fl", "body", (-0.024, 0.110, -0.060), 0.018),
    ("leg_fr", "body", (0.024, 0.110, -0.060), 0.018),
    ("leg_hl", "body", (-0.026, 0.110, 0.066), 0.018),
    ("leg_hr", "body", (0.026, 0.110, 0.066), 0.018),
    ("tail", "body", (0.0, 0.096, 0.098), 0.012),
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

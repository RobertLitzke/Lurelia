"""Steppe sheep ram (a wild-type urial), traced from refs/steppe_sheep_sheet.jpeg (the user's four-view sheet).

Started from the sheep (sheep.py): the same section, head, eye, ear, leg and
tail code, with the steppe ram's own tables. Unlike the woolly sheep it has a
short tan coat over a slim, deer-like body: a pale bib and shaggy throat
mane, a cream belly, a white rump patch round a short tail, a white muzzle,
cream lower legs and dark hooves, and big ridged horns that curl a full turn
round the ears with the tips flaring out beside the face. Traced at 1.4 m
nose to rump.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "steppe_sheep"
TITLE = "Steppe sheep (ram)"
GAME_CREATURE = "steppe_sheep"  # the library creature compare.py sets it against
REFS = {
    "side": dict(image="refs/steppe_sheep_sheet.jpeg", crop=(1500, 110, 2350, 790), nose_px=31, rump_px=805,
                 ground_px=665, nose_z=-0.868, length=1.4, bg="sat"),
    "top": dict(image="refs/steppe_sheep_sheet.jpeg", crop=(200, 900, 1160, 1400), nose_px=27, rump_px=900,
                mid_px=257, nose_z=-0.868, length=1.4, bg="sat"),
}
# The voxel steppe sheep (the voxel sheep at 1.0) stands 0.92 m at the back,
# as the trace does, but is 1.25 m nose to tail against the trace's 1.43:
# split between the two.
SCALE = 0.96
HEAD_FOCUS = (0.0, 0.90 * SCALE, -0.70 * SCALE)  # where views.py and compare.py aim their head shots (after SCALE)

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(198, 150, 102)
COAT_TOP = rgb(220, 176, 126)
COAT_SHADE = rgb(170, 118, 76)
CREAM = rgb(226, 210, 184)   # belly, bib and throat
WHITE = rgb(242, 232, 214)   # rump patch and tail
FACE = rgb(188, 138, 90)
FACE_SHADE = rgb(160, 112, 72)
MUZZLE = rgb(236, 228, 212)
NOSE = rgb(44, 34, 30)
LEG = rgb(214, 192, 160)
LEG_SHADE = rgb(184, 160, 130)
HOOF = rgb(74, 60, 50)
EAR_IN = rgb(222, 196, 168)
EYE = rgb(30, 22, 16)
HORN = rgb(198, 154, 104)
HORN_RIDGE = rgb(176, 132, 88)
HORN_TIP = rgb(218, 186, 138)
ACCENTS = [NOSE, HOOF, EYE, HORN_RIDGE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns between the legs, widths from the top view
    (-0.56, 0.78, 0.56, 0.08, 0.5),
    (-0.50, 0.87, 0.47, 0.135, 0.45),
    (-0.40, 0.915, 0.43, 0.16, 0.42),
    (-0.26, 0.915, 0.42, 0.17, 0.45),
    (-0.12, 0.89, 0.42, 0.16, 0.5),
    (0.02, 0.875, 0.41, 0.172, 0.55),
    (0.16, 0.88, 0.43, 0.165, 0.55),
    (0.28, 0.89, 0.48, 0.17, 0.6),
    (0.40, 0.86, 0.52, 0.165, 0.6),
    (0.48, 0.81, 0.56, 0.14, 0.6),
    (0.54, 0.73, 0.62, 0.075, 0.6),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a short coat over a slim barrel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.22 * d), (w, top - 0.46 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.80, 0.90, y))
    col = mix(col, COAT_SHADE, 0.6 * smooth(0.62, 0.50, y))
    col = mix(col, CREAM, smooth(0.50, 0.46, y))  # the belly
    if z < -0.40 and y < 0.80:  # the bib down the chest's front
        col = mix(col, CREAM, smooth(-0.40, -0.47, z) * smooth(0.13, 0.07, abs(x)))
    if z > 0.40 and 0.52 < y < 0.86:  # the rump patch, round the tail
        col = mix(col, WHITE, smooth(0.42, 0.48, z) * smooth(0.06, 0.12, 0.86 - y + 0.4 * abs(x)))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.67, -0.585), end=(0, 0.67, 0.56), jitter=0.007 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices from the side view; the throat follows the mane
    (-0.36, 0.95, 0.48, 0.14),
    (-0.44, 0.975, 0.48, 0.13),
    (-0.52, 0.99, 0.55, 0.115),
    (-0.58, 0.975, 0.61, 0.095),
    (-0.63, 0.955, 0.71, 0.08),
]


def neck_half(a, w, b, shag=0.0):
    """Crest to throat; shag pushes the throat points in and out for the mane."""
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * (0.92 + shag), -b * 0.45),
            (w * (0.55 - shag), -b * (0.88 + shag)), (0.0, -b)]


def neck(m, level):
    rings = []
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        shag = (0.04 if i % 2 else -0.04) if level == 0 and 0 < i < len(rows) - 1 else 0.0
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a, shag))]))

    def col(c, *_):
        x, y, z = c
        col = mix(COAT, COAT_TOP, smooth(0.90, 0.98, y))
        # the pale bib and throat mane under the neck, rising toward the jaw
        line = 0.62 + 0.14 * smooth(-0.40, -0.64, z)
        return mix(col, CREAM, smooth(line + 0.04, line - 0.04, y))

    skin(m, rings, col, start="flat", end=(0, 0.88, -0.66), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.905, -0.60])
HEAD_NOSE = np.array([0.0, 0.79, -0.862])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Above and
# below cast square to the axis onto the side view's outline (the forehead
# under the horns from the painted brow line); widths from the front panel.
HEAD = [
    (-0.15, (0.080, 0.065, 0.075, 0.85, 0.85)),
    (0.0, (0.092, 0.098, 0.090, 0.9, 0.95)),
    (0.15, (0.104, 0.120, 0.100, 0.95, 1.0)),
    (0.30, (0.104, 0.126, 0.098, 0.95, 0.95)),
    (0.45, (0.088, 0.110, 0.096, 0.9, 0.9)),
    (0.60, (0.072, 0.090, 0.088, 0.85, 0.85)),
    (0.75, (0.062, 0.071, 0.078, 0.85, 0.8)),
    (0.88, (0.056, 0.046, 0.074, 0.85, 0.8)),
    (0.97, (0.046, 0.022, 0.052, 0.85, 0.75)),
]


EYE_S = 0.30


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        side_j = min(j, k - j)  # 0 on top, k/2 at the chin
        if i >= len(rows) - 1:
            return NOSE if side_j <= 1 else MUZZLE  # the nose pad on the front, white lips round it
        if s >= 0.80 or (s >= 0.62 and side_j >= 4):
            if s >= 0.80 and side_j == 3:
                return mix(MUZZLE, NOSE, 0.55)  # the mouth line
            return MUZZLE  # the white muzzle and chin
        base = FACE if side_j <= 2 else FACE_SHADE
        if side_j >= 5:  # the pale throat under the jaw
            base = mix(base, CREAM, 0.6)
        return base

    skin(m, rings, col, start=head_at(-0.20), end=head_at(1.0) + fr[-1][2] * 0.006, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: a six-point almond lid seated on the face (kit.seat_eye), the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.75 - t * 0.4 + v * 0.1)  # prey: mostly to the side, a little forward
        c0 = head_at(EYE_S) + v * (0.36 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.024, y * 0.015 - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        # one closed shell: the skirt from under the face up to the lid, then the eye sunk inside it
        skin(m, [outer, lid], lambda c, i, j: FACE_SHADE * 0.6 if i <= 0 else EYE, start="flat", end=ball)
    return t, u, v


def ear(m, level, side):
    """Small pointed ears set back on the skull inside the horn's curl, out,
    up and back: a spoon (rabbit.py) whose pale hollow opens forward and out."""
    sx = -side  # the head frame's u points to -x
    base = np.array([sx * 0.07, 0.945, -0.585])
    tip = np.array([sx * 0.19, 1.005, -0.505])  # front panel: tips at +-0.19; side: up and back inside the curl
    axis = unit(tip - base)
    face = unit(np.array([0.45 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.010, 0.008), (0.05, 0.026, 0.012), (0.40, 0.034, 0.013), (0.72, 0.026, 0.010),
            (0.99, 0.006, 0.005)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.08 < f < 0.92:
            return EAR_IN
        return FACE_SHADE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02)
    return base


# Horn centreline (one side, +x) and radius, from inside the skull: up and back
# over the ear, down behind it, forward under it and the tip flaring out beside
# the face. Side panel for y and z, front panel for x; radius from the band's
# depth in the side panel.
HORN_PATH = [
    (0.035, 0.95, -0.705, 0.050),
    (0.070, 1.035, -0.680, 0.058),
    (0.120, 1.095, -0.630, 0.058),
    (0.180, 1.105, -0.555, 0.055),
    (0.240, 1.075, -0.460, 0.050),
    (0.275, 0.990, -0.385, 0.045),
    (0.285, 0.890, -0.385, 0.040),
    (0.280, 0.820, -0.440, 0.034),
    (0.280, 0.805, -0.505, 0.028),
    (0.300, 0.830, -0.570, 0.022),
    (0.340, 0.880, -0.605, 0.016),
    (0.385, 0.930, -0.600, 0.010),
]


def horns(m, level, side):
    """A ridged horn of five (far: four) sides, every other ring fatter and
    darker for the ridges, the tip smooth and paler."""
    s = np.array([side, 1.0, 1.0])
    P = np.array([s * np.array(p[:3]) for p in HORN_PATH])
    R = np.array([p[3] for p in HORN_PATH])
    per = 2 if level == 0 else 1
    pts = catmull(P, per)
    rad = np.interp(np.linspace(0, len(R) - 1, len(pts)), np.arange(len(R)), R)
    nr = len(pts)
    fr = transport(pts)
    sides = 5 if level == 0 else 4
    rings, cols = [], []
    for i, (p, (t, u, v)) in enumerate(zip(pts, fr)):
        f = i / (nr - 1)
        r = rad[i]
        ridged = 0.06 < f < 0.85
        if ridged and level == 0 and i % 2 == 1:
            r *= 1.12
        rings.append(place(p, u, v, poly(sides, r, r, 0.3)))
        cols.append(HORN_TIP if f > 0.88 else (HORN_RIDGE if ridged and i % 2 == 1 else HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * 0.03)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.12, -0.30, 0.82, 0.04, 0.06, 0.06),     # top of the shoulder blade, inside the body
    (0.14, -0.36, 0.62, 0.065, 0.10, 0.10),    # shoulder
    (0.13, -0.30, 0.44, 0.052, 0.065, 0.06),   # elbow
    (0.115, -0.31, 0.33, 0.040, 0.045, 0.04),  # forearm
    (0.105, -0.31, 0.22, 0.034, 0.038, 0.034),  # knee
    (0.10, -0.31, 0.12, 0.025, 0.027, 0.025),  # cannon
    (0.10, -0.32, 0.05, 0.028, 0.033, 0.028),  # fetlock
    (0.10, -0.345, 0.0, 0.03, 0.045, 0.028),   # hoof
]


HIND = [
    (0.12, 0.30, 0.80, 0.05, 0.08, 0.08),     # hip
    (0.14, 0.34, 0.62, 0.065, 0.12, 0.13),     # haunch
    (0.14, 0.37, 0.46, 0.058, 0.08, 0.085),   # stifle
    (0.125, 0.44, 0.37, 0.044, 0.05, 0.055),  # gaskin
    (0.115, 0.505, 0.30, 0.034, 0.038, 0.042),  # hock, pointed behind
    (0.11, 0.52, 0.17, 0.025, 0.027, 0.027),  # cannon
    (0.11, 0.51, 0.06, 0.028, 0.033, 0.03),   # fetlock
    (0.11, 0.49, 0.0, 0.03, 0.045, 0.028),    # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = tuple(range(len(rows))) if level == 0 else (0, 1, 3, 4, 6, 7)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far fore steps back and the far hind forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.12, 0.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.25, 0.8))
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
        if y <= 0.001:  # hoof sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    sock = 0.24 if fore else 0.30  # cream below the knee and the hock

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.05:
            return HOOF
        lower = mix(LEG, LEG_SHADE, 0.4 * smooth(0.12, 0.04, c[1]))
        upper = mix(COAT_SHADE, COAT, smooth(0.30, 0.50, c[1]))
        if not fore and c[1] > 0.5 and c[2] > 0.44:
            upper = mix(upper, WHITE, 0.8)  # the rump patch runs down the back of the thigh
        col = mix(lower, upper, smooth(sock - 0.03, sock + 0.03, c[1]))
        return mix(col, body_colour(c), smooth(0.55, 0.62, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """A short white tail hanging from inside the rump."""
    path = [np.array(p) for p in [(0, 0.78, 0.47), (0, 0.775, 0.535), (0, 0.70, 0.565), (0, 0.62, 0.565)]]
    fr = path_frames(path, flip_up=False)
    ws = (0.04, 0.045, 0.04, 0.025)
    rings = [place(p, u, v, poly(5, w, w * 0.7, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, ws)]
    skin(m, rings, lambda *_: WHITE, start="flat", end=(0, 0.595, 0.56), organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.85, -0.45])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.85, 1.0, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bighorn.json, through the sheep's `like`): bone,
# parent, joint in metres on the rest pose (standing square, head forward), and
# how far past the joint the surface blends from the parent's turn into the
# bone's own. The rig has no ear, horn or tail bones: ears and horns ride the
# head and the tail the body.
BONES = [
    ("body", None, (0.0, 0.62, 0.0), 0.0),
    ("neck", "body", (0.0, 0.60, -0.22), 0.22),  # low in the chest, so the 1.3 rad graze turn lands the head before the fore hooves
    ("head", "neck", (0.0, 0.905, -0.60), 0.06),
    ("leg_fl", "body", (-0.14, 0.60, -0.34), 0.12),
    ("leg_fl_low", "leg_fl", (-0.105, 0.22, -0.31), 0.05),
    ("leg_fr", "body", (0.14, 0.60, -0.34), 0.12),
    ("leg_fr_low", "leg_fr", (0.105, 0.22, -0.31), 0.05),
    ("leg_hl", "body", (-0.15, 0.60, 0.33), 0.12),
    ("leg_hl_low", "leg_hl", (-0.115, 0.30, 0.50), 0.05),
    ("leg_hr", "body", (0.15, 0.60, 0.33), 0.12),
    ("leg_hr_low", "leg_hr", (0.115, 0.30, 0.50), 0.05),
]

FEED = {"feed_head": 0.0, "feed_crouch": 0.04}


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
    m.tag = "head:rigid"
    for side in (-1, 1):
        horns(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "body"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * sc for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * sc, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

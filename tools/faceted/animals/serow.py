"""Serow (male), traced from refs/serow_sheet.jpg (the user's four-view sheet).

Started from the bighorn ram (bighorn.py, the same rig): its section, head,
eye, ear, leg and ridged-horn code with the serow's own tables. A stocky
goat-antelope on long legs, the head carried forward and low on a thick,
level neck under a dark shaggy mane, a pale ruff from the cheeks down the
throat, long broad ears, short ringed horns that rise off the forehead and
sweep straight back, dark lower legs and a short bushy tail. Traced at 1.5 m
nose to the back of the rump.

The side panel's backdrop lightens between the legs to the coat's grey, so the
side mask (refs/serow_side_mask.png) is the `edges` cut above the
belly and a cut on the distance from a fitted backdrop below it. The top mask
is the panel's clean upper half (`rows`) mirrored about the midline.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "serow"
TITLE = "Serow (male)"
GAME_CREATURE = "serow"
REFS = {
    "side": dict(image="refs/serow_sheet.jpg", crop=(1090, 60, 1750, 580), nose_px=22, rump_px=637,
                 ground_px=508, nose_z=-0.95, length=1.5, mask="refs/serow_side_mask.png"),
    "top": dict(image="refs/serow_sheet.jpg", crop=(150, 720, 900, 960), nose_px=14, rump_px=723,
                mid_px=130, nose_z=-0.95, length=1.53, mask="refs/serow_top_mask.png"),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.92 * SCALE, -0.78 * SCALE)

ORGANIC = 1.0

# medians over patches of the side panel
COAT = rgb(112, 103, 98)
COAT_TOP = rgb(118, 108, 102)
COAT_SHADE = rgb(92, 82, 76)
BELLY = rgb(90, 76, 68)
MANE = rgb(58, 50, 46)        # the dark shaggy crest and withers
RUFF = rgb(190, 176, 152)     # the pale cheeks and throat
FACE = rgb(114, 104, 98)
FACE_SHADE = rgb(100, 90, 86)
BROW = rgb(112, 94, 82)      # the brown forehead between the horns
MUZZLE = rgb(196, 186, 168)   # pale lips and chin
NOSE = rgb(42, 38, 36)
LEG = rgb(68, 60, 56)
LEG_SHADE = rgb(58, 50, 46)
HOOF = rgb(50, 42, 38)
EAR_IN = rgb(62, 50, 46)
EAR_OUT = rgb(112, 100, 94)
EYE = rgb(34, 22, 16)
TAIL = rgb(70, 60, 54)
HORN = rgb(76, 64, 56)
HORN_RIDGE = rgb(64, 54, 48)
HORN_TIP = rgb(50, 44, 40)
ACCENTS = [NOSE, HOOF, EYE]

SHAG = 1.0  # how shaggy: belly fringe, mane and ruff (the female's is less)
MANE_K = 1.0  # how far the mane stands up off the crest
MANE_BAND = 1.0  # how strongly the crest and withers take the mane's colour


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side columns between the legs, widths between the top and front views
    (-0.56, 0.88, 0.62, 0.09, 0.5),
    (-0.50, 0.95, 0.48, 0.13, 0.45),
    (-0.40, 0.975, 0.42, 0.18, 0.42),
    (-0.28, 0.97, 0.40, 0.21, 0.45),
    (-0.15, 0.95, 0.40, 0.198, 0.5),
    (0.00, 0.925, 0.39, 0.222, 0.55),
    (0.13, 0.93, 0.40, 0.215, 0.55),
    (0.25, 0.935, 0.43, 0.205, 0.6),
    (0.35, 0.925, 0.48, 0.205, 0.6),
    (0.43, 0.895, 0.56, 0.18, 0.6),
    (0.49, 0.845, 0.63, 0.13, 0.6),
    (0.53, 0.78, 0.67, 0.07, 0.6),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.22 * d), (w, top - 0.46 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.86, 0.95, y))
    col = mix(col, COAT_SHADE, 0.7 * smooth(0.62, 0.50, y))
    col = mix(col, BELLY, smooth(0.50, 0.42, y))
    # the dark mane runs from the crest back over the withers, fading along the back
    col = mix(col, MANE, MANE_BAND * smooth(-0.02, -0.28, z) * smooth(0.80, 0.87, y) * smooth(0.19, 0.12, abs(x)))
    if z < -0.40:  # the pale bib at the chest's front
        col = mix(col, RUFF, 0.55 * smooth(-0.42, -0.52, z) * smooth(0.80, 0.65, y) * smooth(0.12, 0.04, abs(x)))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1 and SHAG:
            # the shaggy fringe: the lower side points in and out, ring by ring (bear.py)
            half = [(x * (1 + 0.05 * SHAG * (1 if (i + q) % 2 else -1)), y)
                    if q >= len(half) - 3 and 0 < q < len(half) - 1 else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 0.76, -0.585), end=(0, 0.73, 0.55), jitter=0.007 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices; the neck runs level into the head
    (-0.38, 0.965, 0.47, 0.17),   # inside the chest
    (-0.47, 1.00, 0.49, 0.16),
    (-0.54, 1.03, 0.53, 0.148),
    (-0.60, 1.055, 0.58, 0.13),
    (-0.655, 1.06, 0.65, 0.11),   # into the back of the head
]


def neck_half(a, w, b, shag=0.0, mane=0.0):
    """Crest to throat; shag pushes the throat points in and out, mane lifts the crest."""
    return [(0.0, a + mane), (w * 0.62, a * 0.80 + 0.5 * mane), (w, a * 0.10), (w * (0.92 + shag), -b * 0.45),
            (w * (0.55 - shag), -b * (0.88 + shag)), (0.0, -b)]


def neck(m, level):
    rings = []
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        alt = 1 if i % 2 else -1
        shag = 0.05 * SHAG * alt if level == 0 and 0 < i < len(rows) - 1 else 0.0
        mane = MANE_K * (0.018 + 0.010 * alt) if 0 < i < len(rows) - 1 else 0.0
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a, shag, mane))]))

    def col(c, *_):
        x, y, z = c
        col = mix(COAT, COAT_TOP, smooth(0.92, 1.0, y))
        col = mix(col, MANE, MANE_BAND * smooth(0.86, 0.93, y) * smooth(0.15, 0.10, abs(x)))  # the dark mane
        # the pale ruff down the throat, from under the jaw to the chest
        return mix(col, RUFF, smooth(0.78, 0.68, y) * smooth(-0.44, -0.54, z) * 0.85)

    skin(m, rings, col, start="flat", end=(0, 0.88, -0.68), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.90, -0.64])
HEAD_NOSE = np.array([0.0, 0.797, -0.948])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0, tent=0.0):
    """Top, bridge, brow, upper side, cheek, lower cheek, jaw, lower jaw, chin. `tent` narrows the bridge."""
    pts = [(0, a), ((0.45 - 0.10 * tent) * w, (0.97 - 0.08 * tent) * a), (brow * w, (0.76 - 0.08 * tent) * a),
           (w, 0.42 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Above and
# below cast square to the axis onto the side outline (the forehead from the
# painted brow line under the horns); widths from the front panel without the
# cheek ruff, widest at the eyes.
HEAD = [
    (-0.15, (0.082, 0.100, 0.115, 0.85, 0.85)),
    (0.0, (0.092, 0.125, 0.150, 0.9, 0.95)),
    (0.15, (0.098, 0.140, 0.150, 0.95, 1.0)),
    (0.30, (0.094, 0.150, 0.125, 0.97, 0.95)),
    (0.45, (0.078, 0.140, 0.100, 0.9, 0.88)),
    (0.60, (0.064, 0.112, 0.082, 0.85, 0.8)),
    (0.75, (0.054, 0.084, 0.074, 0.85, 0.75)),
    (0.88, (0.048, 0.056, 0.052, 0.85, 0.75)),
    (0.97, (0.040, 0.030, 0.032, 0.85, 0.75)),
]


def TENT(s):
    return smooth(0.35, 0.75, s)


EYE_S = 0.30
EYE_SHARE = 0.50
EYE_UP = 0.075
EYE_SIZE = (0.026, 0.017)
EYE_LOOK = (0.70, 0.70)  # prey: mostly to the side, a little forward
EYE_TURN = (0.45, 0.55)


def head_colour(c):
    """By place on the head: dark nose pad, pale lips and chin, grey face, brown
    forehead, the pale ruff on the cheeks behind and under the eye."""
    t = HEAD_NOSE - HEAD_BACK
    L = np.linalg.norm(t)
    t = t / L
    s = float((c - HEAD_BACK) @ t) / L
    v = unit(np.cross(t, np.array([1.0, 0, 0])))
    if v[1] < 0:
        v = -v
    h = float((c - head_at(min(max(s, 0.0), 1.0))) @ v)  # height off the axis
    x = abs(c[0])
    if s > 0.93 and h > -0.012:
        return NOSE
    if s > 0.84 and h > 0.012 and x < 0.028:
        return NOSE  # the pad over the nose's front
    if s > 0.62 and h < -0.012:
        return MUZZLE  # pale lips and chin
    if s > 0.80 and -0.012 <= h < 0.0:
        return mix(MUZZLE, NOSE, 0.5)  # the mouth line
    col = FACE if h > -0.02 else FACE_SHADE
    if h > 0.08 and s < 0.50:
        col = mix(col, BROW, smooth(0.08, 0.12, h))
    if s < 0.42 and h < 0.04:  # the pale cheek ruff, behind and under the eye
        col = mix(col, RUFF, smooth(0.42, 0.30, s) * smooth(0.04, -0.03, h) * 0.9)
    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5, 7, 8)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1, tent=TENT(sv))))
             for p, (t, u, v), (sv, h) in zip(path, fr, rows)]

    skin(m, rings, lambda c, i, j: head_colour(c), start=head_at(-0.20), end=head_at(1.0) + fr[-1][2] * 0.006,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a six-point almond lens standing on the face, turned a little forward (bighorn.py).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = float(np.interp(EYE_S, [s for s, _ in HEAD], [h[1] for _, h in HEAD]))
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * EYE_LOOK[0] + t * EYE_LOOK[1] + v * 0.12)
        c0 = head_at(EYE_S) + v * (EYE_SHARE * a)
        ray = u * side
        c, n = surface_hit(HV, HT, c0 + ray * 0.4, -ray)
        o = unit(n * EYE_TURN[0] + look * EYE_TURN[1])
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * EYE_SIZE[0], y * EYE_SIZE[1] - 0.003 * max(0.0, x)))
        top = -1.0
        for x, y in ring + [(0.0, 0.0)]:
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.3, -o)
            if hit is not None:
                top = max(top, float((hit - c) @ o))
        top = max(top, 0.0) + 0.003
        front = np.array([c + tt * x + vv * y + o * top for x, y in ring])
        back = np.array([c + tt * x * 0.8 + vv * y * 0.8 - o * 0.03 for x, y in ring])
        skin(m, [back, front], lambda c, i, j: FACE_SHADE * 0.6 if i <= 0 else EYE, start="flat",
             end=c + o * (top + 0.004))
    return t, u, v


EAR_BASE = np.array([0.055, 1.00, -0.645])
EAR_TIP = np.array([0.235, 1.10, -0.56])  # front panel: tips at +-0.25, y 1.07; side: z -0.54, y 1.12
EAR_W = 1.45  # long, broad ears


def ear(m, level, side):
    """A spoon (rabbit.py) whose dark hollow opens forward and out."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1.0, 1.0])
    tip = EAR_TIP * np.array([sx, 1.0, 1.0])
    axis = unit(tip - base)
    face = unit(np.array([0.55 * sx, 0.15, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.30, 0.010, 0.009), (0.05, 0.026, 0.012), (0.40, 0.034, 0.013), (0.72, 0.027, 0.010),
            (0.99, 0.006, 0.005)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w *= EAR_W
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
        return EAR_OUT

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02)
    return base


# Horn centreline (one side, +x) and radius, from inside the skull: up off the
# forehead just ahead of the ears, then straight back in a gentle arc, the
# tips a little apart over the neck. Side panel for y and z, front and top for x.
HORN_PATH = [
    (0.032, 0.99, -0.735, 0.026),
    (0.040, 1.045, -0.732, 0.029),
    (0.050, 1.098, -0.712, 0.026),
    (0.063, 1.140, -0.680, 0.022),
    (0.077, 1.166, -0.640, 0.017),
    (0.089, 1.180, -0.603, 0.012),
    (0.098, 1.185, -0.575, 0.006),
]
RIDGE = 1.12
RIDGED_TO = 0.60  # rings at the base, smooth toward the tip


def horns(m, level, side):
    """Ringed at the base, every other ring fatter and darker; the tip smooth and darker still."""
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
        ridged = 0.08 < f < RIDGED_TO
        if ridged and level == 0 and i % 2 == 1:
            r *= RIDGE
        rings.append(place(p, u, v, poly(sides, r, r, 0.3)))
        cols.append(HORN_TIP if f > 0.80 else (HORN_RIDGE if ridged and i % 2 == 1 else HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * 0.02)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. Near legs; the far fore
# steps forward and the far hind forward (leg()).


FORE = [
    (0.12, -0.30, 0.84, 0.05, 0.07, 0.07),      # top of the shoulder blade, inside the body
    (0.135, -0.32, 0.67, 0.072, 0.12, 0.11),     # shoulder
    (0.135, -0.29, 0.50, 0.062, 0.075, 0.07),    # elbow
    (0.125, -0.28, 0.38, 0.056, 0.058, 0.052),   # forearm
    (0.115, -0.28, 0.25, 0.046, 0.048, 0.045),   # knee
    (0.11, -0.28, 0.14, 0.036, 0.040, 0.038),   # cannon
    (0.11, -0.285, 0.06, 0.038, 0.044, 0.040),  # fetlock
    (0.11, -0.30, 0.0, 0.037, 0.052, 0.033),    # hoof
]

HIND = [
    (0.12, 0.32, 0.82, 0.06, 0.10, 0.10),       # hip
    (0.135, 0.36, 0.66, 0.072, 0.14, 0.15),      # haunch
    (0.14, 0.39, 0.50, 0.064, 0.09, 0.10),      # stifle
    (0.135, 0.45, 0.42, 0.058, 0.066, 0.072),     # gaskin
    (0.122, 0.495, 0.33, 0.047, 0.052, 0.058),   # hock, pointed behind
    (0.116, 0.49, 0.20, 0.036, 0.041, 0.040),   # cannon
    (0.116, 0.48, 0.07, 0.038, 0.045, 0.041),   # fetlock
    (0.116, 0.465, 0.0, 0.037, 0.052, 0.033),   # hoof
]
STRIDE = (-0.09, -0.21)  # the far fore's and far hind's step, at the hoof


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = tuple(range(len(rows))) if level == 0 else (0, 1, 3, 4, 6, 7)
    rows = [rows[i] for i in keep]
    stride, top = ((0.0, 1.0) if side < 0 else (STRIDE[0], 0.9)) if fore else ((0.0, 1.0) if side < 0 else (STRIDE[1], 0.9))
    if rest:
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
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    sock = 0.44 if fore else 0.46  # dark below the elbow and the stifle

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.05:
            return HOOF
        lower = mix(LEG, LEG_SHADE, 0.5 * smooth(0.20, 0.05, c[1]))
        upper = mix(COAT_SHADE, COAT, smooth(0.50, 0.70, c[1]))
        col = mix(lower, upper, smooth(sock - 0.06, sock + 0.06, c[1]))
        return mix(col, body_colour(c), smooth(0.62, 0.72, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL_PATH = [(0, 0.84, 0.46), (0, 0.83, 0.525), (0, 0.74, 0.565), (0, 0.62, 0.568), (0, 0.54, 0.555)]
TAIL_W = (0.04, 0.05, 0.052, 0.045, 0.02)


def tail(m, level):
    """A short bushy tail hanging from inside the rump."""
    path = [np.array(p) for p in TAIL_PATH]
    fr = path_frames(path, flip_up=False)
    rings = []
    for i, (p, (t, u, v), w) in enumerate(zip(path, fr, TAIL_W)):
        sh = 1.0 + (0.12 * SHAG * (1 if i % 2 else -1) if level == 0 and 0 < i < len(path) - 1 else 0.0)
        rings.append(place(p, u, v, poly(5, w * sh, w * 0.75, math.pi / 2)))
    end = path[-1] + (path[-1] - path[-2]) * 0.3
    skin(m, rings, lambda c, *_: mix(TAIL, BELLY, smooth(0.70, 0.56, c[1])), start="flat", end=end, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (ears, horns) about the neck's root, and the neck by a share
    growing toward the head, so it looks at something."""
    pivot = np.array([0.0, 0.85, -0.40])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.42, -0.62, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bighorn's rig (serow is `like: bighorn`): bone, parent, joint in traced
# metres on the rest pose, blend in game metres on the scaled model. Ears and
# horns ride the head, the tail the body.
BONES = [
    ("body", None, (0.0, 0.68, 0.0), 0.0),
    ("neck", "body", (0.0, 0.55, -0.35), 0.25),  # low in the chest: the 1.3 rad graze turn lands the head ahead of the fore hooves
    ("head", "neck", (0.0, 0.92, -0.64), 0.07),
    ("leg_fl", "body", (-0.15, 0.68, -0.32), 0.14),
    ("leg_fl_low", "leg_fl", (-0.115, 0.25, -0.28), 0.06),
    ("leg_fr", "body", (0.15, 0.68, -0.32), 0.14),
    ("leg_fr_low", "leg_fr", (0.115, 0.25, -0.28), 0.06),
    ("leg_hl", "body", (-0.155, 0.66, 0.36), 0.14),
    ("leg_hl_low", "leg_hl", (-0.122, 0.33, 0.495), 0.06),
    ("leg_hr", "body", (0.155, 0.66, 0.36), 0.14),
    ("leg_hr_low", "leg_hr", (0.122, 0.33, 0.495), 0.06),
]

FEED = {"feed_head": -0.15, "feed_crouch": 0.05}


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"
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

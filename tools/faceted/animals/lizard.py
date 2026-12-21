"""Lizard, traced from refs/lizard_sheet.jpeg (the user's four-view sheet, 2576x1449:
front top-left, side top-right, top bottom-left, 3/4 bottom-right).

The sheet's lizard is a spiny or collared lizard: turquoise-green flanks and
legs over a tan back, dark brown crossbands and a black collar behind the
head, a white scaly throat, a banded tail and a row of small spines down the
back. The library's `lizard` is a side-blotched lizard in plain browns; this
follows the sheet's colours.

The code borrows the crocodile's (crocodile.py) low body on sprawling
one-bone legs and its tail on `tail` and `tail_tip`, and the frog's (frog.py)
small-animal eye and flat toe fans. The neck is the head skin's first two
rows (the rig has no neck bone), tagged `head` with a blend that keeps its
root on the body. Budget: the voxel lizard is 654 triangles near and the user's
floor is 609, so every part is lean: a ten-point body ring, a six-point
tail, five-sided legs of four rings and one lens per foot.

Traced at 0.385 m nose to tail tip, the voxel lizard's length; at that size
the top view's widths match the voxel one too (body 0.037 m half-width,
head 0.028). The sheet's lizard stands high on its legs, head raised, so it
is about twice the voxel one's height (0.155 m at the crown against 0.06).
Panels: side and top at one scale (2,875 px a metre, shoulder to hip agree),
the side cut by `corner` with the shadow under the belly taken out
(refs/lizard_side_mask.png), the top by `corner`/`rows` on its clean upper
half, mirrored (refs/lizard_top_mask.png). The front panel paints the head a
third wider than the top view (perspective); widths come from the top.

Forms (iguana, white_lizard, alpine_salamander) build through
`_form.swapped` with this module's colour names, `SPINES`, `CREST_H`,
`DEWLAP` and `SMOOTH_HEAD`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "lizard"
TITLE = "Lizard"
GAME_CREATURE = "lizard"
SCALE = 1.0  # traced at the voxel lizard's length (0.385 m with the tail)
HEAD_FOCUS = (0.0, 0.13 * SCALE, -0.085 * SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/lizard_sheet.jpeg", crop=(1340, 200, 2500, 720), mask="refs/lizard_side_mask.png",
                 nose_px=15, rump_px=1122, ground_px=470, nose_z=-0.12, length=0.385),
    "top": dict(image="refs/lizard_sheet.jpeg", crop=(180, 780, 1340, 1360), mask="refs/lizard_top_mask.png",
                nose_px=23, rump_px=1130, mid_px=290, nose_z=-0.12, length=0.385, build=dict(rest=True)),
}

# From the side panel (medians over patches, then evened out by eye).
COAT = rgb(146, 156, 104)        # the olive-green flank between the markings
TURQ = rgb(124, 170, 150)        # turquoise patches on the flanks, legs and tail
TAN = rgb(190, 168, 112)         # the tan back
DARK = rgb(104, 82, 58)          # the crossbands over the back
COLLAR = rgb(62, 50, 42)         # the black collar behind the head
BELLY = rgb(184, 174, 138)
THROAT = rgb(232, 224, 196)
HEAD_TOP = rgb(172, 148, 96)
LIP = rgb(166, 198, 174)         # the pale turquoise lips and jaw
LEG = rgb(128, 158, 120)
FOOT = rgb(160, 132, 84)
TAIL_LIGHT = rgb(138, 166, 150)
TAIL_BAND = rgb(96, 86, 72)
SPINE = rgb(206, 186, 128)       # the small spines down the back
TYMP = rgb(96, 74, 56)           # the ear opening
LID = rgb(204, 180, 120)         # the tan ring round the eye
EYE = rgb(16, 12, 10)
ACCENTS = [EYE, COLLAR, TYMP]

SPINES = True       # the dorsal spines (the salamander has none)
CREST_H = 1.0       # their height (the iguana's crest is taller)
DEWLAP = False      # a fold under the chin (the iguana)
SMOOTH_HEAD = 0.0   # 1: a rounded head with no brow corner (the salamander)
MARKS = 1.0         # how strongly the dark markings show (0 none)
BODY_MARKS = 1.0    # the same for the back's crossbands and flank spots alone (the iguana's are faint)
COLLAR_ON = True    # the black collar (the iguana has none)


def marked(base, col, k=1.0):
    return mix(base, col, MARKS * k)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side columns between the legs, widths from the top view
    (-0.040, 0.128, 0.068, 0.024, 0.60),  # chest front, inside the neck
    (-0.022, 0.118, 0.046, 0.030, 0.62),  # the shoulders
    (-0.002, 0.109, 0.036, 0.034, 0.66),
    (0.022, 0.103, 0.031, 0.037, 0.70),
    (0.045, 0.097, 0.030, 0.036, 0.70),
    (0.068, 0.086, 0.032, 0.030, 0.66),
    (0.090, 0.073, 0.036, 0.022, 0.62),   # the hips, into the tail
]
FAR_BODY = (0, 1, 3, 5, 6)
BODY_END = (0.0, 0.055, 0.098)

# Dark crossbands over the back: (z0, z1), from the side and top panels
BANDS = [(-0.010, 0.000), (0.016, 0.027), (0.042, 0.053), (0.066, 0.076)]
# Dark spots on the flanks: (x, y, z, r), mirrored
SPOTS = [(0.034, 0.070, 0.008, 0.007), (0.035, 0.064, 0.036, 0.007), (0.030, 0.064, 0.060, 0.006)]


def body_at(z):
    zs = [r[0] for r in BODY]
    return [float(np.interp(z, zs, [r[k] for r in BODY])) for k in (1, 2, 3)]


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.08 * d), (0.95 * w, top - 0.34 * d), (0.94 * w, top - 0.70 * d),
           (keel * 0.75 * w, bot + 0.03 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def body_colour(c, *_):
    x, y, z = c
    top, bot, w = body_at(z)
    h = (y - bot) / max(top - bot, 1e-6)
    f = abs(x) / max(w, 1e-6)
    col = mix(BELLY, COAT, smooth(0.22, 0.34, h))
    # turquoise patches over the flanks, scattered
    if 0.3 < h < 0.75 and hash3(np.asarray(c) * 211.0 + 3.0) > 0.1:
        col = mix(col, TURQ, 0.7)
    col = mix(col, TAN, smooth(0.70, 0.82, h) * smooth(0.45, 0.25, f))
    if h > 0.55 and 0.12 < f < 0.85 and any(z0 <= z <= z1 for z0, z1 in BANDS):
        col = marked(col, DARK, 0.92 * BODY_MARKS)  # paired blotches, the tan stripe between them
    for sx, sy, sz, r in SPOTS:
        if (abs(x) - sx) ** 2 + (y - sy) ** 2 + (z - sz) ** 2 < r * r:
            col = marked(col, DARK, 0.85 * BODY_MARKS)
    if COLLAR_ON and -0.038 < z < -0.024 and 0.30 < h and y < 0.112 and f > 0.45:  # the collar, on the neck's sides
        col = marked(col, COLLAR)
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.098, -0.046), end=BODY_END, jitter=0.0006 if level == 0 else 0.0004,
         seed=4, organic=ORGANIC)


# ------------------------------------------------------------------ tail


TAIL = [  # z, centre height, half-width, half-depth: rings on the bands' edges
    (0.080, 0.055, 0.020, 0.019),  # inside the rump
    (0.110, 0.048, 0.0150, 0.0175),
    (0.124, 0.045, 0.0135, 0.0165),
    (0.150, 0.040, 0.0110, 0.0145),
    (0.163, 0.038, 0.0100, 0.0130),
    (0.190, 0.035, 0.0080, 0.0105),
    (0.203, 0.034, 0.0072, 0.0095),
    (0.228, 0.029, 0.0056, 0.0075),
    (0.240, 0.023, 0.0047, 0.0062),
]
FAR_TAIL = (0, 1, 3, 5, 7, 8)
TAIL_TIP = (0.0, 0.003, 0.266)
TAIL_BANDS = [(0.110, 0.124), (0.150, 0.163), (0.190, 0.203), (0.228, 0.240), (0.255, 0.30)]


def tail_colour(c, *_):
    z = c[2]
    if any(z0 <= z <= z1 for z0, z1 in TAIL_BANDS):
        return marked(TAIL_LIGHT, TAIL_BAND, 0.95)
    if z < 0.105:
        return body_colour(c)
    return mix(TAIL_LIGHT, TAN, 0.35 * smooth(0.0, -0.01, c[1] - 0.045 + 0.06 * (z - 0.1)))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    rings = []
    for z, cy, w, a in rows:
        pts = [(0, a), (0.95 * w, 0.40 * a), (0.95 * w, -0.45 * a), (0, -a)]
        rings.append(np.array([(x, cy + y, z) for x, y in full_ring(pts)]))
    skin(m, rings, tail_colour, start="flat", end=TAIL_TIP, jitter=0.0004 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ head (and neck)


HEAD_BACK = np.array([0.0, 0.122, -0.064])
HEAD_NOSE = np.array([0.0, 0.134, -0.1205])
NOSE_TIP = np.array([0.0, 0.1345, -0.1215])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


# Each row: centre (y, z), half-width, above the centre, below it. The first
# two are the neck, rising out of the chest; the rest run along the head.
HEAD = [
    ((0.094, -0.030), 0.026, 0.032, 0.034),  # inside the chest
    ((0.110, -0.048), 0.026, 0.034, 0.038),  # the neck under the big spines
    ((0.121, -0.064), 0.029, 0.029, 0.034),  # the jaw's corner, behind the ear opening
    ((0.128, -0.083), 0.026, 0.027, 0.028),  # the eyes
    ((0.131, -0.100), 0.018, 0.018, 0.018),
    ((0.1335, -0.113), 0.0115, 0.011, 0.013),
]
FAR_HEAD = (0, 1, 2, 3, 5)
EYE_S = 0.336
EYE_UP = 0.013
EYE_X = 0.021


def head_half(w, a, b, level):
    """Top, the brow's corner, the cheek, the lip, the jaw's side, chin."""
    sm = SMOOTH_HEAD
    pts = [(0, a), (0.62 * w, (0.94 - 0.10 * sm) * a), ((0.98 - 0.04 * sm) * w, (0.30 + 0.10 * sm) * a),
           (0.94 * w, -0.35 * b), (0.55 * w, -0.90 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


EAR = np.array([0.026, 0.124, -0.058])   # the ear opening, behind the jaw's corner (x mirrored)


def head_colour(c, *_):
    x, y, z = c
    if z > -0.050:  # the neck: the body's paint, the white throat under it
        col = body_colour(c)
        if y < 0.100 - 0.5 * (z + 0.05):
            col = THROAT
        return col
    s = float((c - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK) / np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
    rel = y - head_at(s)[1]
    e = head_at(EYE_S) + np.array([0, EYE_UP, 0])
    if np.hypot(abs(x) - EYE_X, np.hypot(y - e[1], z - e[2])) < 0.0075:
        return LID
    if np.linalg.norm(np.array([abs(x), y, z]) - EAR) < 0.0065:
        return marked(LIP, TYMP)
    if rel < -0.012:
        return THROAT
    if rel < 0.002:
        return LIP
    if rel < 0.012 and abs(x) > 0.010:
        return mix(LIP, TURQ, 0.5)
    return HEAD_TOP


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [np.array([0.0, y, z]) for (y, z), *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w, a, b, level))) for p, (t, u, v), (_, w, a, b) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=np.array([0.0, 0.088, -0.022]), end=NOSE_TIP,
         jitter=0.0004 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    for side in (-1, 1):
        eye(m, level, side, HV, HT)
    if DEWLAP:
        dewlap(m, level)


def eye(m, level, side, HV, HT):
    """A dark faceted almond on the head's side, seated by a ray straight in
    from the side, then turned a little forward and up (prey looks out to the
    side more than ahead). Its tan lid is the head's own faces round it."""
    e = head_at(EYE_S) + np.array([0.0, EYE_UP, 0.0])
    hit, n = surface_hit(HV, HT, np.array([0.2 * side, e[1], e[2]]), np.array([-side * 1.0, 0.0, 0.0]))
    if hit is None:
        hit, n = np.array([EYE_X * side, e[1], e[2]]), np.array([side * 1.0, 0.0, 0.0])
    o = unit(np.array([0.92 * side, 0.18, -0.34]))
    t = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
    v = unit(np.cross(o, t) * side)
    if v[1] < 0:
        v = -v
    k = 6 if level == 0 else 4
    ring = np.array([hit + o * 0.0008 + t * 0.0058 * math.cos(2 * math.pi * q / k) + v * 0.0040 * math.sin(2 * math.pi * q / k)
                     for q in range(k)])
    skin(m, [ring], lambda *_: EYE, start=hit - o * 0.003, end=hit + o * 0.0024)


def dewlap(m, level):
    """The iguana's dewlap: a thin fold hanging from the chin to the throat."""
    pts = [(-0.104, 0.114, 0.106), (-0.090, 0.108, 0.072), (-0.074, 0.100, 0.060), (-0.058, 0.090, 0.066),
           (-0.044, 0.080, 0.078)]  # z, top (inside the jaw and throat), bottom
    if level:
        pts = [pts[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot in pts:
        th = 0.0035
        rings.append(np.array([(0.0, top, z), (th, (top + bot) / 2, z), (0.0, bot, z), (-th, (top + bot) / 2, z)]))
    skin(m, rings, lambda c, *_: mix(LIP, THROAT, 0.3), start="flat", end="flat")


# ------------------------------------------------------------------ spines


SPINE_Z = [-0.058, -0.050, -0.042, -0.033, -0.022, -0.010, 0.002, 0.014, 0.026, 0.038, 0.050, 0.062, 0.074,
           0.086, 0.098, 0.112]
SPINE_H = [0.0045, 0.0060, 0.0060, 0.0050, 0.0040, 0.0035, 0.0035, 0.0035, 0.0035, 0.0035, 0.0035, 0.0032,
           0.0030, 0.0028, 0.0026, 0.0024]


def spines(m, level, skins):
    """A row of small spines down the spine: each a thin blade, two
    triangles (one a side), seated on the back by rays from above. Each takes
    the tag of the skin it stands on (`skins`: (V, T, tag)), so export.py
    weights it by place as it weights that skin and it rides the neck when
    the head drops."""
    zs = list(zip(SPINE_Z, SPINE_H))
    if level:
        zs = zs[::2]
    Vs, Ts, Cs, tags = [], [], [], []
    for z, h in zs:
        best, tag = None, None
        for V, T, t in skins:
            hit, _ = surface_hit(V, T, np.array([0.0, 0.5, z]), np.array([0.0, -1.0, 0.0]))
            if hit is not None and (best is None or hit[1] > best[1]):
                best, tag = hit, t
        if best is None:
            continue
        hit = best
        h *= CREST_H
        base = hit - np.array([0, 0.0012, 0])
        a = base + np.array([0, 0, -0.0035 * min(CREST_H, 1.6)])
        b = base + np.array([0, 0, 0.0035 * min(CREST_H, 1.6)])
        tip = hit + np.array([0.0, h, 0.0025 * CREST_H])
        off = np.array([0.0006, 0, 0])
        i = len(Vs)
        Vs += [a + off, b + off, tip, a - off, b - off]
        Ts += [(i, i + 1, i + 2), (i + 3, i + 2, i + 4)]
        Cs += [SPINE, SPINE]
        tags += [tag] * 5
    if not Vs:
        return
    V2, T2 = np.array(Vs), np.array(Ts)
    # wind each blade's faces outward from the midline
    P = V2[T2]
    nrm = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    side = np.sign(P[:, :, 0].mean(1))
    bad = nrm[:, 0] * side < 0
    T2[bad] = T2[bad][:, ::-1]
    m.V.append(V2)
    m.T.append(T2 + m.nv)
    m.C.extend(Cs)
    m.tags.extend(tags)
    m.nv += len(V2)


# ------------------------------------------------------------------ legs


FORE = [  # x, y, z on the +x side, radius: shoulder inside the body to the wrist
    ((0.016, 0.078, -0.020), 0.0100),
    ((0.040, 0.067, -0.016), 0.0100),
    ((0.061, 0.050, -0.012), 0.0095),  # elbow
    ((0.061, 0.010, -0.034), 0.0072),  # wrist
]
HAND = (0.062, 0.0012, -0.042)
FINGERS = [(0.0, 0.020), (0.6, 0.022), (1.1, 0.024), (1.6, 0.022), (2.3, 0.015)]  # angle off ahead (+ out), length
HIND = [
    ((0.016, 0.060, 0.084), 0.0120),
    ((0.040, 0.054, 0.081), 0.0120),
    ((0.058, 0.041, 0.074), 0.0102),  # knee
    ((0.064, 0.010, 0.098), 0.0076),  # ankle
]
FOOT_C = (0.065, 0.0012, 0.104)
TOES = [(1.0, 0.020), (1.35, 0.030), (1.75, 0.034), (2.2, 0.030), (2.9, 0.018)]


def leg_colour(c, i, j):
    if c[1] > 0.060:
        return body_colour(c)
    return mix(LEG, TURQ, 0.35) if hash3(np.asarray(c) * 97.0) > 0.0 else LEG


def tube(m, pts, radii, sides, colour, start, end, seed):
    path = [np.asarray(p, float) for p in pts]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(sides, r, r, math.pi / 2)) for p, (t, u, v), r in zip(path, fr, radii)]
    skin(m, rings, colour, start=start, end=end, seed=seed, organic=0.8 * ORGANIC)


def fan(m, c, digits, side, level, thick=0.0024):
    """A flat foot on the ground: the outline (heel corners, toe tips and the
    notches between them) closed as one thin lens."""
    c = np.asarray(c, float)
    if level:
        digits = [digits[i] for i in (0, 2, 4)]
    tips = [c + np.array([math.sin(a) * side * L, 0.0, -math.cos(a) * L]) for a, L in digits]
    d = unit(sum(t - c for t in tips))
    p = np.array([-d[2], 0.0, d[0]])
    tips = sorted(tips, key=lambda q: (q - c) @ p)
    heel = [c - d * 0.004 - p * 0.0045, c - d * 0.004 + p * 0.0045]
    notch = [c + (tips[k] + tips[k + 1] - 2 * c) * 0.15 for k in range(len(tips) - 1)]
    ring = [heel[0]]
    for k, t in enumerate(tips):
        ring.append(t)
        if k + 1 < len(tips):
            ring.append(notch[k])
    ring.append(heel[1])
    ring = np.array(ring)
    mid = ring.mean(0)
    skin(m, [ring], lambda *_: FOOT, start=mid - np.array([0, thick * 0.5, 0]), end=mid + np.array([0, thick, 0]))


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    pts = [np.array([x * side, y, z]) for (x, y, z), _ in rows]
    rad = [r for _, r in rows]
    sides = 5 if level == 0 else 4
    tube(m, pts, rad, sides, leg_colour, start=pts[0] + np.array([-0.006 * side, 0.002, 0.0]),
         end=pts[-1] + np.array([0.0, -0.006, -0.003 if fore else 0.003]), seed=3 + side + (0 if fore else 7))
    hx, hy, hz = HAND if fore else FOOT_C
    fan(m, (hx * side, hy, hz), FINGERS if fore else TOES, side, level)


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

HEAD_JOINT = (0.0, 0.100, -0.036)
# The rig has no neck bone, so feeding tips the head alone about its joint,
# low in the neck so the whole neck bends: a nod at an insect ahead of the
# fore feet. One-bone legs can't bend, so no crouch.
FEED = {"feed_head": 1.0, "feed_crouch": 0.0}

# The game's rig (library/creatures/lizard.json "rig", plan "sprawler").
# Joints in traced metres (build() applies SCALE); blends in game metres.
BONES = [
    ("body", None, (0.0, 0.075, 0.030), 0.0),
    ("head", "body", HEAD_JOINT, 0.022),
    ("tail", "body", (0.0, 0.056, 0.088), 0.020),
    ("tail_tip", "tail", (0.0, 0.037, 0.170), 0.020),
    ("leg_fl", "body", (-0.028, 0.072, -0.018), 0.010),
    ("leg_fr", "body", (0.028, 0.072, -0.018), 0.010),
    ("leg_hl", "body", (-0.026, 0.058, 0.083), 0.010),
    ("leg_hr", "body", (0.026, 0.058, 0.083), 0.010),
]


def turn_head(V, a, b, deg):
    """Turn the head and neck about the head joint, the neck by a share."""
    if not deg:
        return V
    pivot = np.array(HEAD_JOINT)
    out = V.copy()
    for i in range(a, b):
        p = V[i]
        share = smooth(HEAD_JOINT[2] + 0.006, HEAD_JOINT[2] - 0.020, p[2])
        t = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(t), math.sin(t)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail+tail_tip", tail, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    if SPINES:
        a = m.nv
        starts = np.cumsum([0] + [len(v) for v in m.V])
        skins = [(m.V[k], m.T[k] - starts[k], tag) for k, tag in ((0, "body"), (1, "tail+tail_tip"), (2, "head"))]
        spines(m, level, skins)
        RANGES["spines"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        tot = 0
        for k, (a, b) in RANGES.items():
            pass

"""Bison calf (the game's bison_juvenile), traced from refs/bison_juvenile_sheet.jpg.

Started from the bull (bison.py): the same parts, tables and rig layout.
Traced from the side panel at 1.6 m nose to rump, which puts the withers at
1.13 m, a calf of some months. Widths from the front panel (its heights sit
8 cm low against the side's, so only widths) and the top panel. A calf in
place of a bull: a level back with a low rise at the withers, no mane, a
rounder head held up and forward with big ears out to the sides, horn nubs,
a small chin tuft, and a thin tail with a dark tuft.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bison_juvenile"
TITLE = "Bison calf"
GAME_CREATURE = "bison_juvenile"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.87, -1.62)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/bison_juvenile_sheet.jpg", crop=(1460, 160, 2400, 790), nose_px=44, rump_px=848,
                 ground_px=612, nose_z=-0.98, length=1.6, floor_cut=606),
}

# The game draws a juvenile at 0.62 of its model (docs/CREATURES.md), and the
# voxel calf's model is the bison cow's, 2.29 m at the hump. This puts the
# mesh calf's withers at the voxel calf's 1.42 m in game, 55% of the bull's
# 2.6 m hump, as on the user's sheets.
SCALE = 2.03
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(180, 118, 74)      # the barrel and flanks
RUMP = rgb(196, 134, 82)      # the light top of the back and hindquarters
BELLY = rgb(104, 68, 46)      # belly and the undersides
CHEST = rgb(128, 76, 46)      # the shaggy chest, throat and shoulder front
NECK_TOP = rgb(170, 108, 66)
CROWN = rgb(140, 82, 46)      # the woolly forehead and crown
FACE = rgb(164, 102, 64)
CHEEK = rgb(146, 88, 54)
MUZZLE = rgb(92, 70, 56)      # the dark grey-brown muzzle under the pad
PAD = rgb(118, 98, 88)       # the nose pad
NOSE = rgb(36, 28, 24)        # nostrils and the mouth line
CHIN = rgb(88, 60, 42)        # chin, tuft, under the jaw
LEG = rgb(150, 98, 62)
LEG_LOW = rgb(138, 94, 62)
HOOF = rgb(70, 62, 54)
HORN = rgb(192, 188, 180)
HORN_TIP = rgb(122, 116, 108)
EAR = rgb(160, 98, 60)
EAR_IN = rgb(62, 38, 26)
TUFT = rgb(86, 66, 52)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel, ridge (1: a narrow rounded top, 0: a broad back)
    (-0.47, 1.04, 0.54, 0.15, 0.45, 0.6),   # chest front: the withers' line, over the neck's root
    (-0.38, 1.10, 0.50, 0.18, 0.42, 0.6),
    (-0.28, 1.13, 0.49, 0.20, 0.42, 0.5),   # the withers, over the forelegs
    (-0.16, 1.12, 0.50, 0.205, 0.48, 0.4),  # behind the shoulder
    (-0.04, 1.10, 0.50, 0.23, 0.55, 0.2),
    (0.08, 1.07, 0.49, 0.245, 0.58, 0.1),   # barrel
    (0.20, 1.05, 0.52, 0.225, 0.55, 0.0),
    (0.30, 1.05, 0.60, 0.215, 0.50, 0.0),   # flank, before the haunch
    (0.40, 1.04, 0.64, 0.232, 0.55, 0.0),   # the haunch: the body itself is as wide as the
    (0.50, 1.02, 0.66, 0.215, 0.58, 0.0),   # top view, so the leg's mass never opens a split
    (0.57, 0.99, 0.62, 0.195, 0.70, 0.0),   # the rump runs down full between the thighs,
    (0.62, 0.93, 0.64, 0.165, 0.70, 0.0),   # so no cleft opens under the tail
    (0.65, 0.84, 0.68, 0.09, 0.65, 0.0),    # back of the rump
]
FAR_BODY = (0, 2, 4, 6, 8, 10, 12)


def section(top, bot, w, keel, ridge, level):
    """Half-profile, spine to belly. ridge narrows the top to a rounded peak
    (the withers in the front panel); at 0 the back is broad and flat."""
    d = top - bot
    flat = [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
            (0.90 * w, top - 0.70 * d), (keel * w, top - 0.90 * d), (0, bot)]
    hump = [(0, top), (0.42 * w, top - 0.07 * d), (0.74 * w, top - 0.25 * d), (0.96 * w, top - 0.46 * d),
            (w, top - 0.62 * d), (keel * w, top - 0.90 * d), (0, bot)]
    pts = [((1 - ridge) * a[0] + ridge * b[0], (1 - ridge) * a[1] + ridge * b[1]) for a, b in zip(flat, hump)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(BELLY, COAT, smooth(0.55, 0.78, y))
    col = mix(col, RUMP, smooth(0.95, 1.06, y) * smooth(-0.10, 0.30, z))
    # the shaggy chest and shoulder front, darker low down
    col = mix(col, CHEST, smooth(-0.26, -0.42, z) * smooth(0.90, 0.65, y))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, r, level))])
             for z, top, bot, w, k, r in rows]
    skin(m, rings, body_colour, start=(0, 0.82, -0.52), end=(0, 0.78, 0.665), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: the withers to the back of the head
    (-0.40, 0.96, 0.53, 0.13),  # starts inside the chest, its top low under the withers:
    (-0.48, 1.02, 0.55, 0.145),  # a crest high over the low neck joint swings out over the grazing head
    (-0.55, 1.06, 0.60, 0.135),
    (-0.60, 1.04, 0.78, 0.11),  # ends at the head joint, inside the back of the head, so a
]                               # turned or lowered head never shows it
FAR_NECK = (0, 2, 3)


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in FAR_NECK]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        return mix(CHEST, NECK_TOP, smooth(0.72, 1.02, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.94, -0.64), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


# The head is held up and forward: its axis runs down at about 22 degrees from
# the poll to the nose, the pad at its front end.
HEAD_AXIS = np.array([(0.0, 0.96, -0.60), (0.0, 0.80, -0.99)])
_seg = np.linalg.norm(np.diff(HEAD_AXIS, axis=0), axis=1)
_cs = np.r_[0.0, np.cumsum(_seg)] / _seg.sum()
HEAD_BACK = HEAD_AXIS[0]
HEAD_NOSE = HEAD_AXIS[-1]


def head_at(s):
    return np.array([np.interp(s, _cs, HEAD_AXIS[:, k]) for k in range(3)])


def head_frame(s, ds=0.03):
    return path_frames([head_at(max(0.0, s - ds)), head_at(min(1.0, s + ds))])[0]


def head_half(w, a, b, brow, jaw, level=0, flat=0.0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge.
    flat squares the top into a broad plane with an edge at the brow."""
    pts = [(0, a), ((0.45 + 0.25 * flat) * w, (0.97 + 0.03 * flat) * a), (brow * w, (0.72 + 0.20 * flat) * a),
           (w, (0.22 + 0.13 * flat) * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Heights
# from the side panel's outline across the axis, widths from the front and top
# panels. The eye sits at s 0.47, halfway up the side of the head.
HEAD = [
    (0.00, (0.120, 0.165, 0.16, 0.90, 0.85)),
    (0.15, (0.127, 0.205, 0.19, 0.95, 0.80)),
    (0.30, (0.133, 0.21, 0.185, 1.00, 0.76)),
    (0.44, (0.135, 0.195, 0.175, 1.04, 0.74)),
    (0.58, (0.124, 0.16, 0.158, 1.00, 0.76)),
    (0.70, (0.103, 0.122, 0.138, 0.96, 0.82)),
    (0.80, (0.086, 0.090, 0.119, 0.94, 0.88)),
    (0.88, (0.078, 0.066, 0.094, 0.92, 0.90)),
    (0.94, (0.073, 0.052, 0.078, 0.90, 0.90)),
    (0.98, (0.068, 0.040, 0.060, 0.88, 0.88)),  # the blunt front of the pad
]
FAR_HEAD = (0, 2, 3, 5, 7, 9)

# How flat each row is across the top: the broad forehead between the eyes.
FLAT = {0.44: 0.5, 0.58: 0.6, 0.70: 0.5, 0.80: 0.3}


EYE_S = 0.47


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level, flat=FLAT.get(s, 0.0))))
             for p, (t, u, v), (s, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        if i >= len(rows) - 1:
            return PAD  # the front of the pad
        s = ss[max(i, 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.86:  # the pad over the top, the dark muzzle, the mouth line, the chin
            return PAD if p <= 3 else (MUZZLE if p <= 5 else (NOSE if p == 6 else CHIN))
        if s >= 0.76 and 3 <= p <= 5:
            return MUZZLE  # the sides of the muzzle
        if p >= 7:
            return CHIN  # under the jaw
        if p <= 2:  # the woolly crown, dark down the middle of the forehead, a ragged edge facet by facet
            sc = float((np.asarray(c) - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK)) / float(np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
            return mix(CROWN, FACE, smooth(0.40, 0.60, sc) * (0.45 if p <= 1 else 1.0))
        return FACE if p <= 4 else CHEEK

    skin(m, rings, col, start=head_at(0.0) + np.array([0, 0.07, 0.07]),  # the poll fills the crest behind the ears end=head_at(1.0) - fr[-1][2] * 0.008 + fr[-1][0] * 0.004,
         jitter=0.003 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a big round lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = head_frame(EYE_S, 0.02)
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.75 + v * 0.15 + t * 0.28)  # on the face's corner, looking forward, seen from the front
        c0 = head_at(EYE_S - 0.11) + v * 0.06  # lands at the traced eye, (0.97, -0.82)
        c, n = surface_hit(HV, HT, c0 + look * 0.4, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.15 * max(0.0, x)
            ring.append((x * 0.036, y * 0.028))

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.002, depth=0.004)
        skin(m, [outer, lid], lambda *_: CHEEK * 0.55)
        skin(m, [lid], lambda *_: NOSE * 0.6, end=ball)

    # Nostrils: comma slits on the front corners of the pad, opening outward.
    tn, un, vn = head_frame(0.97, 0.03)
    for side in (-1, 1):
        c0 = head_at(0.99) + un * side * 0.042 - vn * 0.010
        c, n = surface_hit(HV, HT, c0 + tn * 0.3, -tn)
        o = unit(n * 0.7 + un * side * 0.2 + tn * 0.1)
        along = unit(vn * 0.75 + un * side * 0.45)
        across = unit(np.cross(o, along))
        sl = [c + along * 0.020 * math.cos(q * 2 * math.pi / 5) + across * 0.009 * math.sin(q * 2 * math.pi / 5) + o * 0.002
              for q in range(5)]
        skin(m, [np.array(sl)], lambda *_: NOSE, end=c + o * 0.001)
    return t, u, v


# A small tuft under the chin and jaw: the front edge (y, z), the back edge
# (y, z), half-width, sloping up into the throat.
BEARD = [
    ((0.735, -0.84), (0.74, -0.66), 0.05),
    ((0.715, -0.80), (0.715, -0.70), 0.03),
]
BEARD_TIP = (0.0, 0.69, -0.74)


def beard(m, level):
    rows = BEARD
    rings = []
    for (yf, zf), (yb, zb), w in rows:
        f, b = np.array([0.0, yf, zf]), np.array([0.0, yb, zb])
        mid, h = (f + b) / 2, (b - f) / 2
        rings.append(np.array([mid - h * math.cos(a) + np.array([w * math.sin(a), 0, 0])
                               for a in np.linspace(0, 2 * math.pi, 7)[:-1]]))
    skin(m, rings, lambda c, i, j: mix(CHIN, CHEST, 0.6 if i else 0.3), start="flat", end=BEARD_TIP,
         organic=0.5 * ORGANIC, seed=7)


def ear(m, level, side):
    """A big ear held out sideways, the open inside facing forward."""
    t, u, v = head_frame(0.05)
    base = head_at(0.02) + u * side * 0.11 + v * 0.09
    axis = unit(u * side * 0.95 - UP * 0.20 + np.array([0.0, 0.0, 0.10]))  # out, a little down and back
    across = unit(np.cross(axis, unit(t + v * 0.3)))
    face = unit(np.cross(across, axis))
    if face @ t < 0:  # the cupped inside faces forward
        face = -face
    L = 0.19
    rows = [(0.0, 0.028, 0.016), (0.30, 0.056, 0.02), (0.62, 0.058, 0.018), (0.86, 0.036, 0.012)]  # a leaf, pointed at the tip
    if level:
        rows = [rows[0], rows[2]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and 1 <= i < len(rings) - 1 else EAR  # dark inside, a light rim

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore and the far hind step forward (leg()).


FORE = [
    (0.09, -0.30, 0.97, 0.05, 0.08, 0.08),      # top of the shoulder blade, under the withers
    (0.14, -0.32, 0.80, 0.07, 0.12, 0.12),      # shoulder mass
    (0.14, -0.28, 0.58, 0.075, 0.12, 0.10),     # upper arm and elbow
    (0.125, -0.245, 0.42, 0.055, 0.065, 0.065),  # forearm
    (0.12, -0.255, 0.27, 0.045, 0.045, 0.045),  # knee
    (0.12, -0.26, 0.15, 0.04, 0.04, 0.038),     # cannon
    (0.12, -0.265, 0.07, 0.038, 0.04, 0.035),   # fetlock
    (0.12, -0.27, 0.035, 0.036, 0.045, 0.035),  # pastern
    (0.12, -0.28, 0.0, 0.04, 0.055, 0.035),     # hoof
]
FAR_FORE = (0, 1, 2, 3, 4, 7, 8)


HIND = [
    (0.11, 0.44, 0.92, 0.05, 0.09, 0.09),       # hip
    (0.12, 0.47, 0.80, 0.075, 0.14, 0.14),      # haunch, inside the body's outline
    (0.13, 0.47, 0.62, 0.08, 0.15, 0.12),       # thigh, stifle in front
    (0.15, 0.53, 0.48, 0.055, 0.07, 0.075),     # gaskin
    (0.15, 0.575, 0.38, 0.045, 0.04, 0.05),     # hock
    (0.15, 0.57, 0.15, 0.04, 0.04, 0.038),      # cannon
    (0.15, 0.565, 0.07, 0.038, 0.04, 0.035),    # fetlock
    (0.15, 0.56, 0.035, 0.036, 0.045, 0.035),   # pastern
    (0.15, 0.555, 0.0, 0.04, 0.055, 0.035),     # hoof
]
FAR_HIND = (0, 1, 2, 3, 4, 7, 8)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # the far legs step forward, as painted; side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (-0.11, 2.0)) if fore else ((0.0, 1.0) if side < 0 else (-0.25, 1.0))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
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

    def col(c, i, j):
        if i >= n - 2:
            return HOOF
        body_c = body_colour(np.array([c[0], max(c[1], 0.80), c[2]]))
        low = mix(LEG_LOW, LEG, smooth(0.10, 0.35, c[1]))
        return mix(low, body_c, smooth(0.50, 0.70, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, arching back, then hanging to a dark tuft."""
    path = [(0, 0.97, 0.57), (0, 0.95, 0.63), (0, 0.88, 0.66), (0, 0.76, 0.665), (0, 0.64, 0.67)]
    widths = (0.035, 0.03, 0.022, 0.02, 0.035)
    if level:
        path, widths = [path[i] for i in (0, 2, 4)], [widths[i] for i in (0, 2, 4)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else COAT, start="flat", end=(0, 0.52, 0.675),
         organic=0.5 * ORGANIC, seed=5)


# ------------------------------------------------------------------ horns


def blade(m, pts, sizes, sides, tip_len, col, tip_col):
    """A tapered tube (sizes: front-to-back and side half-widths per point),
    closed in a point; pale at the base, dark at the tip."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        fb = unit(np.array([0.0, 0.0, 1.0]) - t * t[2])
        lat = unit(np.cross(t, fb))
        rings.append(place(p, lat, fb, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(col, tip_col, smooth(n - 2.0, n - 1.0, i)), start=pts[0] - fr[0][0] * 0.01,
         end=pts[-1] + fr[-1][0] * tip_len)


def horns(m, level, side):
    """Nubs on top of the crown, pointing up."""
    s = np.array([side, 1.0, 1.0])
    beam = [(0.10, 1.06, -0.69), (0.115, 1.095, -0.70), (0.12, 1.12, -0.71)]
    sizes = [(0.022, 0.022), (0.016, 0.016), (0.009, 0.009)]
    blade(m, [s * np.array(p) for p in beam], sizes, 5 if level == 0 else 4, 0.012, HORN, HORN_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows toward the head, so it looks at something."""
    pivot = np.array([0.0, 0.95, -0.45])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.45, -0.62, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (the bison's, through bison_female): bone, parent, joint in
# metres on the rest pose (standing square, head forward), and how far past
# the joint the surface blends from the parent's turn into the bone's own.
# Ear joints are worked out in build(). Joints are at the traced size; build()
# applies SCALE.
# Grazing (motors.rs graze) drops the neck 1.3 rad. The neck joint sits 0.4 m
# behind and below the head joint, 45 degrees up, so after the turn the neck
# slopes 30 degrees down from the withers and the head joint ends 0.48 m up,
# just before the chest; the head then hangs about vertical, the muzzle on the
# grass (the game draws a calf's head 1.15 times larger, about its joint).
# With the joint lower and further back the neck came out level and its end
# showed above the hanging head; further forward it bunched. The calf shares
# the bison's rig with its voxel relatives, so these go in the mesh file.
FEED = dict(feed_head=-0.10, feed_crouch=0.04)

BONES = [
    ("body", None, (0.0, 0.75, 0.05), 0.0),
    ("neck", "body", (0.0, 0.68, -0.32), 0.35),
    ("head", "neck", (0.0, 0.96, -0.60), 0.12),  # the back of the head bends with the neck
    ("leg_fl", "body", (-0.13, 0.78, -0.30), 0.12),
    ("leg_fl_low", "leg_fl", (-0.12, 0.27, -0.255), 0.05),
    ("leg_fr", "body", (0.13, 0.78, -0.30), 0.12),
    ("leg_fr_low", "leg_fr", (0.12, 0.27, -0.255), 0.05),
    ("leg_hl", "body", (-0.15, 0.78, 0.46), 0.12),
    ("leg_hl_low", "leg_hl", (-0.15, 0.38, 0.575), 0.05),
    ("leg_hr", "body", (0.15, 0.78, 0.46), 0.12),
    ("leg_hr_low", "leg_hr", (0.15, 0.38, 0.575), 0.05),
    ("tail", "body", (0.0, 0.96, 0.58), 0.04),
]


def build(level=0, head_turn=0.0, antlers=True, shape=None, rest=False):
    sh = dict(SHAPE, **(shape or {}))
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    beard(m, level)
    bases = {}
    for side in (-1, 1):
        # The bison rig has no ear bones, and the game draws only the parts
        # its rig names, so the ears ride on the head.
        m.tag = "head:rigid"
        ear(m, level, side)
    ne = m.nv
    m.tag = "head:rigid"
    if antlers:  # the horn nubs (the name keeps the shared build() signature)
        for side in (-1, 1):
            horns(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "tail"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, ne), antler=(ne, n2), legs=(n2, len(V)))
    V[:n0, 1] = 0.80 + (V[:n0, 1] - 0.80) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.20) + np.array([0, 0.10, 0])
    V[n1:ne] = head_xf(V[n1:ne])
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: head_xf(b) * SCALE for k, b in bases.items()})
    a2 = head_xf(anchor)
    V[ne:n2] = a2 + (V[ne:n2] - anchor) * np.array([sh["rack_w"], sh["rack_h"], sh["rack_h"]])
    off = np.array([0.0, sh["hy"], sh["hz"]])
    V[n1:n2] += off
    for i in range(n0, n1):
        V[i] += off * smooth(-0.45, -0.62, V[i, 2])
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"], at=0.50)
    return V * sh["scale"] * SCALE, T, C



# ------------------------------------------------------------------ hair cards
# The bull's layout (bison.bison_hair) on the calf's mesh, short and woolly:
# a shaggy front to behind the shoulder, a short coat back to the rump, a
# small chin tuft and topknot, the tail's dark tuft. k is the calf's trace
# against the bull's (1.6 m against 2.8 m nose to rump).
import bison as _bull  # noqa: E402

HAIR_ROOT = (CHEST, mix(CHEST, BELLY, 0.5), CHIN)
HAIR_TIP = (COAT, RUMP, NECK_TOP, mix(COAT, CROWN, 0.5))
FEATHERS, _SIDES = _bull.bison_hair(sys.modules[__name__], k=1.6 / 2.8, root=HAIR_ROOT, tip=HAIR_TIP, seed=13,
                                    mane=0.6, chaps=0.5, beard=0.45, topknot=0.6, wool=0.8)


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

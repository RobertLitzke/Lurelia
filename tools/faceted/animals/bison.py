"""Bison bull, traced from refs/bison_sheet.jpg (the user's four-view sheet).

Started from the pronghorn (pronghorn.py): the same parts, tables and rig
layout. Traced from the side panel at 2.8 m nose to rump, which puts the
hump at 2.03 m, a big bull. Widths from the front panel (scaled so its hump
matches the side's) and the top panel. A bison in place of an antelope: a
hump that narrows to a ridge, a big head hung low on a bent axis so the nose
faces forward, a beard, a shaggy mane and forearms over the front half, short
hook horns, and a tail with a tuft hanging to the hocks.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bison"
TITLE = "Bison"
GAME_CREATURE = "bison"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.80, -1.75)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/bison_sheet.jpg", crop=(1440, 120, 2420, 775), nose_px=40, rump_px=885,
                 ground_px=651, nose_z=-1.70, length=2.8, floor_cut=612),
}

# The voxel bison stands 2.6 m at the hump; the user asked for the same size.
SCALE = 1.28
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(102, 76, 60)       # the barrel and hindquarters
COAT_LOW = rgb(84, 60, 46)    # belly and lower flank
RUMP = rgb(128, 96, 74)      # the light top of the hindquarters
HUMP = rgb(160, 120, 84)      # the sunlit top of the hump and mane
MANE = rgb(112, 76, 52)       # the shoulder mane
MANE_DARK = rgb(64, 48, 38)   # lower mane, chest, forearm chaps, beard
CROWN = rgb(98, 64, 46)       # the woolly forehead and crown
FACE = rgb(68, 48, 38)
NOSE_PAD = rgb(112, 98, 92)
NOSE = rgb(30, 24, 22)
LEG = rgb(84, 60, 44)
LEG_LOW = rgb(96, 70, 52)
HOOF = rgb(62, 54, 46)
HORN = rgb(168, 156, 136)
HORN_TIP = rgb(58, 50, 44)
EAR_IN = rgb(52, 38, 30)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel, ridge (1: the hump's narrow top, 0: a broad back)
    (-0.88, 1.96, 0.68, 0.33, 0.50, 1.0),   # chest front, under the mane
    (-0.78, 2.01, 0.61, 0.42, 0.45, 1.0),
    (-0.62, 2.03, 0.60, 0.45, 0.42, 1.0),   # over the forelegs: the hump's peak
    (-0.42, 2.03, 0.64, 0.47, 0.45, 0.9),
    (-0.22, 1.98, 0.71, 0.45, 0.50, 0.7),   # behind the shoulder
    (0.00, 1.90, 0.73, 0.43, 0.55, 0.4),    # where the mane ends
    (0.22, 1.80, 0.70, 0.43, 0.58, 0.2),    # barrel
    (0.42, 1.75, 0.74, 0.39, 0.55, 0.1),    # flank
    (0.62, 1.71, 0.80, 0.36, 0.50, 0.1),    # under the haunch mass
    (0.82, 1.68, 0.90, 0.34, 0.48, 0.1),
    (0.97, 1.61, 0.98, 0.30, 0.48, 0.1),
    (1.06, 1.54, 1.04, 0.22, 0.50, 0.1),
    (1.10, 1.46, 1.12, 0.10, 0.55, 0.1),    # back of the rump
]
FAR_BODY = (0, 2, 4, 6, 8, 10, 12)


def section(top, bot, w, keel, ridge, level):
    """Half-profile, spine to belly. ridge narrows the top to the hump's
    rounded peak (the front panel); at 0 the back is broad and flat."""
    d = top - bot
    flat = [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
            (0.90 * w, top - 0.70 * d), (keel * w, top - 0.90 * d), (0, bot)]
    hump = [(0, top), (0.42 * w, top - 0.07 * d), (0.74 * w, top - 0.25 * d), (0.96 * w, top - 0.46 * d),
            (w, top - 0.62 * d), (keel * w, top - 0.90 * d), (0, bot)]
    pts = [((1 - ridge) * a[0] + ridge * b[0], (1 - ridge) * a[1] + ridge * b[1]) for a, b in zip(flat, hump)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def mane_z(y):
    """The back edge of the shoulder mane: from behind the hump down and
    forward to the elbow, as painted."""
    return float(np.interp(y, [0.6, 1.0, 1.5, 2.0], [-0.34, -0.26, -0.12, 0.02]))


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT_LOW, COAT, smooth(0.85, 1.25, y))
    col = mix(col, RUMP, smooth(1.45, 1.65, y) * smooth(0.30, 0.70, z))
    # the mane over the front half, light on top, dark underneath
    mane = mix(MANE_DARK, MANE, smooth(0.95, 1.45, y))
    mane = mix(mane, HUMP, smooth(1.70, 1.95, y))
    col = mix(col, mane, smooth(mane_z(y) + 0.03, mane_z(y) - 0.03, z))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, r, level))])
             for z, top, bot, w, k, r in rows]
    skin(m, rings, body_colour, start=(0, 1.45, -0.98), end=(0, 1.30, 1.12), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: the short neck under the mane, hump front to the back of the head
    (-0.80, 1.90, 0.80, 0.26),  # starts inside the chest
    (-0.95, 1.95, 0.76, 0.37),
    (-1.04, 1.90, 0.84, 0.36),
    (-1.13, 1.84, 0.98, 0.33),
    (-1.20, 1.80, 1.10, 0.29),  # runs into the back of the head
]
FAR_NECK = (0, 2, 4)


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in FAR_NECK]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        x, y, z = c
        col = mix(MANE_DARK, MANE, smooth(1.05, 1.55, y))
        return mix(col, HUMP, 0.6 * smooth(1.75, 1.92, y))

    skin(m, rings, col, start="flat", end=(0, 1.52, -1.40), jitter=0.012 if level == 0 else 0.008, seed=1,
         organic=ORGANIC)


# The head hangs low: its axis runs steeply down and forward from the crown
# to the nose, so the woolly forehead is the front of the face and the nose
# pad sits at its bottom, the chin just under it.
HEAD_AXIS = np.array([(0.0, 1.62, -1.15), (0.0, 1.13, -1.68)])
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
    flat squares the top into a broad flat plane with an edge at the brow:
    the bison's face between the eyes."""
    pts = [(0, a), ((0.45 + 0.25 * flat) * w, (0.97 + 0.03 * flat) * a), (brow * w, (0.72 + 0.20 * flat) * a),
           (w, (0.22 + 0.13 * flat) * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. The crown
# is the woolly topknot (s 0.15-0.3); the eye sits on the axis (s 0.44); the
# forehead's bangs bulge forward over the nose (s 0.72-0.82).


HEAD = [  # in metres, from the side view's columns and the front panel's half-widths
    (0.00, (0.29, 0.34, 0.22, 0.85, 0.80)),
    (0.15, (0.30, 0.38, 0.24, 0.95, 0.85)),
    (0.30, (0.29, 0.38, 0.24, 1.00, 0.88)),
    (0.44, (0.25, 0.35, 0.24, 1.06, 0.88)),
    (0.60, (0.20, 0.30, 0.23, 0.98, 0.86)),
    (0.72, (0.16, 0.25, 0.21, 0.94, 0.86)),
    (0.82, (0.135, 0.17, 0.19, 0.92, 0.88)),
    (0.90, (0.12, 0.09, 0.17, 0.90, 0.88)),
    (0.96, (0.105, 0.04, 0.15, 0.88, 0.85)),
]
FAR_HEAD = (0, 2, 3, 5, 6, 8)


# How flat each face row is across the top (head_half's flat): the forehead
# and face between the eyes, from the front panel; the crown stays round.
FLAT = {0.30: 0.4, 0.44: 1.0, 0.60: 1.0, 0.72: 1.0, 0.82: 0.8, 0.90: 0.5}


EYE_S = 0.44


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
            return NOSE_PAD  # the front of the pad
        s = ss[max(i, 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.88:  # the pad's sides, a dark mouth under it, the chin
            return NOSE_PAD if p <= 5 else (NOSE if p == 6 else MANE_DARK)
        if s >= 0.80 and 3 <= p <= 5:
            return mix(FACE, NOSE_PAD, 0.5)  # the upper lip
        if p >= 6:
            return MANE_DARK  # under the jaw, into the beard
        if p <= 3:  # the woolly crown and forehead, darker below the eyes, a ragged edge facet by facet
            sc = float((np.asarray(c) - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK)) / float(np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
            return mix(CROWN, FACE, smooth(0.50, 0.58, sc))
        return FACE

    skin(m, rings, col, start=head_at(0.0) + np.array([0, 0.02, 0.10]), end=head_at(1.0) - fr[-1][2] * 0.05 + fr[-1][0] * 0.01,
         jitter=0.006 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = head_frame(EYE_S, 0.02)
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.75 + v * 0.45 - t * 0.15)  # on the face's corner, looking forward
        c0 = head_at(EYE_S) + v * 0.07  # at the edge of the flat face, under the crown
        c, n = surface_hit(HV, HT, c0 + look * 0.5, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.042, y * 0.026 - 0.005 * max(0.0, x)))

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.006, sink=0.003, depth=0.006)
        skin(m, [outer, lid], lambda *_: FACE * 0.7)
        skin(m, [lid], lambda *_: NOSE * 0.8, end=ball)

    # Nostrils: slits cut into the front corners of the nose pad.
    tn, un, vn = head_frame(0.96, 0.03)
    for side in (-1, 1):
        c0 = head_at(0.97) + un * side * 0.042 - vn * 0.035
        c, n = surface_hit(HV, HT, c0 + tn * 0.3, -tn)
        o = unit(n * 0.6 + un * side * 0.2 + tn * 0.2)
        along = unit(vn * 0.85 + un * side * 0.35)
        across = unit(np.cross(o, along))
        sl = [c + along * 0.03 * math.cos(q * 2 * math.pi / 5) + across * 0.012 * math.sin(q * 2 * math.pi / 5) + o * 0.003
              for q in range(5)]
        skin(m, [np.array(sl)], lambda *_: NOSE, end=c + o * 0.002)
    return t, u, v


# The beard in slices that slope up to the throat: the front edge (y, z), the
# back edge (y, z), half-width. The front edge runs from the chin down and back
# to the point; the back edge rises from the point into the throat, so no gap
# opens under the jaw.
BEARD = [
    ((1.08, -1.57), (1.32, -1.16), 0.13),  # inside the chin and the throat
    ((0.97, -1.49), (1.06, -1.24), 0.10),
    ((0.86, -1.42), (0.90, -1.31), 0.06),
]
BEARD_TIP = (0.0, 0.76, -1.37)


def beard(m, level):
    """A wedge hanging from the chin and jaw to a point, as in the side and front panels."""
    rows = BEARD if level == 0 else [BEARD[0], BEARD[2]]
    rings = []
    for (yf, zf), (yb, zb), w in rows:
        f, b = np.array([0.0, yf, zf]), np.array([0.0, yb, zb])
        mid, h = (f + b) / 2, (b - f) / 2
        rings.append(np.array([mid - h * math.cos(a) + np.array([w * math.sin(a), 0, 0])
                               for a in np.linspace(0, 2 * math.pi, 7)[:-1]]))
    skin(m, rings, lambda c, i, j: MANE_DARK * (0.9 if i else 1.0), start="flat", end=BEARD_TIP,
         organic=0.5 * ORGANIC, seed=7)


def ear(m, level, side):
    t, u, v = head_frame(0.12)
    base = head_at(0.07) + u * side * 0.22 - v * 0.10
    axis = unit(u * side * 0.90 + UP * 0.05 + np.array([0.0, 0.0, 0.30]))  # out, a little back
    across = unit(np.cross(axis, unit(t + v * 0.3)))
    face = unit(np.cross(across, axis))
    if face @ (-t) < 0:
        face = -face
    L = 0.15
    rows = [(0.0, 0.035, 0.02), (0.45, 0.05, 0.02), (0.9, 0.02, 0.01)]
    if level:
        rows = [rows[0], rows[2]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and i >= 1 else CROWN

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore and the far hind step forward (leg()).
# The forelegs wear the mane's long hair (chaps) down to just above the knee.


FORE = [
    (0.18, -0.45, 1.70, 0.07, 0.12, 0.12),      # top of the shoulder blade
    (0.28, -0.55, 1.30, 0.12, 0.28, 0.24),      # shoulder mass, under the mane
    (0.27, -0.53, 0.95, 0.15, 0.25, 0.22),      # upper arm in the mane
    (0.24, -0.50, 0.68, 0.14, 0.23, 0.23),      # the chaps over the forearm
    (0.21, -0.50, 0.42, 0.10, 0.16, 0.18),      # the chaps' ragged hem
    (0.20, -0.53, 0.32, 0.055, 0.06, 0.06),     # knee
    (0.20, -0.54, 0.11, 0.05, 0.065, 0.06),     # fetlock
    (0.20, -0.545, 0.05, 0.05, 0.07, 0.05),     # pastern
    (0.20, -0.55, 0.0, 0.055, 0.09, 0.05),      # hoof
]
FAR_FORE = (0, 1, 3, 4, 5, 6, 8)


HIND = [
    (0.20, 0.75, 1.50, 0.08, 0.15, 0.15),       # hip
    (0.29, 0.80, 1.15, 0.12, 0.27, 0.26),       # haunch
    (0.29, 0.84, 0.86, 0.11, 0.28, 0.22),       # thigh, stifle in front
    (0.25, 0.99, 0.60, 0.075, 0.12, 0.12),      # gaskin
    (0.24, 1.02, 0.47, 0.06, 0.08, 0.085),      # hock
    (0.24, 1.01, 0.12, 0.05, 0.06, 0.055),      # fetlock
    (0.24, 1.00, 0.05, 0.05, 0.07, 0.05),       # pastern
    (0.24, 0.995, 0.0, 0.055, 0.09, 0.05),      # hoof
]
FAR_HIND = (0, 1, 2, 3, 4, 5, 7)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # the far legs step forward, as painted; side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (-0.20, 1.30)) if fore else ((0.0, 1.0) if side < 0 else (-0.40, 1.20))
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
        if fore and c[1] > 0.36:  # the chaps
            return body_colour(np.array([c[0], c[1], min(c[2], -0.40)]))
        body_c = body_colour(np.array([c[0], max(c[1], 1.0), c[2]]))
        low = mix(LEG_LOW, LEG, smooth(0.15, 0.40, c[1]))
        return mix(low, body_c, smooth(0.70, 0.95, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, arching back, then hanging to a tuft by the hocks."""
    path = [(0, 1.50, 1.04), (0, 1.46, 1.13), (0, 1.30, 1.18), (0, 1.06, 1.19), (0, 0.90, 1.20)]
    widths = (0.05, 0.04, 0.03, 0.03, 0.06)
    if level:
        path, widths = [path[i] for i in (0, 2, 4)], [widths[i] for i in (0, 2, 4)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: MANE_DARK if i >= n - 1 else COAT, start="flat", end=(0, 0.74, 1.19),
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
    skin(m, rings, lambda c, i, j: mix(col, tip_col, smooth(n - 3.0, n - 1.0, i)), start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * tip_len)


def horns(m, level, side):
    """A short horn from the side of the crown: out, then up, the tip turning in."""
    s = np.array([side, 1.0, 1.0])
    beam = [(0.22, 1.60, -1.17), (0.33, 1.61, -1.22), (0.41, 1.66, -1.28), (0.44, 1.74, -1.31),
            (0.42, 1.83, -1.29), (0.37, 1.89, -1.23)]
    sizes = [(0.055, 0.055), (0.05, 0.05), (0.042, 0.042), (0.034, 0.034), (0.025, 0.025), (0.015, 0.015)]
    if level:
        keep = (0, 2, 4, 5)
        beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    blade(m, [s * np.array(p) for p in beam], sizes, 5 if level == 0 else 4, 0.03, HORN, HORN_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.30, -0.80])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.85, -1.10, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bison.json): bone, parent, joint in
# metres on the rest pose (standing square, head forward), and how far past
# the joint the surface blends from the parent's turn into the bone's own.
# Ear joints are worked out in build(). Joints are at the traced size; build()
# applies SCALE.
# Grazing (motors.rs graze) drops the neck 1.3 rad. The head hangs below its
# neck, so it lifts back 0.5 on it and ends with the forehead to the front and
# the muzzle on the grass, as a bison grazes. The cow, aurochs and the rest
# share the bison's rig and keep its numbers: these go in the mesh file.
FEED = dict(feed_head=-0.48, feed_crouch=0.05)

BONES = [
    ("body", None, (0.0, 1.20, 0.10), 0.0),
    ("neck", "body", (0.0, 1.18, -0.59), 0.70),  # the 1.3 rad graze turn carries the head joint to 0.8 m, before the chest
    ("head", "neck", (0.0, 1.62, -1.10), 0.10),
    ("leg_fl", "body", (-0.22, 1.20, -0.52), 0.18),
    ("leg_fl_low", "leg_fl", (-0.20, 0.36, -0.53), 0.07),
    ("leg_fr", "body", (0.22, 1.20, -0.52), 0.18),
    ("leg_fr_low", "leg_fr", (0.20, 0.36, -0.53), 0.07),
    ("leg_hl", "body", (-0.24, 1.20, 0.84), 0.18),
    ("leg_hl_low", "leg_hl", (-0.24, 0.50, 1.02), 0.07),
    ("leg_hr", "body", (0.24, 1.20, 0.84), 0.18),
    ("leg_hr_low", "leg_hr", (0.24, 0.50, 1.02), 0.07),
    ("tail", "body", (0.0, 1.48, 1.08), 0.05),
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
    if antlers:  # the horns (the name keeps the shared build() signature)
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
    V[:n0, 1] = 1.30 + (V[:n0, 1] - 1.30) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.20) + np.array([0, 0.15, 0])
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
        V[i] += off * smooth(-0.85, -1.10, V[i, 2])
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"], at=0.75)
    return V * sh["scale"] * SCALE, T, C



# ------------------------------------------------------------------ hair cards
# Shaggy hair as sprite cards (2026-12-17, after the mammoth's): the
# engine draws each as five wavy strands, dark at the root and lighter at the
# tip, near level only (scene.wgsl `fs_entity_feather`). hair.py casts each
# base onto the rest mesh and puts the card on the bone that skin is tagged
# to. The mane is a full coat, not separate locks: a short dense under-layer
# laid close along the skin in overlapping rows, then longer locks over it
# that fall down the shoulders and hang from the chest and throat. A beard
# hangs from the chin, a topknot of wool stands on the crown between the
# horns and falls over the forehead, the forelegs wear long chaps down to
# the knee, and a tassel hangs from the tail. The back half stays short.
# bison_female and bison_juvenile call bison_hair with their own module.


def bison_hair(mod, k=1.0, root=None, tip=None, seed=11, mane=1.0, chaps=1.0, beard=1.0, topknot=1.0,
               edge=None, wool=0.0):
    """Hair cards for a bison module (bull, cow or calf): k scales every
    length and width (the trace's size against the bull's), mane, chaps,
    beard and topknot scale those lengths again, edge(y) is the mane's back
    edge (the module's mane_z), wool > 0 gives the calf's short coat back to
    the rump. root and tip are the darker and lighter palettes."""
    import hair
    coat = hair.Coat(mod, seed=seed, skip=("antler",), sink=0.03 * k, ground=0.06 * k)
    J = coat.J
    edge = edge or getattr(mod, "mane_z", None)
    rows = sorted([(z, t, b) for z, t, b, *_ in mod.BODY] + [(z, t, b) for z, t, b, _ in mod.NECK if z < mod.BODY[0][0]])
    zs, tops, bots = (np.array(c) for c in zip(*rows))
    top_at = lambda z: float(np.interp(z, zs, tops))  # noqa: E731
    bot_at = lambda z: float(np.interp(z, zs, bots))  # noqa: E731
    mid = lambda z: (top_at(z) + bot_at(z)) / 2  # noqa: E731
    z_front = float(min(zs)) - 0.02
    hx, hz = J["head"][1], J["head"][2]  # the head joint, high at the back of the skull
    hip_y = float(np.mean([J[b][1] for b in J if b.startswith("leg_") and not b.endswith("_low")]))
    lo_y, hi_y = float(min(bots)), float(max(tops))
    span = hi_y - lo_y
    fore_up = {b for b in J if b.startswith("leg_f") and not b.endswith("_low")}
    trunk = {"body", "neck"} | fore_up
    pal_lo = lambda h: root if h < lo_y + 0.55 * span else tip  # noqa: E731
    if edge is None:  # the calf: the shaggy front reaches back to behind the shoulder
        zf = float(np.mean([J[b][2] for b in fore_up]))
        edge = lambda y: zf + 0.16 * k + 0.10 * k * (y - lo_y) / span  # noqa: E731

    def in_mane(p, slack=0.0):
        return p[2] < edge(p[1]) + slack + coat.r(-0.04, 0.04) * k

    def under(p, n, bone):  # the short dense layer, laid close
        if bone not in trunk and bone != "head":
            return None
        if bone == "head" and p[2] < hz - 0.08 * k:
            return None
        if not in_mane(p):
            return None
        up = (p[1] - lo_y) / span
        return dict(ln=(0.22 + 0.08 * up) * k * mane, w=0.26 * k, col=pal_lo(p[1]), lean=(0.0, -1.0, 0.55),
                    out_k=0.28, twist=0.15, flat=True, sink=0.012 * k)

    def over(p, n, bone):  # the long locks: lying back on the hump, falling down the sides, hanging below
        if bone not in trunk and bone != "head":
            return None
        if bone == "head" and p[2] < hz - 0.06 * k:
            return None
        if not in_mane(p, -0.03 * k):
            return None
        up = (p[1] - lo_y) / span
        if n[1] > 0.6:  # the top of the hump: shaggy wool lying back
            return dict(ln=0.30 * k * mane, w=0.26 * k, col=tip, lean=(n[0] * 0.8, -0.3, 1.0), out_k=0.2, flat=True,
                        sink=0.02 * k)
        if n[1] < -0.35:  # under the chest and throat: hanging straight down
            return dict(ln=0.40 * k * mane, w=0.22 * k, col=root, lean=(0.0, -1.0, 0.15), out_k=0.0, twist=1.0)
        ln = (0.48 - 0.12 * up) * k * mane
        return dict(ln=ln, w=0.26 * k, col=pal_lo(p[1]), lean=(n[0] * 0.15, -1.0, 0.25), out_k=0.22, sink=0.025 * k)

    zmane = np.arange(z_front, edge(hi_y) + 0.06 * k, 0.075 * k)
    coat.sweep([(0.0, mid(z), z) for z in zmane], np.arange(-168.0, 168.1, 12.0), under, jit=0.025 * k)
    coat.sweep([(0.0, mid(z), z) for z in zmane + 0.035 * k], np.arange(-170.0, 170.1, 15.0), over, jit=0.03 * k)
    # the front of the hump and the crest, which rays round the body meet edge-on: from ahead and above
    crest = np.array([0.0, hi_y - 0.15 * k, z_front + 0.25 * k])
    coat.grid((0.0, -0.55, 1.0), crest, 0.45 * k, 0.30 * k, 0.055 * k, under)
    coat.grid((0.0, -0.55, 1.0), crest, 0.45 * k, 0.30 * k, 0.10 * k, over)
    # the front of the hump under the neck's skin, which a grazing neck uncovers
    coat.hide("neck", "head")
    coat.sweep([(0.0, mid(z), z) for z in np.arange(z_front + 0.02, z_front + 0.40 * k, 0.06 * k)],
               np.arange(-100.0, 100.1, 12.0), under, jit=0.02 * k)
    coat.hide()
    # the neck between the hump and the head, where the body table doesn't reach
    for z in np.arange(z_front, hz + 0.02 * k, -0.06 * k):
        coat.sweep([(0.0, mid(z_front), z)], np.arange(-150.0, 150.1, 15.0), over, jit=0.02 * k)
    if wool:  # the calf: a short coat over the rest of the body
        def short(p, n, bone):
            if bone not in {"body"} or in_mane(p, 0.05 * k):
                return None
            return dict(ln=0.15 * k * wool, w=0.22 * k, col=tip if n[1] > 0.3 else root, lean=(0.0, -0.6, 1.0),
                        out_k=0.35, twist=0.2, flat=True, sink=0.008 * k)
        coat.sweep([(0.0, mid(z), z) for z in np.arange(edge(lo_y), max(zs), 0.09 * k)], np.arange(-160.0, 160.1, 16.0),
                   short, jit=0.03 * k)
    # wool over the back of the skull, the cheeks and the forehead, clear of the eyes
    ha = mod.HEAD_AXIS

    def wool_head(p, n, bone):
        if bone != "head" or not coat.clear(p, 0.10 * k) or n[1] < -0.5:
            return None
        return dict(ln=0.16 * k * topknot, w=0.16 * k, col=tip if n[1] > 0.2 else root, lean=(n[0] * 0.3, -1.0, 0.2),
                    out_k=0.3, twist=0.5, flat=True, sink=0.012 * k)
    for s_ in np.arange(0.05, 0.62, 0.07):
        c = np.array([np.interp(s_, np.linspace(0, 1, len(ha)), ha[:, q]) for q in range(3)])
        coat.sweep([c], np.arange(-130.0, 130.1, 20.0), wool_head, jit=0.0)
    fy = np.arange(float(ha[-1][1]) + 0.12 * k, float(ha[0][1]) + 0.05 * k, 0.05 * k)
    for x in np.arange(-0.24, 0.241, 0.06):
        for y in fy:
            coat.add((x * k, y + coat.r(-0.015, 0.015) * k, -4.0), (0.0, 0.0, 1.0), wool_head)
    # the beard: up from below onto the chin and the beard's wedge, hanging down
    if beard:
        bt = np.array(mod.BEARD_TIP)
        for x in (-0.09, -0.03, 0.03, 0.09):
            for z in np.arange(bt[2] - 0.20 * k, bt[2] + 0.16 * k, 0.05 * k):
                coat.add((x * k + coat.r(-0.02, 0.02) * k, -1.0, z), UP,
                         lambda p, n, bone: dict(ln=0.30 * k * beard, w=0.14 * k, col=root, lean=(p[0] * 0.5, -1.0, 0.1),
                                                 out_k=0.0, twist=1.2) if bone == "head" else None)
    # the topknot: wool standing on the crown between the horns, falling forward over the forehead
    if topknot:
        top_z = (hz - 0.30 * k, hz + 0.02 * k)
        for x in np.arange(-0.15, 0.151, 0.05):
            for z in np.arange(top_z[0], top_z[1], 0.05 * k):
                coat.add((x * k + coat.r(-0.015, 0.015) * k, 4.0, z), -UP,
                         lambda p, n, bone: dict(ln=0.20 * k * topknot, w=0.16 * k, col=tip, lean=(p[0] * 2.0, 0.7, -0.7),
                                                 out_k=0.6, twist=0.6) if bone == "head" else None)
    # the chaps: long hair down the forelegs to the knee, all round but the inside
    for b in sorted(fore_up):
        c = J[b]
        knee = J[b + "_low"][1]
        sx = 1.0 if c[0] > 0 else -1.0
        ang = [a for a in np.arange(-180.0, 180.0, 24.0) if math.sin(math.radians(a)) * sx > -0.55]

        def chap(p, n, bone, b=b):
            if bone != b:
                return None
            return dict(ln=0.30 * k * chaps, w=0.17 * k, col=root, lean=(0.0, -1.0, 0.1), out_k=0.12, twist=0.4)
        coat.sweep([(c[0], y, c[2]) for y in np.arange(knee + 0.08 * k, hip_y - 0.15 * k, 0.07 * k)], ang, chap,
                   axis="y", reach=1.0, jit=0.02 * k)
    # the tail's tassel, from its last rings
    tv = coat.V[[i for i, t in enumerate(coat.tags) if t.split(":")[0] == "tail"]]
    tipv = tv[np.argsort(tv[:, 1])[:6]].mean(0)
    for q in range(7):
        a = 2 * math.pi * q / 7
        o = np.array([math.cos(a), 0.0, math.sin(a)])
        h = tipv + UP * 0.12 * k + o * 0.02 * k
        coat.card(h, o, "tail", 0.24 * k, 0.09 * k, root, lean=(0.0, -1.0, 0.0), out_k=0.2, twist=0.0, sink=0.0)
    return coat.result()


HAIR_ROOT = (MANE_DARK, mix(MANE_DARK, MANE, 0.4), mix(MANE_DARK, FACE, 0.5))
HAIR_TIP = (MANE, mix(MANE, HUMP, 0.5), HUMP, mix(MANE, CROWN, 0.5))
FEATHERS, _SIDES = bison_hair(sys.modules[__name__], root=HAIR_ROOT, tip=HAIR_TIP)


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    import hair
    print(len(FEATHERS), "hair cards:", hair.counts(FEATHERS))

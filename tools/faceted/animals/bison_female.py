"""Bison cow, traced from refs/bison_female_sheet.jpg (the user's four-view sheet).

The bull's module (bison.py) with the body traced again from the cow's side
panel in the bull's units (2.8 m nose to rump), so the head, legs, rig and
graze numbers carry over: a lower, longer hump, a slimmer barrel, a lighter
mane and beard, and slim horns that curve up and in. SCALE puts her at 0.88 of
the bull, the voxel cow's ratio.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bison_female"
TITLE = "Bison cow"
GAME_CREATURE = "bison_female"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.58, -1.54)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/bison_female_sheet.jpg", crop=(1440, 140, 2420, 800), nose_px=45, rump_px=890,
                 ground_px=628, nose_z=-1.70, length=2.8, floor_cut=600),
}

# The voxel bison stands 2.6 m at the hump; the user asked for the same size.
SCALE = 1.28 * 0.88
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(128, 88, 60)  # the cow is warmer and lighter than the bull, as her sheet       # the barrel and hindquarters
COAT_LOW = rgb(92, 64, 46)    # belly and lower flank
RUMP = rgb(146, 104, 72)      # the light top of the hindquarters
HUMP = rgb(160, 120, 84)      # the sunlit top of the hump and mane
MANE = rgb(132, 94, 62)       # the shoulder mane
MANE_DARK = rgb(64, 48, 38)   # lower mane, chest, forearm chaps, beard
CROWN = rgb(108, 72, 50)       # the woolly forehead and crown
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


BODY = [  # z, top, bottom, half-width, keel, ridge: traced from the cow's side view, a lower, longer hump
    (-0.88, 1.88, 0.70, 0.30, 0.50, 1.0),   # chest front, under the mane
    (-0.78, 1.93, 0.62, 0.38, 0.45, 0.9),
    (-0.60, 1.95, 0.61, 0.41, 0.42, 0.8),   # over the forelegs
    (-0.40, 1.94, 0.64, 0.43, 0.45, 0.7),   # the hump's long top
    (-0.20, 1.91, 0.68, 0.42, 0.50, 0.5),   # behind the shoulder
    (0.00, 1.84, 0.69, 0.41, 0.55, 0.3),    # where the mane ends
    (0.22, 1.76, 0.64, 0.41, 0.58, 0.15),   # barrel
    (0.42, 1.72, 0.71, 0.37, 0.55, 0.1),    # flank
    (0.62, 1.70, 0.78, 0.34, 0.50, 0.1),    # under the haunch mass
    (0.82, 1.65, 0.88, 0.32, 0.48, 0.1),
    (0.96, 1.58, 0.96, 0.28, 0.48, 0.1),
    (1.05, 1.51, 1.03, 0.21, 0.50, 0.1),
    (1.10, 1.42, 1.12, 0.10, 0.55, 0.1),    # back of the rump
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
    mane = mix(mane, HUMP, smooth(1.65, 1.90, y))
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
    (-0.95, 1.88, 0.76, 0.34),
    (-1.04, 1.84, 0.82, 0.33),
    (-1.13, 1.79, 0.96, 0.30),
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
HEAD_AXIS = np.array([(0.0, 1.62, -1.18), (0.0, 1.18, -1.56), (0.0, 1.11, -1.71)])  # the muzzle turns forward, as her sheet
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


HEAD = [  # in metres: above from her side view cast square to the axis, widths from the front panel; a long face
    (0.00, (0.24, 0.20, 0.20, 0.85, 0.80)),   # behind the poll
    (0.12, (0.26, 0.33, 0.24, 0.95, 0.85)),   # the topknot, up between the horns
    (0.26, (0.255, 0.31, 0.26, 1.00, 0.90)),
    (0.40, (0.24, 0.26, 0.24, 1.05, 0.90)),   # the eyes, on the sides
    (0.52, (0.20, 0.22, 0.20, 1.00, 0.88)),
    (0.63, (0.165, 0.16, 0.16, 0.96, 0.88)),
    (0.74, (0.145, 0.12, 0.13, 0.94, 0.90)),  # the muzzle
    (0.84, (0.135, 0.09, 0.12, 0.94, 0.92)),
    (0.92, (0.14, 0.075, 0.11, 0.92, 0.90)),  # the nose pad, a little wider
    (0.98, (0.125, 0.05, 0.085, 0.90, 0.86)),
]
FAR_HEAD = (0, 1, 3, 5, 6, 8, 9)


# How flat each face row is across the top (head_half's flat): the forehead
# and face between the eyes, from the front panel; the crown stays round.
FLAT = {0.26: 0.2, 0.40: 0.5, 0.52: 0.6, 0.63: 0.6, 0.74: 0.5, 0.84: 0.4}


EYE_S = 0.40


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
        if s >= 0.90:  # the pad's sides, a dark mouth under it, the chin
            return NOSE_PAD if p <= 5 else (NOSE if p == 6 else MANE_DARK)
        if s >= 0.82 and 3 <= p <= 5:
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
        look = unit(u * side * 0.70 + v * 0.62 - t * 0.10)  # on the face's corners, seen from the front as on her sheet
        c0 = head_at(EYE_S) + v * 0.06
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
            ring.append((x * 0.05, y * 0.032 - 0.006 * max(0.0, x)))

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
    ((1.04, -1.60), (1.32, -1.18), 0.12),  # inside the chin and the throat
    ((0.99, -1.49), (1.08, -1.26), 0.09),  # a shorter beard than the bull's
    ((0.91, -1.43), (0.95, -1.33), 0.05),
]
BEARD_TIP = (0.0, 0.84, -1.38)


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
    base = head_at(0.22) + u * side * 0.22 + v * 0.02
    axis = unit(u * side * 0.92 - UP * 0.10 + np.array([0.0, 0.0, 0.20]))  # out sideways under the horn, as her front panel
    across = unit(np.cross(axis, unit(t + v * 0.3)))
    face = unit(np.cross(across, axis))
    if face @ (-t) < 0:
        face = -face
    L = 0.19
    rows = [(0.0, 0.04, 0.02), (0.45, 0.065, 0.022), (0.9, 0.025, 0.01)]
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
    """A slim horn from the side of the crown: out, then up, the tip turning in and back (the cow's, longer
    and thinner than the bull's)."""
    s = np.array([side, 1.0, 1.0])
    beam = [(0.22, 1.60, -1.17), (0.32, 1.61, -1.21), (0.39, 1.67, -1.26), (0.41, 1.76, -1.28),
            (0.38, 1.85, -1.25), (0.32, 1.91, -1.19)]
    sizes = [(0.045, 0.045), (0.04, 0.04), (0.033, 0.033), (0.026, 0.026), (0.019, 0.019), (0.011, 0.011)]
    if level:
        keep = (0, 2, 4, 5)
        beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    beam = [(x, y + 0.08, z - 0.07) for x, y, z in beam]  # on the crown's corners, above the eyes (her front panel)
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
# The bull's layout (bison.bison_hair) on her own mesh: a lighter mane, beard,
# chaps and topknot, in her warmer colours.
import bison as _bull  # noqa: E402

HAIR_ROOT = (MANE_DARK, mix(MANE_DARK, MANE, 0.45), mix(MANE_DARK, COAT_LOW, 0.5))
HAIR_TIP = (MANE, mix(MANE, HUMP, 0.5), mix(MANE, CROWN, 0.5), COAT)
FEATHERS, _SIDES = _bull.bison_hair(sys.modules[__name__], root=HAIR_ROOT, tip=HAIR_TIP, seed=12,
                                    mane=0.78, chaps=0.65, beard=0.7, topknot=0.8)


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

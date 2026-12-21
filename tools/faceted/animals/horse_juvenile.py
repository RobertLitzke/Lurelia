"""Foal (horse_juvenile), traced from refs/horse_juvenile_sheet.jpg (the user's four-view sheet).

Built from the horse (horse.py) on the same rig, every table traced again
from the sheet. The game draws a juvenile at 0.62 of its model, so the foal
is traced at the voxel foal model's size (2.2 m nose to buttock, 1.36 m in
game). Against the horse: legs long under a short, shallow body, a bigger
head on a shorter, more upright neck, big ears and eyes, an upright brush of
a mane instead of one lying over the neck, and a short fluffy tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "horse_juvenile"
TITLE = "Foal"
GAME_CREATURE = "horse_juvenile"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.70, -1.30)  # where views.py and compare.py aim their head shots (after SCALE)
# Traced at the voxel foal model's size (drawn at 0.62 in game); SCALE sets the size (overlay.py undoes it).
SCALE = 1.0
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body (the buttock, behind the tail), the
# ground line under the hooves. The sheet's panels share one scale.
REFS = {
    "side": dict(image="refs/horse_juvenile_sheet.jpg", crop=(1120, 40, 1740, 575), nose_px=25, rump_px=540,
                 ground_px=526, nose_z=-1.52, length=2.2, floor_cut=515, bg="rows"),
    "top": dict(image="refs/horse_juvenile_sheet.jpg", crop=(140, 740, 880, 960), nose_px=26, rump_px=645,
                mid_px=110, nose_z=-1.52, length=2.2, bg="rows"),
}


COAT = rgb(190, 134, 81)       # chestnut, lighter than the horse's
COAT_TOP = rgb(208, 154, 98)   # over the back, croup and shoulder
BELLY = rgb(170, 112, 66)
SHADE = rgb(170, 120, 80)      # forearms and gaskins
LOWLEG = rgb(150, 122, 98)     # the foal's grey-brown lower legs
FACE = rgb(186, 128, 76)
BLAZE = rgb(224, 190, 148)     # the pale stripe down the face
MUZZLE = rgb(74, 58, 50)       # dark grey muzzle
NOSE = rgb(42, 34, 30)         # nostrils, mouth line
MANE = rgb(198, 160, 116)      # flaxen brush
MANE_DARK = rgb(150, 112, 78)
HOOF = rgb(112, 94, 78)
TAIL_TOP = rgb(202, 166, 128)
TAIL_HAIR = rgb(170, 128, 92)
EAR_IN = rgb(70, 38, 24)
EAR_DARK = rgb(120, 80, 50)
LID = rgb(60, 40, 28)
EYE = rgb(14, 12, 11)
ACCENTS = [NOSE, LID, EYE, HOOF]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (2.2 m nose to buttock), widths from the top view
    (-0.88, 1.32, 1.10, 0.12, 0.45),   # chest front
    (-0.79, 1.52, 0.98, 0.22, 0.30),
    (-0.66, 1.62, 0.93, 0.245, 0.28),  # under the shoulder mass
    (-0.50, 1.62, 0.90, 0.25, 0.32),   # withers
    (-0.36, 1.57, 0.875, 0.26, 0.40),  # the girth, behind the elbow
    (-0.06, 1.52, 0.89, 0.29, 0.55),
    (0.20, 1.57, 0.97, 0.245, 0.48),   # flank hollow
    (0.36, 1.58, 1.02, 0.27, 0.45),    # under the haunch mass
    (0.56, 1.51, 1.12, 0.24, 0.42),
    (0.68, 1.45, 1.25, 0.13, 0.50),    # buttock
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad flat back with a narrow strip on
    the midline (the dorsal stripe), full upper ribs, sides that fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.14 * w, top - 0.006 * d), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d),
                (w, top - 0.45 * d), (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(BELLY, COAT, smooth(0.93, 1.10, y))
    col = mix(col, COAT_TOP, smooth(1.36, 1.52, y))
    # the shoulder and croup catch the light
    return mix(col, COAT_TOP, 0.35 * smooth(1.15, 1.35, y) * (smooth(-0.80, -0.65, z) * smooth(-0.40, -0.55, z)))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 8, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.21, -0.90), end=(0, 1.35, 0.71), jitter=0.005 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, mane


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view (the crest under the mane)
    (-0.46, 1.62, 0.95, 0.22),   # inside the shoulders
    (-0.60, 1.70, 0.93, 0.20),
    (-0.78, 1.82, 1.00, 0.165),
    (-0.88, 1.88, 1.24, 0.145),
    (-0.96, 1.92, 1.38, 0.135),
    (-1.04, 1.95, 1.49, 0.125),
    (-1.12, 1.99, 1.56, 0.115),  # up behind the poll, inside the head below
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.82), (w, a * 0.15), (w * 0.95, -b * 0.40), (w * 0.62, -b * 0.85), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3, 4, 6)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    zs = [z for z, *_ in NECK][::-1]
    crest = [t for _, t, _, _ in NECK][::-1]
    throat = [b for _, _, b, _ in NECK][::-1]

    def col(c, *_):
        hi, lo = np.interp(c[2], zs, crest), np.interp(c[2], zs, throat)
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        return mix(mix(COAT, BELLY, 0.25), COAT, smooth(0.05, 0.30, f))

    skin(m, rings, col, start="flat", end=(0, 1.80, -1.16), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


MANE_ROWS = [  # z, height of the brush above the crest, thickness: from the side view
    (-1.12, 0.05, 0.020),
    (-1.04, 0.08, 0.025),
    (-0.92, 0.10, 0.028),
    (-0.80, 0.10, 0.028),
    (-0.68, 0.09, 0.026),
    (-0.58, 0.06, 0.022),
    (-0.48, 0.02, 0.012),
]


def neck_side(z, y):
    """The neck's half-width at height y in the slice at z (neck_half's profile)."""
    zs = [r[0] for r in NECK][::-1]
    top, bot, w = (np.interp(z, zs, [r[k] for r in NECK][::-1]) for k in (1, 2, 3))
    a = (top - bot) / 2
    c = (top + bot) / 2
    d = (y - c) / a  # 1 at the crest
    return float(np.interp(-d, [-1.0, -0.82, -0.15, 0.40], [0.0, 0.62 * w, w, 0.95 * w])), top


def mane(m, level):
    """The foal's mane: a short upright brush along the crest, its top cut
    ragged from slice to slice, the lower edge sunk in the neck."""
    zs = [r[0] for r in MANE_ROWS]
    n = 9 if level == 0 else 6
    rings = []
    for i, z in enumerate(np.linspace(MANE_ROWS[0][0], MANE_ROWS[-1][0], n)):
        h, t = (np.interp(z, zs, [r[k] for r in MANE_ROWS]) for k in (1, 2))
        h *= (1.0 if i % 2 == 0 else 0.72) if level == 0 else 1.0  # ragged top
        _, crest = neck_side(z, 0.0)
        half = [(0.0, crest + h), (t * 0.6, crest + h * 0.6), (t, crest + 0.005), (t * 0.9, crest - 0.04),
                (0.0, crest - 0.05)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))

    def col(c, i, j):
        return mix(MANE, MANE_DARK, 0.5 if (i + j) % 3 == 0 else 0.0)  # light and shaded locks

    skin(m, rings, col, start="flat", end="flat", jitter=0.004 if level == 0 else 0.0, seed=9, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 1.78, -1.12])


HEAD_NOSE = np.array([0.0, 1.475, -1.52])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.55 * w, 0.97 * a), (brow * w, 0.70 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head (poll and throat latch to the nose tip): half-width, above
# the axis (the forehead and face), below it (the jaw), brow, jaw. The round
# cheek (s 0.1-0.3), the eye at s 0.22, then the long face to a deep muzzle
# with the lips under the nose.


HEAD = [  # in metres, each height cast square to the axis onto the side view's outline; widths
    # from the top and front views. The first row, behind the head joint,
    # carries the skull back to the poll between the ears.
    (-0.12, (0.120, 0.200, 0.220, 0.92, 0.95)),
    (0.02, (0.140, 0.210, 0.230, 0.92, 0.95)),
    (0.18, (0.150, 0.180, 0.220, 0.98, 1.00)),
    (0.32, (0.130, 0.155, 0.205, 0.96, 0.94)),
    (0.55, (0.100, 0.103, 0.168, 0.90, 0.88)),
    (0.78, (0.088, 0.066, 0.157, 0.92, 0.90)),
    (0.90, (0.080, 0.044, 0.150, 0.92, 0.88)),
    (0.975, (0.058, 0.022, 0.090, 0.92, 0.86)),
]


EYE_S = 0.18
EYE_R = 1.35  # a foal's eye against the horse's


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 5, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        s = ss[min(max(i, 0), len(ss) - 1)]
        if i >= len(rows) - 1:
            return MUZZLE
        low = (5 <= side_j <= half) if level == 0 else (4 <= side_j <= half)
        base = mix(FACE, mix(FACE, COAT, 0.5), smooth(0.2, 0.0, s))
        base = mix(base, MUZZLE, smooth(0.76, 0.88, s))
        if side_j == 0 and 0.10 <= s <= 0.84:
            base = BLAZE  # the blaze down the middle of the face
        if low and s >= 0.80:
            base = mix(MUZZLE, NOSE, 0.3)  # lips and chin
        if s >= 0.80 and side_j == lip - 1 and j < half + 3:
            return NOSE  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.24), end=head_at(1.0) - fr[-1][2] * 0.02, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond lid seated on the face around a black domed eye, under
    # the brow. Every point is cast onto the head's surface (kit.surface_hit).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.15 + v * 0.1)  # a horse's eyes look out to the side
        c0 = head_at(EYE_S) + v * (0.27 * a)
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
            # almond: pointed toward the nose, the front corner dropped
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.036 * EYE_R, (y * 0.023 - 0.006 * max(0.0, x)) * EYE_R))

        def on_face(x, y, lift):
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.2, -o)
            return (q if hit is None else hit) + o * lift

        outer = np.array([on_face(x, y, -0.002) for x, y in ring])
        iris = np.array([on_face(x * 0.78, y * 0.72, 0.004) for x, y in ring])
        skin(m, [outer, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=c + o * 0.013)  # a black domed eye

    # Nostrils: a flat dark diamond on each front corner of the muzzle,
    # slanting up and back, lifted just clear of the facets under it (points
    # cast one by one onto the faceted muzzle broke up into slivers).
    tn, un, vn = path_frames([head_at(0.90), head_at(0.97)])[0]
    for side in (-1, 1):
        o = unit(un * side * 0.55 + tn * 0.8)
        c, n = surface_hit(HV, HT, head_at(0.93) + un * side * 0.035 + vn * 0.035 + o * 0.2, -o)
        if c is None:
            continue
        along = unit(vn * 0.75 + un * side * 0.25 - tn * 0.2)  # the slit runs up and back
        along = unit(along - n * (along @ n))
        across = unit(np.cross(n, along))
        dia = [along * 0.032, across * 0.016, -along * 0.026, -across * 0.016]
        lift = 0.0015
        for d in dia + [q * 0.5 for q in dia]:
            h, _ = surface_hit(HV, HT, c + d + n * 0.1, -n)
            if h is not None:
                lift = max(lift, (h - c) @ n + 0.0015)
        skin(m, [np.array([c + d + n * lift for d in dia])], lambda *_: NOSE, end=c + n * lift)
    return t, u, v


EAR_BASE = np.array([0.075, 1.955, -1.13])


EAR_TIP = np.array([0.165, 2.13, -1.19])


def ear(m, level, side):
    """A long pointed ear, upright and a little out, cupped open to the front."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.35 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.15, 0.046, 0.034), (0.28, 0.058, 0.030), (0.62, 0.044, 0.021), (0.86, 0.019, 0.009)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # front edge, the hollow, the other front edge, the back
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (0, 1) and f < 0.8:
            return EAR_IN
        return mix(FACE, EAR_DARK, smooth(0.65, 0.9, f))

    skin(m, rings, col, start="flat", end=tip)


def forelock(m, level):
    """The forelock: a short tuft standing up between the ears."""
    at = np.array([0.0, 1.97, -1.15])
    dd = unit(UP * 0.85 + np.array([0.0, 0.0, -0.45]))
    L = 0.12
    horn(m, [at, at + dd * L * 0.5], 0.032, 0.022, 4 if level == 0 else 3, L * 0.5, MANE, tip_from=0.9,
         mid_col=MANE, tip_col=MANE)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs, standing square; in the painting the far fore steps
# back and the far hind forward (leg()). The shoulder and haunch masses are the
# top rows, standing proud of the body under them.


FORE = [
    (0.14, -0.55, 1.50, 0.050, 0.09, 0.09),   # top of the shoulder blade, under the mane
    (0.20, -0.66, 1.30, 0.085, 0.18, 0.16),   # shoulder mass
    (0.21, -0.72, 1.08, 0.085, 0.10, 0.16),   # point of the shoulder, upper arm
    (0.195, -0.64, 0.88, 0.080, 0.09, 0.10),  # elbow
    (0.17, -0.625, 0.52, 0.052, 0.065, 0.06),  # knee, knobbly
    (0.15, -0.65, 0.15, 0.042, 0.055, 0.050),  # fetlock
    (0.145, -0.68, 0.07, 0.046, 0.060, 0.045),  # coronet
    (0.145, -0.70, 0.0, 0.052, 0.070, 0.050),   # hoof sole
]


HIND = [
    (0.13, 0.40, 1.50, 0.05, 0.13, 0.13),     # hip
    (0.22, 0.44, 1.28, 0.10, 0.24, 0.24),     # haunch
    (0.22, 0.48, 1.06, 0.10, 0.19, 0.19),     # thigh
    (0.21, 0.53, 0.86, 0.085, 0.12, 0.11),    # stifle
    (0.20, 0.62, 0.72, 0.065, 0.07, 0.08),    # gaskin
    (0.19, 0.70, 0.56, 0.050, 0.07, 0.07),    # hock, pointed behind
    (0.185, 0.72, 0.15, 0.042, 0.05, 0.05),   # fetlock
    (0.185, 0.70, 0.07, 0.046, 0.055, 0.045),  # coronet
    (0.185, 0.69, 0.0, 0.052, 0.07, 0.050),   # hoof sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 6, 7) if fore else (0, 1, 3, 5, 6, 7, 8)
        rows = [rows[i] for i in keep]
    # side -1 is the left (-x), the near side in the side view; the far fore
    # stands back of the near one and the far hind well forward, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.25, 1.5)) if fore else ((0.0, 1.0) if side < 0 else (-0.37, 1.5))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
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
        body_c = body_colour(np.array([c[0], max(c[1], 1.12), c[2]]))
        col = mix(LOWLEG, SHADE, smooth(0.30, 0.60, c[1]))  # grey-brown below the knee and hock
        return mix(col, body_c, smooth(0.85, 1.10, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down the buttock to the end of the hair; lateral and fore-aft half-widths
    ((0.0, 1.46, 0.60), 0.045, 0.045),
    ((0.0, 1.50, 0.69), 0.065, 0.060),
    ((0.0, 1.38, 0.77), 0.085, 0.080),
    ((0.0, 1.20, 0.82), 0.095, 0.090),
    ((0.0, 1.04, 0.85), 0.080, 0.080),
    ((0.0, 0.95, 0.865), 0.050, 0.050),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 4, 5)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path)
    sides = 5
    rings = [place(p, u, v, poly(sides, w, d, math.pi / 2)) for p, (t, u, v), (_, w, d) in zip(path, fr, rows)]
    tip = (0.0, 0.88, 0.875)

    def col(c, *_):
        # short dun hair at the dock, long dark hair below
        return mix(TAIL_HAIR, TAIL_TOP, smooth(1.0, 1.42, c[1]))

    skin(m, rings, col, start="flat", end=tip, jitter=0.006 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the root of the neck, and the neck
    by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.30, -0.55])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.35, 1.85, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/horse_juvenile.json "rig", the horse's
# bones): bone, parent, joint in metres on the rest pose at the traced size
# (build() applies SCALE), and how far past the joint the surface blends.
# Grazing: the neck joint sits low in the chest, where the graze motor's
# 1.3 rad turn brings the head down ahead of the fore hooves; on its long legs
# the foal also lifts its head a little on the neck and crouches.
FEED = {"feed_head": -0.3, "feed_crouch": 0.08}

BONES = [
    ("body", None, (0.0, 1.20, 0.0), 0.0),
    ("neck", "body", (0.0, 1.05, -0.50), 0.18),
    ("head", "neck", (0.0, 1.78, -1.10), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.20, 1.20, -0.66), 0.16),
    ("leg_fl_low", "leg_fl", (-0.17, 0.52, -0.625), 0.06),
    ("leg_fr", "body", (0.20, 1.20, -0.66), 0.16),
    ("leg_fr_low", "leg_fr", (0.17, 0.52, -0.625), 0.06),
    ("leg_hl", "body", (-0.22, 1.20, 0.48), 0.16),
    ("leg_hl_low", "leg_hl", (-0.19, 0.56, 0.70), 0.06),
    ("leg_hr", "body", (0.22, 1.20, 0.48), 0.16),
    ("leg_hr_low", "leg_hr", (0.19, 0.56, 0.70), 0.06),
    ("tail", "body", (0.0, 1.46, 0.64), 0.05),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck", neck, ()), ("mane", "neck+head", mane, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,)), ("forelock", "head", forelock, ())]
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
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["forelock"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

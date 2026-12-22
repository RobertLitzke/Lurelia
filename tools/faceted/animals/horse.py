"""Horse, traced from refs/horse_sheet.jpg (the user's four-view sheet).

Started from the Przewalski's horse (przewalski.py) on the same rig: the same
parts and the sheet's same pose (far fore back, far hind forward), the tables
traced again from the side, top and front panels at 2.11 m nose to buttock
(1.47 m at the withers). Against the Przewalski's: longer legs, the head
carried higher on a more upright neck, a chestnut coat with a pale blaze and
a dark muzzle, a long flaxen mane lying over the near side of the neck, a
forelock, and a full tail hanging past the hocks.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "horse"
TITLE = "Horse"
GAME_CREATURE = "horse"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.52, -1.20)  # where views.py and compare.py aim their head shots (after SCALE)
# Traced at a real horse's size; SCALE sets the size in game (overlay.py undoes it).
SCALE = 1.0
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body (the buttock, behind the tail), the
# ground line under the hooves. The sheet's panels share one scale.
REFS = {
    "side": dict(image="refs/horse_sheet.jpg", crop=(1100, 50, 1780, 572), nose_px=23, rump_px=590,
                 ground_px=517, nose_z=-1.43, length=2.11, floor_cut=505),
    "top": dict(image="refs/horse_sheet.jpg", crop=(150, 730, 880, 940), nose_px=17, rump_px=655,
                mid_px=121, nose_z=-1.43, length=2.11, bg="rows"),
}


COAT = rgb(186, 126, 78)       # chestnut
COAT_TOP = rgb(202, 152, 104)  # lighter over the back, croup and shoulder
BELLY = rgb(168, 112, 70)      # the belly a little deeper
SHADE = rgb(160, 102, 62)      # the forearms, gaskins and lower legs
FACE = rgb(196, 138, 88)
BLAZE = rgb(230, 202, 160)     # the pale stripe down the face
MUZZLE = rgb(98, 78, 64)       # dark grey-brown muzzle
NOSE = rgb(48, 38, 32)         # nostrils, mouth line
MANE = rgb(168, 130, 92)       # flaxen-tan
MANE_DARK = rgb(124, 90, 66)   # the shaded locks
HOOF = rgb(96, 88, 82)
TAIL_TOP = rgb(176, 136, 98)
TAIL_HAIR = rgb(132, 96, 66)
EAR_IN = rgb(84, 50, 32)
EAR_DARK = rgb(110, 72, 46)
LID = rgb(60, 40, 28)
EYE = rgb(14, 12, 11)
ACCENTS = [NOSE, LID, EYE, HOOF]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (2.11 m nose to buttock), widths from the top view; they carve the muscle groups:
    (-0.78, 1.20, 0.93, 0.10, 0.45),   # chest front
    (-0.70, 1.36, 0.82, 0.22, 0.30),
    (-0.58, 1.42, 0.76, 0.25, 0.28),  # under the shoulder mass
    (-0.42, 1.43, 0.73, 0.25, 0.32),  # withers
    (-0.29, 1.38, 0.72, 0.245, 0.40),  # the girth, behind the elbow
    (0.00, 1.335, 0.74, 0.30, 0.55),
    (0.24, 1.37, 0.80, 0.245, 0.48),   # flank hollow
    (0.36, 1.385, 0.86, 0.255, 0.45),  # under the haunch mass
    (0.58, 1.32, 0.97, 0.21, 0.42),
    (0.67, 1.24, 1.04, 0.13, 0.50),    # buttock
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
    col = mix(BELLY, COAT, smooth(0.80, 0.98, y))
    col = mix(col, COAT_TOP, smooth(1.16, 1.32, y))
    # the shoulder and croup catch the light
    return mix(col, COAT_TOP, 0.35 * smooth(1.0, 1.2, y) * (smooth(-0.70, -0.55, z) * smooth(-0.30, -0.45, z)))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 8, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.07, -0.80), end=(0, 1.14, 0.70), jitter=0.005 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, mane


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view (the crest under the mane)
    (-0.46, 1.46, 0.90, 0.21),   # inside the shoulders
    (-0.60, 1.51, 0.86, 0.19),
    (-0.81, 1.60, 0.93, 0.145),
    (-0.89, 1.64, 1.15, 0.13),
    (-0.96, 1.665, 1.32, 0.12),
    (-1.03, 1.685, 1.40, 0.105),  # up behind the poll, inside the head below
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.82), (w, a * 0.15), (w * 0.95, -b * 0.40), (w * 0.62, -b * 0.85), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3, 5)]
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

    skin(m, rings, col, start="flat", end=(0, 1.58, -1.09), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


MANE_ROWS = [  # z, length of the locks hanging down the near side, thickness: from the side view
    (-1.10, 0.06, 0.014),
    (-1.02, 0.14, 0.018),
    (-0.92, 0.20, 0.020),
    (-0.82, 0.21, 0.020),
    (-0.72, 0.19, 0.019),
    (-0.62, 0.14, 0.026),
    (-0.52, 0.07, 0.022),
    (-0.45, 0.02, 0.010),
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
    """The long mane: a layer of hair lying on the crest and falling down the
    near side (-x) of the neck, the locks' ends cut ragged from slice to
    slice. Each slice is a thin lens drawn symmetric and sheared over to
    follow the neck, which keeps the rings' winding."""
    zs = [r[0] for r in MANE_ROWS]
    n = 9 if level == 0 else 6
    rings = []
    for i, z in enumerate(np.linspace(MANE_ROWS[0][0], MANE_ROWS[-1][0], n)):
        L, t = (np.interp(z, zs, [r[k] for r in MANE_ROWS]) for k in (1, 2))
        L *= (1.0 if i % 2 == 0 else 0.78) if level == 0 else 1.0  # ragged ends
        _, crest = neck_side(z, 0.0)
        top = crest + t
        half = [(0.0, top), (t, top - 0.04), (t * 1.2, top - 0.5 * (L + t)), (t * 0.6, top - L - t), (0.0, top - L - t - 0.01)]
        ring = []
        for x, y in full_ring(half):
            sx, _ = neck_side(z, min(y, crest))
            ring.append((x - sx - t * 0.8, y, z))  # sheared over the near side, the inner face just in the coat
        rings.append(np.array(ring))

    def col(c, i, j):
        return mix(MANE, MANE_DARK, 0.5 if (i + j) % 3 == 0 else 0.0)  # light and shaded locks

    skin(m, rings, col, start="flat", end="flat", jitter=0.004 if level == 0 else 0.0, seed=9, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 1.57, -1.07])


HEAD_NOSE = np.array([0.0, 1.30, -1.42])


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


HEAD = [  # in metres, from the side view's columns and the top view's half-widths. The face
    # runs in a straight line from the nose to the poll, as on the sheet (the
    # first rows, taken from the Przewalski's, made a domed forehead); the
    # first row starts behind the head joint so the back ring's top reaches
    # the poll between the ears, where the neck had stood up above the skull.
    (-0.15, (0.108, 0.150, 0.190, 0.92, 0.95)),
    (0.02, (0.120, 0.170, 0.200, 0.92, 0.95)),
    (0.22, (0.128, 0.160, 0.188, 0.98, 1.00)),
    (0.34, (0.115, 0.138, 0.166, 0.96, 0.94)),
    (0.60, (0.090, 0.094, 0.144, 0.90, 0.88)),
    (0.85, (0.085, 0.048, 0.140, 0.92, 0.90)),
    (0.93, (0.078, 0.034, 0.115, 0.92, 0.88)),
    (0.985, (0.054, 0.018, 0.065, 0.92, 0.86)),
]


EYE_S = 0.22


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
        c0 = head_at(EYE_S) + v * (0.42 * a)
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
            ring.append((x * 0.036, y * 0.023 - 0.006 * max(0.0, x)))

        def on_face(x, y, lift):
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.2, -o)
            return (q if hit is None else hit) + o * lift

        outer = np.array([on_face(x, y, -0.002) for x, y in ring])
        iris = np.array([on_face(x * 0.78, y * 0.72, 0.004) for x, y in ring])
        skin(m, [outer, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=c + o * 0.010)  # a black domed eye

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


EAR_BASE = np.array([0.065, 1.715, -1.12])


EAR_TIP = np.array([0.105, 1.85, -1.16])


def ear(m, level, side):
    """A long pointed ear, upright and a little out, cupped open to the front."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.35 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.12, 0.040, 0.030), (0.30, 0.048, 0.026), (0.62, 0.036, 0.018), (0.86, 0.016, 0.008)]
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
    """The forelock: a tuft from between the ears lying forward over the forehead."""
    root = np.array([0.0, 1.715, -1.14])
    face = unit(HEAD_NOSE - HEAD_BACK)
    for dx, d, L in ((0.0, tuple(face - UP * 0.30 + np.array([0.10, 0.0, 0.0])), 0.18),):  # down the forehead, as steep as its slope, a little to one side
        at = root + np.array([dx, 0.0, 0.0])
        dd = unit(np.array(d))
        horn(m, [at, at + dd * L * 0.5], 0.028, 0.018, 4 if level == 0 else 3, L * 0.5, MANE, tip_from=0.9,
             mid_col=MANE, tip_col=MANE)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs, standing square; in the painting the far fore steps
# back and the far hind forward (leg()). The shoulder and haunch masses are the
# top rows, standing proud of the body under them.


FORE = [
    (0.13, -0.49, 1.32, 0.045, 0.09, 0.09),   # top of the shoulder blade, under the mane
    (0.185, -0.60, 1.17, 0.080, 0.19, 0.17),  # shoulder mass
    (0.195, -0.67, 0.98, 0.085, 0.10, 0.17),  # point of the shoulder, upper arm
    (0.185, -0.61, 0.80, 0.080, 0.10, 0.11),  # elbow
    (0.168, -0.60, 0.45, 0.050, 0.05, 0.05),  # knee
    (0.165, -0.60, 0.14, 0.044, 0.05, 0.05),   # fetlock
    (0.165, -0.625, 0.07, 0.048, 0.055, 0.045),  # coronet
    (0.165, -0.64, 0.0, 0.054, 0.07, 0.052),   # hoof sole
]


HIND = [
    (0.12, 0.38, 1.32, 0.05, 0.13, 0.13),     # hip
    (0.195, 0.44, 1.12, 0.10, 0.25, 0.24),    # haunch
    (0.20, 0.47, 0.92, 0.10, 0.19, 0.20),     # thigh
    (0.19, 0.53, 0.75, 0.085, 0.13, 0.13),    # stifle
    (0.16, 0.655, 0.51, 0.050, 0.07, 0.085),  # hock, pointed behind
    (0.155, 0.665, 0.14, 0.044, 0.055, 0.055),  # fetlock
    (0.155, 0.645, 0.07, 0.048, 0.055, 0.045),  # coronet
    (0.155, 0.64, 0.0, 0.052, 0.065, 0.050),  # hoof sole
]


LEG_SIDES = 6  # sides of a near leg ring; fae_horse.py uses 5 to keep under its voxel count


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 6, 7) if fore else (0, 1, 3, 4, 5, 6, 7)
        rows = [rows[i] for i in keep]
    # side -1 is the left (-x), the near side in the side view; the far fore
    # stands back of the near one and the far hind well forward, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.15, 1.7)) if fore else ((0.0, 1.0) if side < 0 else (-0.34, 1.3))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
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
        body_c = body_colour(np.array([c[0], max(c[1], 1.0), c[2]]))
        return mix(SHADE, body_c, smooth(0.70, 0.95, c[1]))  # a little deeper from the elbow and stifle down

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down the buttock to the end of the hair; lateral and fore-aft half-widths
    ((0.0, 1.24, 0.60), 0.045, 0.045),
    ((0.0, 1.25, 0.68), 0.060, 0.055),
    ((0.0, 1.14, 0.75), 0.075, 0.065),
    ((0.0, 0.95, 0.79), 0.085, 0.075),
    ((0.0, 0.72, 0.82), 0.080, 0.075),
    ((0.0, 0.52, 0.845), 0.062, 0.058),
    ((0.0, 0.42, 0.86), 0.042, 0.040),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 5, 6)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path)
    sides = 5
    rings = [place(p, u, v, poly(sides, w, d, math.pi / 2)) for p, (t, u, v), (_, w, d) in zip(path, fr, rows)]
    tip = (0.0, 0.36, 0.87)

    def col(c, *_):
        # short dun hair at the dock, long dark hair below
        return mix(TAIL_HAIR, TAIL_TOP, smooth(0.70, 1.10, c[1]))

    skin(m, rings, col, start="flat", end=tip, jitter=0.006 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the root of the neck, and the neck
    by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.10, -0.50])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.15, 1.60, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/horse.json "rig", which the donkey, zebra,
# fae horse, foal and Przewalski's horse are `like`): bone, parent, joint in
# metres on the rest pose (standing square, head straight) at the traced size
# (build() applies SCALE), and how far past the joint the surface blends from
# the parent's turn into the bone's own. The legs' lower joints are the knee
# and the hock, the narrowest rows.
# Grazing (docs/CREATURES.md): the Przewalski's needed feed_head 0, or the
# graze motor's extra head drop folded the muzzle back under the neck. Here it
# goes in the mesh file, since the horse rig is shared with voxel forms.
FEED = {"feed_head": -0.2}

BONES = [
    ("body", None, (0.0, 1.05, 0.0), 0.0),
    ("neck", "body", (0.0, 0.90, -0.40), 0.36),  # low, and a long blend: a crisp one folded the withers into a flap
    ("head", "neck", (0.0, 1.57, -1.05), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.19, 1.00, -0.62), 0.16),
    ("leg_fl_low", "leg_fl", (-0.168, 0.45, -0.60), 0.06),
    ("leg_fr", "body", (0.19, 1.00, -0.62), 0.16),
    ("leg_fr_low", "leg_fr", (0.168, 0.45, -0.60), 0.06),
    ("leg_hl", "body", (-0.195, 1.00, 0.46), 0.16),
    ("leg_hl_low", "leg_hl", (-0.16, 0.51, 0.655), 0.06),
    ("leg_hr", "body", (0.195, 1.00, 0.46), 0.16),
    ("leg_hr_low", "leg_hr", (0.16, 0.51, 0.655), 0.06),
    ("tail", "body", (0.0, 1.24, 0.64), 0.05),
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

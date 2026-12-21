"""Blue wildebeest bull, from the aurochs (aurochs.py) with no sheet.

The aurochs's code (the sheep's body section, the bison's blade horns) with
every table set by hand to a blue wildebeest at about life size (2.15 m nose
to buttock, 1.46 m at the withers) and then scaled to the voxel bull: front-
heavy, the back sloping from high withers to a low rump, slender legs, a deep
neck carrying a long box of a head low, a broad muzzle. Slate grey with dark
upright bands down the neck and forequarters (a ring on each band's edge, so
they read as bands), a black face, an upright black mane from the poll to the
withers, a black beard hanging along the throat, a long black horse's tail,
and horns that run out from a boss on the crown, dip, then hook up and in.

The game's wildebeest is `like` bison and shares its rig (no ear bones: the
ears ride on the head), so the graze numbers go in the mesh file (FEED). The
cow (wildebeest_female.py) and calf (wildebeest_juvenile.py) are this module
through `_form.swapped`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "wildebeest"
TITLE = "Blue wildebeest"
GAME_CREATURE = "wildebeest"
REFS = {}
SCALE = 1.0  # set at the end from the voxel bull's height
ORGANIC = 1.0

COAT = rgb(104, 102, 108)       # slate grey
COAT_TOP = rgb(116, 114, 120)
COAT_LOW = rgb(86, 84, 90)
BAND = rgb(58, 56, 62)          # the dark upright bands on the neck and forequarters
MANE = rgb(30, 28, 30)
MANE_DARK = rgb(22, 20, 22)
FACE = rgb(52, 48, 50)          # the black-brown face
MUZZLE = rgb(40, 36, 36)
NOSE = rgb(20, 18, 18)
EYE = rgb(14, 12, 12)
LEG = rgb(92, 90, 96)
HOOF = rgb(34, 30, 28)
HORN = rgb(150, 142, 128)
HORN_MID = rgb(110, 104, 96)
HORN_TIP = rgb(40, 36, 34)
EAR_IN = rgb(70, 66, 68)
EAR = rgb(92, 90, 94)
TAIL = rgb(28, 26, 28)
ACCENTS = [NOSE, EYE, HOOF, HORN_TIP, MANE]

HORNS = True       # the calf has none
BANDS = True       # the calf has no stripes
HORN_K = 1.0       # the cow's are thinner (her module sets it)
EYE_K = 1.0        # the calf's eye is larger
PERIOD = 0.125     # one dark and one grey band along z


# ------------------------------------------------------------------ body

BODY = [  # (z, top, bottom, half-width, keel): high withers, the back falling to a low rump
    (-0.80, 1.30, 0.82, 0.17, 0.30),   # chest front
    (-0.70, 1.46, 0.71, 0.25, 0.30),   # withers, brisket
    (-0.56, 1.49, 0.68, 0.28, 0.34),   # under the shoulder mass
    (-0.40, 1.46, 0.70, 0.285, 0.40),  # the crease behind the shoulder
    (-0.20, 1.41, 0.72, 0.29, 0.52),   # ribs
    (0.00, 1.36, 0.74, 0.29, 0.56),
    (0.20, 1.32, 0.80, 0.255, 0.52),   # flank hollow
    (0.38, 1.30, 0.86, 0.27, 0.48),    # haunch
    (0.55, 1.28, 0.92, 0.265, 0.45),
    (0.67, 1.24, 0.97, 0.22, 0.45),
    (0.75, 1.18, 1.02, 0.15, 0.50),
    (0.80, 1.11, 1.06, 0.07, 0.50),    # buttock
]


def band_edges():
    """Edges of the dark bands along z, from the throat latch back over the shoulder to
    the front ribs; the neck and the body share them."""
    return np.arange(-1.02, -0.12, PERIOD / 2)


def in_band(z):
    E = band_edges()
    b = int(np.searchsorted(E, z))
    return BANDS and 1 <= b <= len(E) - 1 and b % 2 == 1


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.03 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.20, 1.42, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.95, 0.75, c[1]))
    if in_band(c[2]) and c[1] > 0.78:
        # the bands fade out down the flank toward the ribs
        return mix(col, BAND, 0.9 * smooth(-0.10, -0.35, c[2]))
    return col


def body_rows(level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    if level == 0 and BANDS:
        E = [e for e in band_edges() if -0.76 < e < -0.14]
        keep = [r for r in rows if not (-0.76 < r[0] < -0.14)]
        zs = [r[0] for r in BODY]
        add = [(e,) + tuple(float(np.interp(e, zs, [r[k] for r in BODY])) for k in range(1, 5)) for e in E]
        rows = sorted(keep + add)
    return rows


def body(m, level):
    rows = body_rows(level)
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    f, l = rows[0], rows[-1]
    skin(m, rings, body_colour, start=(0, (f[1] + f[2]) / 2, f[0] - 0.03), end=(0, (l[1] + l[2]) / 2, l[0] + 0.03),
         jitter=0.006 if level == 0 else 0.004, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ neck, mane, beard

NECK = [  # z, crest, throat, half-width: deep, running forward and down from the withers
    (-0.64, 1.47, 0.80, 0.24),   # inside the withers
    (-0.78, 1.45, 0.82, 0.21),
    (-0.90, 1.41, 0.87, 0.18),
    (-1.00, 1.36, 0.92, 0.155),
    (-1.10, 1.29, 0.97, 0.13),   # into the head
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck_at(z):
    zs = [r[0] for r in NECK][::-1]
    return [float(np.interp(z, zs, [r[k] for r in NECK][::-1])) for k in (1, 2, 3)]


def neck(m, level):
    if level == 0 and BANDS:
        zs = [NECK[0][0]] + [e for e in band_edges()[::-1] if NECK[-1][0] + 0.02 < e < NECK[0][0] - 0.02] + [NECK[-1][0]]
    else:
        zs = [r[0] for r in NECK] if level == 0 else [NECK[i][0] for i in (0, 2, 4)]
    rings = []
    for z in zs:
        top, bot, w = neck_at(z)
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(COAT_LOW, COAT, smooth(0.95, 1.30, c[1]))
        return mix(col, BAND, 0.9) if in_band(c[2]) else col

    top, bot, _ = neck_at(zs[-1])
    skin(m, rings, col, start="flat", end=(0, (top + bot) / 2 + 0.02, zs[-1] - 0.04), jitter=0.006 if level == 0 else 0.004,
         seed=1, organic=0.6 * ORGANIC)


MANE_ROWS = [  # z, height over the crest, half-thickness: an upright brush from the poll to the withers
    (-1.13, 0.05, 0.018),
    (-1.04, 0.11, 0.024),
    (-0.90, 0.13, 0.026),
    (-0.76, 0.12, 0.026),
    (-0.62, 0.08, 0.022),
    (-0.50, 0.025, 0.014),
]


def crest(z):
    """The neck's crest, or the body's back behind it."""
    if z >= NECK[0][0]:
        return float(np.interp(z, [r[0] for r in BODY], [r[1] for r in BODY])) - 0.01
    return neck_at(z)[0]


def mane(m, level):
    zs_rows = [r[0] for r in MANE_ROWS]
    n = 7 if level == 0 else 5
    rings = []
    for i, z in enumerate(np.linspace(zs_rows[0], zs_rows[-1], n)):
        h, t = (np.interp(z, zs_rows, [r[k] for r in MANE_ROWS]) for k in (1, 2))
        h *= (1.0 if i % 2 == 0 else 0.80) if level == 0 else 1.0  # ragged top
        cr = crest(z) if z > -1.10 else HEAD_BACK[1] + 0.10
        half = [(0.0, cr + h), (t * 0.6, cr + h * 0.6), (t, cr + 0.005), (t * 0.9, cr - 0.04), (0.0, cr - 0.05)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, lambda c, i, j: MANE_DARK if (i + j) % 3 == 0 else MANE, start="flat", end="flat",
         jitter=0.003 if level == 0 else 0.0, seed=9, organic=0.4 * ORGANIC)


BEARD = [  # front (y, z), back (y, z) of each slice down the throat, half-width: from inside the throat down
    ((1.00, -1.14), (0.87, -0.80), 0.050),
    ((0.90, -1.10), (0.79, -0.84), 0.045),
    ((0.80, -1.05), (0.73, -0.88), 0.035),
]
BEARD_TIP = (0.0, 0.66, -0.98)


def beard(m, level):
    """A fringe of long black hair hanging along the throat from the chin to the chest."""
    rows = BEARD if level == 0 else [BEARD[0], BEARD[2]]
    rings = []
    for (yf, zf), (yb, zb), w in rows:
        f, b = np.array([0.0, yf, zf]), np.array([0.0, yb, zb])
        mid, h = (f + b) / 2, (b - f) / 2
        rings.append(np.array([mid - h * math.cos(a) + np.array([w * math.sin(a), 0, 0])
                               for a in np.linspace(0, 2 * math.pi, 7)[:-1]]))
    skin(m, rings, lambda c, i, j: MANE_DARK if (i + j) % 2 else MANE, start="flat", end=BEARD_TIP,
         organic=0.4 * ORGANIC, seed=7)


# ------------------------------------------------------------------ head

HEAD_BACK = np.array([0.0, 1.23, -1.07])
HEAD_NOSE = np.array([0.0, 0.78, -1.40])  # carried low, the face 54 degrees below level


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, the flat face's corner, brow, eye line, cheek, jaw, lower jaw, chin: a box."""
    return [(0, a), (0.72 * w, 0.97 * a), (brow * w, 0.66 * a), (w, 0.15 * a), (0.98 * w, -0.35 * b),
            (jaw * w, -0.72 * b), (0.60 * jaw * w, -0.97 * b), (0, -b)]


# s along the head: half-width, above the axis (the face, square to it), below (the jaw), brow, jaw.
# A long box: deep at the cheek, the face flat and straight, the muzzle broad and squared.
HEAD = [
    (-0.08, (0.105, 0.13, 0.13, 0.92, 0.90)),
    (0.12, (0.115, 0.125, 0.135, 1.00, 1.00)),
    (0.32, (0.098, 0.105, 0.115, 0.96, 0.92)),
    (0.55, (0.086, 0.088, 0.095, 0.94, 0.92)),
    (0.76, (0.092, 0.080, 0.085, 0.96, 0.96)),
    (0.90, (0.104, 0.070, 0.075, 0.96, 0.94)),
    (0.985, (0.090, 0.040, 0.050, 0.95, 0.88)),
]

EYE_S = 0.14


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.85 and side_j <= 1:
            return NOSE  # the nose pad on the muzzle's front
        if s >= 0.70:
            return MUZZLE
        if s < 0.05 and side_j >= 3:
            return mix(FACE, COAT, 0.5)  # the grey cheek behind the jaw
        return FACE

    skin(m, rings, col, start=head_at(-0.17), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = [float(np.interp(EYE_S, [s for s, _ in HEAD], [h[q] for _, h in HEAD])) for q in range(5)]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, high on the head under the horn's base, turned a little forward
        c0 = head_at(EYE_S) + v * (0.40 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        look = unit(u * side * 0.75 - t * 0.25 + v * 0.05)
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
            ring.append((x * 0.030 * EYE_K, (y * 0.020 - 0.004 * max(0.0, x)) * EYE_K))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: FACE * 0.6)
        skin(m, [lid], lambda *_: EYE, end=ball)


EAR_BASE = np.array([0.075, 1.27, -1.06])
EAR_TIP = np.array([0.24, 1.25, -1.00])


def ear(m, level, side):
    """Out to the side and a little back from under the horn, pointed, the hollow forward."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.2 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.25, 0.020, 0.016), (0.15, 0.040, 0.020), (0.50, 0.046, 0.020), (0.80, 0.030, 0.014)]
    if level:
        rows = [rows[i] for i in (0, 2, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - UP * 0.02 * max(s, 0.0) ** 2
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j == 1 and 0.08 < f < 0.92 else EAR

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - UP * 0.02)


def blade(m, pts, sizes, sides, tip_len, col, tip_col):
    """A tapered tube closed in a point, pale at the base, dark at the tip (bison.py)."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        fb = unit(np.array([0.0, 0.0, 1.0]) - t * t[2])
        lat = unit(np.cross(t, fb))
        rings.append(place(p, lat, fb, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(mix(col, HORN_MID, smooth(0.5, max(n - 3.0, 1.5), i)), tip_col, smooth(n - 2.5, n - 1.0, i)),
         start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * tip_len)


HORN_PATH = [  # out from the boss on the crown, dipping a little, then up and hooked in: side +1
    (0.03, 1.355, -1.10), (0.12, 1.37, -1.11), (0.22, 1.35, -1.11), (0.30, 1.33, -1.09),
    (0.355, 1.36, -1.07), (0.36, 1.43, -1.08), (0.32, 1.49, -1.12)]
HORN_SIZE = [(0.050, 0.045), (0.046, 0.040), (0.040, 0.034), (0.032, 0.028), (0.026, 0.023), (0.020, 0.018),
             (0.012, 0.011)]


def horns(m, level, side):
    s = np.array([side, 1.0, 1.0])
    beam, sizes = HORN_PATH, [(d * HORN_K, w * HORN_K) for d, w in HORN_SIZE]
    keep = (0, 1, 3, 4, 5, 6) if level == 0 else (0, 2, 4, 6)
    beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    blade(m, [s * np.array(p) for p in beam], sizes, 5 if level == 0 else 4, 0.04, HORN, HORN_TIP)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.

FORE = [
    (0.16, -0.56, 1.40, 0.06, 0.10, 0.10),   # top of the shoulder blade
    (0.24, -0.60, 1.10, 0.10, 0.22, 0.18),   # shoulder mass
    (0.225, -0.57, 0.88, 0.095, 0.17, 0.13),  # point of the shoulder, upper arm
    (0.20, -0.52, 0.70, 0.075, 0.10, 0.09),  # elbow, top of the forearm
    (0.185, -0.50, 0.53, 0.058, 0.065, 0.058),  # forearm
    (0.18, -0.50, 0.40, 0.048, 0.05, 0.048),  # knee
    (0.18, -0.50, 0.22, 0.038, 0.04, 0.038),  # cannon
    (0.18, -0.51, 0.09, 0.044, 0.05, 0.044),  # fetlock
    (0.18, -0.53, 0.0, 0.050, 0.07, 0.040),   # hoof
]

HIND = [
    (0.14, 0.45, 1.19, 0.06, 0.12, 0.12),    # hip, kept under the croup (it showed through as a pale shard)
    (0.20, 0.48, 1.02, 0.088, 0.22, 0.22),   # haunch
    (0.195, 0.53, 0.80, 0.085, 0.18, 0.16),  # thigh, stifle
    (0.19, 0.62, 0.63, 0.07, 0.11, 0.12),    # gaskin
    (0.18, 0.70, 0.47, 0.055, 0.06, 0.08),   # hock, pointed behind
    (0.175, 0.71, 0.30, 0.042, 0.042, 0.042),  # cannon
    (0.175, 0.70, 0.18, 0.040, 0.040, 0.040),
    (0.175, 0.69, 0.09, 0.044, 0.05, 0.044),  # fetlock
    (0.175, 0.68, 0.0, 0.050, 0.07, 0.040),   # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 2, 3, 4, 5, 7, 8) if level == 0 else (0, 1, 3, 5, 7, 8)
    rows = [rows[i] for i in keep]
    stride, top = ((0.0, 1.0) if side < 0 else (-0.17, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.30, 1.3))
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
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.07:
            return HOOF
        return mix(LEG, body_colour(c), smooth(0.72, 1.0, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """A long black horse's tail: rooted inside the rump, hanging close to the hocks."""
    path = [(0, 1.14, 0.70), (0, 1.15, 0.79), (0, 1.02, 0.845), (0, 0.80, 0.87), (0, 0.58, 0.88), (0, 0.44, 0.885)]
    widths = [(0.04, 0.04), (0.045, 0.045), (0.050, 0.045), (0.065, 0.055), (0.070, 0.060), (0.050, 0.045)]
    if level:
        path, widths = [path[i] for i in (0, 1, 3, 5)], [widths[i] for i in (0, 1, 3, 5)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(5, w, d, math.pi / 2)) for p, (t, u, v), (w, d) in zip(path, fr, widths)]
    skin(m, rings, lambda c, i, j: COAT if i == 0 and c[1] > 1.10 else (MANE_DARK if (i + j) % 3 == 0 else TAIL),
         start="flat", end=(0, 0.36, 0.89), jitter=0.004 if level == 0 else 0.0, organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.20, -0.70])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.80, -1.10, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bison's rig (library/creatures/bison.json; the wildebeest is `like` bison). Joints in
# metres on the rest pose; blends in game metres (scaled with SCALE at the end).
BONES = [
    ("body", None, (0.0, 1.10, 0.05), 0.0),
    ("neck", "body", (0.0, 0.99, -0.55), 0.45),  # a 1.3 rad turn takes the head joint to about (0.55, -0.95)
    ("head", "neck", (0.0, 1.24, -1.06), 0.08),
    ("leg_fl", "body", (-0.24, 1.05, -0.58), 0.16),
    ("leg_fl_low", "leg_fl", (-0.18, 0.40, -0.50), 0.06),
    ("leg_fr", "body", (0.24, 1.05, -0.58), 0.16),
    ("leg_fr_low", "leg_fr", (0.18, 0.40, -0.50), 0.06),
    ("leg_hl", "body", (-0.22, 1.05, 0.50), 0.16),
    ("leg_hl_low", "leg_hl", (-0.18, 0.47, 0.70), 0.06),
    ("leg_hr", "body", (0.22, 1.05, 0.50), 0.16),
    ("leg_hr_low", "leg_hr", (0.18, 0.47, 0.70), 0.06),
    ("tail", "body", (0.0, 1.14, 0.74), 0.05),
]

FEED = {"feed_head": -0.7, "feed_crouch": 0.0}  # the nose touches the grass at the top of the nibble


def build(level=0, head_turn=15.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head (the boar's lesson)
    neck(m, level)
    mane(m, level)
    beard(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
    if HORNS:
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
    m.tag = "tail"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * SCALE, T, C


VOXEL_H = 2.083  # the voxel bull's height, horn tips and all
_V, _, _ = build(0, rest=True)
SCALE = round(VOXEL_H / float(_V[:, 1].max()), 4)
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]
HEAD_FOCUS = tuple(head_at(0.3) * SCALE)
del _V

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}, SCALE {SCALE}")

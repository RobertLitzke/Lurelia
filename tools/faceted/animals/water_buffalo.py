"""Water buffalo bull, traced from refs/water_buffalo_sheet.jpg (the user's four-view sheet).

Built on the aurochs (aurochs.py), the cattle template: the same parts, tables and
rig layout. The sheet paints a Cape-buffalo-like bull: a heavy, low, grey-brown
body, a long face held out level, drooping ears under a pair of horns that grow
from a heavy boss on the crown, sweep out and down past the ears and turn up in a
crescent, the tips curling in. Traced at 2.8 m nose to rump (1.73 m at the
withers), then SCALEd to the voxel water buffalo.

The sheet's backdrop is a grey gradient close to the coat, so no `--bg` of
trace_ref.py separates it: the side and top views use masks cut by a robust
backdrop fit (refs/water_buffalo*_side_mask.png, _top_mask.png).

The game's water_buffalo is `like` bison and shares its rig, so the graze numbers
go in the mesh file (FEED). The cow and calf (water_buffalo_female.py,
water_buffalo_juvenile.py) are forms of this module.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "water_buffalo"
TITLE = "Water buffalo"
GAME_CREATURE = "water_buffalo"
_MASKS = "refs/water_buffalo_"
REFS = {
    "side": dict(image="refs/water_buffalo_sheet.jpg", crop=(1060, 100, 1780, 580), nose_px=20, rump_px=683,
                 ground_px=467, nose_z=-1.736, length=2.8, mask=_MASKS + "side_mask.png"),
    # the top panel's lower half is in the cast shadow: its mask is the upper half mirrored
    "top": dict(image="refs/water_buffalo_sheet.jpg", crop=(150, 680, 940, 1010), nose_px=13, rump_px=691,
                mid_px=172, nose_z=-1.736, length=2.8, mask=_MASKS + "top_mask.png"),
}
# The voxel water buffalo is 2.04 m long and 1.5 m at the back: the trace at 0.89 is
# 1.25x its length (the cap) and about its height.
SCALE = 0.89
HEAD_FOCUS = (0.0, 1.40 * SCALE, -1.45 * SCALE)

ORGANIC = 1.0

# Medians of the side panel's regions (masked, outline strokes left out), moved
# toward grey (the renders' warm sun tints them): a grey-brown coat, the back lighter, the face, neck and legs darker.
COAT = rgb(104, 95, 89)
COAT_TOP = rgb(126, 119, 113)  # the grey light on the back
COAT_LOW = rgb(58, 51, 47)     # belly, lower flank
HAUNCH = rgb(108, 97, 90)     # the hindquarters, barely warmer than the coat
NECK_DARK = rgb(64, 54, 48)    # neck, dewlap, chest front
FACE = rgb(78, 68, 62)
MUZZLE = rgb(88, 78, 72)
NOSE = rgb(34, 28, 25)
EYE = rgb(20, 16, 14)
LEG = rgb(68, 60, 55)
LEG_LOW = rgb(74, 65, 59)
HOOF = rgb(46, 40, 36)
HORN = rgb(112, 100, 88)       # grey-tan (front panel medians), darker at the base
HORN_MID = rgb(150, 134, 116)
HORN_TIP = rgb(88, 82, 75)
EAR_IN = rgb(104, 84, 74)      # only a little warmer than the face
TUFT = rgb(40, 36, 32)
ACCENTS = [NOSE, EYE, HOOF, HORN_TIP, EAR_IN]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns, widths from the top and front panels
    (-1.00, 1.56, 0.95, 0.28, 0.30),   # chest front, under the neck
    (-0.88, 1.67, 0.82, 0.38, 0.30),
    (-0.72, 1.71, 0.67, 0.42, 0.34),   # withers, brisket
    (-0.55, 1.73, 0.62, 0.43, 0.40),   # under the shoulder mass
    (-0.35, 1.71, 0.64, 0.41, 0.48),   # the crease behind the shoulder
    (-0.12, 1.65, 0.65, 0.45, 0.56),   # ribs
    (0.12, 1.62, 0.62, 0.47, 0.58),
    (0.32, 1.63, 0.68, 0.43, 0.52),    # flank hollow
    (0.50, 1.65, 0.75, 0.40, 0.48),
    (0.66, 1.63, 0.85, 0.42, 0.45),    # haunch
    (0.82, 1.57, 0.95, 0.39, 0.45),
    (0.94, 1.49, 1.03, 0.32, 0.50),
    (1.02, 1.40, 1.10, 0.18, 0.50),    # back of the rump
]
FAR_BODY = (0, 1, 3, 5, 7, 9, 11, 12)


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad flat back, full ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.03 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, HAUNCH, smooth(0.0, 0.5, z) * smooth(0.8, 1.1, y))
    col = mix(col, COAT_TOP, smooth(1.42, 1.66, y))
    col = mix(col, NECK_DARK, smooth(-0.55, -0.85, z) * smooth(1.45, 1.2, y))
    col = mix(col, COAT_LOW, 0.85 * smooth(1.00, 0.72, y))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.20, -1.04), end=(0, 1.26, 1.05), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers to into the head
    (-0.90, 1.64, 0.86, 0.34),   # the dewlap at the chest
    (-1.00, 1.62, 0.92, 0.31),
    (-1.10, 1.60, 0.99, 0.27),
    (-1.20, 1.55, 1.04, 0.21),   # inside the back of the head
]
FAR_NECK = (0, 2, 3)


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in (range(len(NECK)) if level == 0 else FAR_NECK)]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        return mix(NECK_DARK, COAT, 0.5 * smooth(1.35, 1.6, c[1]))

    skin(m, rings, col, start="flat", end=(0, 1.32, -1.28), jitter=0.008 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)


# The head is held out long and low, the face sloping down to a broad muzzle.
HEAD_BACK = np.array([0.0, 1.36, -1.22])
HEAD_NOSE = np.array([0.0, 1.13, -1.74])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, lower jaw, chin."""
    return [(0, a), (0.62 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.20 * a), (0.98 * w, -0.30 * b),
            (jaw * w, -0.70 * b), (0.55 * jaw * w, -0.97 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (cast square to the axis onto
# the side view's outline, the boss and throat left out), brow, jaw; widths from the
# front and top panels. The forehead is flat across (head_half's wide bridge point).
HEAD = [
    (-0.08, (0.19, 0.25, 0.27, 0.90, 0.88)),
    (0.10, (0.22, 0.27, 0.30, 0.96, 0.95)),
    (0.30, (0.215, 0.235, 0.26, 1.00, 0.92)),   # the eyes
    (0.48, (0.165, 0.18, 0.22, 0.92, 0.90)),
    (0.68, (0.135, 0.13, 0.15, 0.92, 0.90)),
    (0.84, (0.13, 0.10, 0.11, 0.95, 0.90)),     # the muzzle flares a little
    (0.97, (0.11, 0.045, 0.06, 0.95, 0.85)),
]
FAR_HEAD = (0, 1, 2, 4, 6)
EYE_S = 0.30
EYE_K = 1.0  # eye size (the calf's are bigger)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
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
        if s >= 0.80:
            return NOSE if side_j <= 1 and s >= 0.9 else MUZZLE
        if side_j >= 5:
            return mix(FACE, NECK_DARK, 0.5)  # under the jaw
        return FACE

    skin(m, rings, col, start=head_at(-0.20), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (the front panel shows both eyes)
        c0 = head_at(EYE_S) + v * (0.50 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        look = unit(u * side * 0.78 - t * 0.22 + v * 0.05)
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
            ring.append((x * 0.036 * EYE_K, (y * 0.022 - 0.005 * max(0.0, x)) * EYE_K))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: FACE * 0.7)
        skin(m, [lid], lambda *_: EYE, end=ball)


EAR_BASE = (0.15, 1.40, -1.23)
EAR_TIP = (0.50, 1.31, -1.18)  # front panel: tips at +-0.51, drooping under the horns
EAR_W = 1.0


def ear(m, level, side):
    """Out and a little down from under the horn, the hollow forward: a spoon (rabbit.py)."""
    sx = -side
    base = np.array([sx * EAR_BASE[0], EAR_BASE[1], EAR_BASE[2]])
    tip = np.array([sx * EAR_TIP[0], EAR_TIP[1], EAR_TIP[2]])
    axis = unit(tip - base)
    face = unit(np.array([0.15 * sx, 0.05, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(s, w * EAR_W, th) for s, w, th in
            [(-0.30, 0.025, 0.02), (0.15, 0.05, 0.025), (0.45, 0.075, 0.025), (0.75, 0.065, 0.02), (0.98, 0.015, 0.01)]]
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
        return EAR_IN if j == 1 and 0.08 < f < 0.92 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02)


def blade(m, pts, sizes, sides, tip_len, col, tip_col, mid_col=None):
    """A tapered tube (sizes: front-to-back and side half-widths per point), closed in a
    point; pale at the base, dark at the tip (bison.py)."""
    mid_col = HORN_MID if mid_col is None else mid_col
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        fb = unit(np.array([0.0, 0.0, 1.0]) - t * t[2])
        lat = unit(np.cross(t, fb))
        rings.append(place(p, lat, fb, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(mix(col, mid_col, smooth(0.5, min(2.5, n - 3.0), i)), tip_col,
                                       smooth(n - 3.0, n - 1.0, i)) * (0.90 if HORN_RIDGE and i % 2 else 1.0),
         start=pts[0] - fr[0][0] * 0.02, end=pts[-1] + fr[-1][0] * tip_len)


# The horn from the boss on the crown out to the tip, measured on the front panel at the
# side panel's scale: a boss as a heavy band over the whole crown (top 1.80 m at the
# midline, 1.64 at +-0.35), the horn 0.16 m deep where it clears the head over the ear
# (1.41-1.57 m at +-0.45..0.55), bending up at +-0.65 (0.19 deep there), out to +-0.70,
# the tips curling in to +-0.51 at 1.91 m. Sweeping back in the side and top panels
# (tips at z -0.84).
HORN_PATH = [(0.04, 1.70, -1.22), (0.18, 1.645, -1.20), (0.32, 1.575, -1.16), (0.45, 1.495, -1.10),
             (0.56, 1.51, -1.05), (0.635, 1.60, -1.00), (0.66, 1.70, -0.95), (0.63, 1.80, -0.90),
             (0.565, 1.875, -0.86), (0.51, 1.91, -0.84)]
# front-to-back and up-and-down (or across, where it rises) half-widths
HORN_SIZE = [(0.11, 0.09), (0.105, 0.09), (0.09, 0.085), (0.075, 0.08), (0.065, 0.075), (0.055, 0.065),
             (0.045, 0.05), (0.035, 0.04), (0.022, 0.025), (0.012, 0.012)]
HORN_FAR = (0, 2, 3, 5, 7, 9)
HORN_RIDGE = 0.06  # every other ring this much fatter and darker: the ridges
HORN_SIDES = 8


def horns(m, level, side):
    s = np.array([side, 1.0, 1.0])
    beam, sizes = HORN_PATH, [(d * (1 + HORN_RIDGE * (i % 2)), w * (1 + HORN_RIDGE * (i % 2))) for i, (d, w) in enumerate(HORN_SIZE)]
    if level:
        beam, sizes = [beam[i] for i in HORN_FAR], [sizes[i] for i in HORN_FAR]
    blade(m, [s * np.array(p) for p in beam], sizes, HORN_SIDES if level == 0 else 4, 0.03, HORN, HORN_TIP)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.
# The far fore leg stands back and the far hind steps forward, as painted.


FORE = [
    (0.21, -0.70, 1.45, 0.08, 0.12, 0.12),    # top of the shoulder blade, inside the back
    (0.29, -0.68, 1.22, 0.13, 0.27, 0.22),    # shoulder mass
    (0.27, -0.62, 0.92, 0.12, 0.20, 0.16),    # point of the shoulder, upper arm
    (0.24, -0.57, 0.66, 0.115, 0.12, 0.10),   # elbow, top of the forearm
    (0.21, -0.55, 0.48, 0.095, 0.085, 0.075),  # forearm
    (0.20, -0.545, 0.34, 0.085, 0.07, 0.065),  # knee
    (0.20, -0.545, 0.20, 0.07, 0.058, 0.052),  # cannon
    (0.21, -0.55, 0.09, 0.078, 0.07, 0.06),   # fetlock
    (0.22, -0.57, 0.0, 0.085, 0.095, 0.055),  # hoof
]


HIND = [
    (0.21, 0.66, 1.45, 0.08, 0.15, 0.15),     # hip, inside the back
    (0.28, 0.70, 1.22, 0.13, 0.30, 0.30),     # haunch
    (0.27, 0.78, 0.92, 0.115, 0.22, 0.20),    # thigh, stifle
    (0.25, 0.86, 0.70, 0.10, 0.13, 0.15),     # gaskin
    (0.23, 0.92, 0.52, 0.085, 0.09, 0.10),    # hock, pointed behind
    (0.22, 0.925, 0.32, 0.072, 0.058, 0.058),  # cannon
    (0.22, 0.915, 0.20, 0.068, 0.054, 0.054),
    (0.22, 0.90, 0.09, 0.076, 0.068, 0.062),  # fetlock
    (0.22, 0.88, 0.0, 0.083, 0.095, 0.055),   # hoof
]


LEG_SIDES = 6


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = (0, 1, 2, 3, 4, 5, 7, 8)
    else:
        keep = (0, 1, 3, 5, 7, 8)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.14, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.30, 1.4))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 4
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
        low = mix(LEG_LOW if not fore else LEG, LEG, smooth(0.15, 0.45, c[1]))
        return mix(low, body_colour(c), smooth(0.75, 1.0, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the thighs to a dark tuft below the hocks."""
    path = [(0, 1.44, 0.93), (0, 1.40, 1.02), (0, 1.25, 1.05), (0, 0.98, 1.06), (0, 0.70, 1.07), (0, 0.52, 1.08)]
    widths = (0.055, 0.04, 0.032, 0.028, 0.05, 0.04)
    if level:
        path, widths = [path[i] for i in (0, 2, 4, 5)], [widths[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else COAT, start="flat", end=(0, 0.44, 1.08),
         organic=0.5 * ORGANIC, seed=5)


def extras(m, level):
    """Parts a form adds to the body (the cow's udder); the bull has none."""


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.25, -0.85])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.95, -1.25, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bison's rig (library/creatures/bison.json; the water buffalo is `like` bison).
# Joints in metres on the rest pose (traced size; build() applies SCALE). Blends are
# game metres on the scaled model (export.py).
BONES = [
    ("body", None, (0.0, 1.20, 0.05), 0.0),
    ("neck", "body", (0.0, 1.05, -0.58), 0.55),
    ("head", "neck", (0.0, 1.40, -1.18), 0.08),
    ("leg_fl", "body", (-0.28, 1.20, -0.64), 0.16),
    ("leg_fl_low", "leg_fl", (-0.20, 0.38, -0.545), 0.07),
    ("leg_fr", "body", (0.28, 1.20, -0.64), 0.16),
    ("leg_fr_low", "leg_fr", (0.20, 0.38, -0.545), 0.07),
    ("leg_hl", "body", (-0.28, 1.20, 0.68), 0.16),
    ("leg_hl_low", "leg_hl", (-0.23, 0.55, 0.91), 0.07),
    ("leg_hr", "body", (0.28, 1.20, 0.68), 0.16),
    ("leg_hr_low", "leg_hr", (0.23, 0.55, 0.91), 0.07),
    ("tail", "body", (0.0, 1.44, 0.98), 0.05),
]

FEED = {"feed_head": -0.5, "feed_crouch": 0.04}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    extras(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck: see the skill (the boar)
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
    m.tag = "tail"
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

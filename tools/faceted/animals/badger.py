"""European badger, traced from refs/badger_sheet.jpeg (the user's four-view sheet).

Started from the skunk (skunk.py), which started from the raccoon, and on the
same rig: library/creatures/badger.json, one bone a leg, ear and tail bones,
no neck bone. Traced at a real badger's 0.75 m nose to rump. Against the
skunk: a heavy, wide, low body, shaggy at the flanks, highest over the hips;
a wedge of a head on a neck as thick as the head, short strong black legs,
long pale fore claws painted on the paw's front, and a short pale tail.

The face is what matters: a white stripe from the nose over the crown, a
black stripe either side from just behind the nose through the eye and over
the ear, and white cheeks below them, with a black throat. They are painted
by position on the head (`face_colour`) and cut into its faces with
`kit.split_at`, as the raccoon and skunk do, each cut limited to where its
edge shows.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "badger"
TITLE = "European badger"
GAME_CREATURE = "badger"  # the library creature compare.py sets it against
SCALE = 1.0  # traced at a real badger's size; see the note over REFS
HEAD_FOCUS = tuple(np.array([0.0, 0.30, -0.34]) * SCALE)  # where views.py and compare.py aim their head shots
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# The sheet is 2720x1530. The side panel cut with `--bg rows` and a floor cut
# 37 px above the soles (535 on a 572 ground): the shadow under the belly
# closes the gap between the legs below that. The top panel cut cleanly with
# `--bg rows`. The front panel is at the side panel's scale (ear tips to
# ground 540 px against 532).
# Size: 0.75 m nose to rump, a real badger's. The voxel badger is 0.84 m nose
# to rump but only 0.35 m at the back, where the sheet's badger at 0.75 m is
# 0.40 m: the sheet paints a taller, shaggier animal, so the real size sits
# between the voxel one's length and height (0.89 of its length, 1.14 of its height).
REFS = {
    "side": dict(image="refs/badger_sheet.jpeg", crop=(1380, 200, 2540, 790), nose_px=45, rump_px=1000,
                 ground_px=572, nose_z=-0.45, length=0.75, floor_cut=535, bg="rows"),
    "top": dict(image="refs/badger_sheet.jpeg", crop=(180, 960, 1300, 1380), nose_px=30, rump_px=960,
                mid_px=200, nose_z=-0.45, length=0.75, bg="rows"),
}


COAT = rgb(132, 123, 112)       # the buff-grey flanks
COAT_BACK = rgb(110, 106, 100)  # the silver-grey back
COAT_LIGHT = rgb(158, 147, 130)  # the pale grizzle over the shoulders and flanks
BELLY = rgb(74, 66, 58)         # the dark lower flank and belly
LEG = rgb(50, 46, 43)
PAW = rgb(60, 55, 50)
CLAW = rgb(184, 174, 156)       # long pale claws, painted on the paw's front
WHITE = rgb(228, 222, 208)      # the face stripes
WHITE_SHADE = rgb(190, 182, 168)
BLACK = rgb(46, 42, 40)         # the eye stripes and throat
EAR_IN = rgb(36, 32, 30)
NOSE = rgb(30, 28, 28)
LID = rgb(24, 21, 20)
EYE = rgb(10, 9, 9)
TAIL_COL = rgb(196, 184, 164)
ACCENTS = [NOSE, LID, EYE, WHITE, CLAW, BLACK]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, back, belly, half-width, keel: the back from the side view, widths from the top and front views
    (-0.205, 0.360, 0.215, 0.090, 0.45),  # chest front, low under the neck
    (-0.175, 0.380, 0.165, 0.118, 0.45),
    (-0.130, 0.388, 0.132, 0.128, 0.50),  # the shoulders
    (-0.070, 0.388, 0.120, 0.128, 0.55),
    (0.000, 0.390, 0.118, 0.126, 0.60),
    (0.060, 0.398, 0.114, 0.134, 0.60),
    (0.120, 0.400, 0.108, 0.138, 0.60),
    (0.170, 0.392, 0.112, 0.144, 0.58),   # the hips, broadest
    (0.215, 0.368, 0.128, 0.134, 0.55),
    (0.255, 0.338, 0.148, 0.112, 0.52),
    (0.285, 0.300, 0.168, 0.078, 0.50),
    (0.305, 0.258, 0.190, 0.036, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad, flattish back, full sides and a
    broad belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.58 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.50 * d),
                (0.92 * w, top - 0.74 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top), (0.84 * w, top - 0.12 * d), (w, top - 0.50 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    # silver-grey along the back, buff below, dark low on the flanks and belly,
    # and black on the chest's front under the throat
    col = mix(COAT, COAT_BACK, smooth(0.30, 0.37, y) * smooth(0.10, 0.04, abs(x)))
    col = mix(col, COAT_LIGHT, 0.45 * (0.5 + 0.5 * hash3(np.array([x, y, z]) * 9.1)) * smooth(0.20, 0.27, y))
    col = mix(col, BELLY, smooth(0.19, 0.13, y))
    col = mix(col, BLACK, smooth(-0.15, -0.20, z) * smooth(0.31, 0.26, y))
    return col


def body(m, level):
    # The user's budget (the voxel badger's 880 near): ten rings near
    rows = [BODY[i] for i in (0, 1, 2, 4, 6, 7, 8, 9, 10, 11)] if level == 0 else [BODY[i] for i in (0, 1, 2, 4, 6, 7, 9, 11)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # shaggy flanks and belly fringe: the lower side points in and out, ring by ring
            half = [(x * (1 + 0.05 * (1 if (i + q) % 2 else -1)), y) if q >= 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, lambda c, *_: body_colour(c), start=(0, 0.29, -0.215), end=(0, 0.23, 0.312),
         jitter=0.0018 if level == 0 else 0.0012, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: a neck as thick as the head, from inside the shoulders into its back
    (-0.140, 0.375, 0.190, 0.100),
    (-0.180, 0.382, 0.205, 0.096),
    (-0.205, 0.384, 0.222, 0.090),
    (-0.232, 0.382, 0.250, 0.080),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.64, a * 0.84), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck_colour(c, *_):
    x, y, z = c
    if y < cheek_low(z):
        return BLACK
    if y < black_low(z) and z < -0.20:
        return WHITE_SHADE  # the cheek band running back onto the neck
    return body_colour(c)


def neck(m, level):
    rows = [NECK[i] for i in (0, 2, 3)]
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and 0 < i < len(rows) - 1:  # a shaggy ruff, small, as on the bear
            half = [(x * (1 + 0.04 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    skin(m, rings, neck_colour, start="flat", end=(0, 0.32, -0.240), jitter=0.0015 if level == 0 else 0.0008, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.330, -0.220])


HEAD_NOSE = np.array([0.0, 0.278, -0.453])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge;
    ruff flares the cheek fur out behind the eyes; top is how wide the flat
    top runs (the skull's broad, the muzzle's bridge narrow)."""
    pts = [(0, a), (top * w, 0.98 * a), (brow * w + 0.5 * ruff, 0.82 * a), (w + 1.1 * ruff, 0.22 * a), (0.98 * w + 0.9 * ruff, -0.25 * b),
           (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw, ruff, top.
# A broad, flat skull tapering in a long wedge to a big black nose pad; the
# widths are the top view's, less the ears, and the front panel's cheeks.
HEAD = [  # in metres, from the side view's outline
    (0.05, (0.084, 0.064, 0.074, 0.92, 1.00, 0.008, 0.72)),
    (0.20, (0.082, 0.074, 0.074, 0.94, 1.00, 0.010, 0.72)),
    (0.35, (0.074, 0.076, 0.062, 0.96, 0.98, 0.006, 0.66)),
    (0.50, (0.064, 0.080, 0.054, 1.00, 0.94, 0.0, 0.56)),
    (0.63, (0.052, 0.070, 0.050, 0.98, 0.92, 0.0, 0.46)),
    (0.76, (0.040, 0.042, 0.040, 0.94, 0.90, 0.0, 0.42)),
    (0.88, (0.030, 0.024, 0.032, 0.92, 0.86, 0.0, 0.48)),
    (0.97, (0.020, 0.012, 0.018, 0.94, 0.82, 0.0, 0.56)),
]


def head_s(z):
    return (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])


def axis_y(z):
    s = head_s(z)
    return HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * s


# The stripes, from the side and front panels. Each is a curve along z:
# the white crown stripe's half-width; the black stripe's lower edge; the
# white cheek's lower edge (the black throat below).
CROWN_Z = [-0.455, -0.42, -0.38, -0.33, -0.27, -0.20]
CROWN_W = [0.024, 0.022, 0.022, 0.025, 0.030, 0.034]
BLACK_Z = [-0.425, -0.40, -0.348, -0.289, -0.226, -0.17]
BLACK_LOW = [0.290, 0.272, 0.302, 0.330, 0.352, 0.36]
CHEEK_Z = [-0.45, -0.383, -0.328, -0.25, -0.17, -0.12]
CHEEK_LOW = [0.248, 0.252, 0.258, 0.266, 0.280, 0.30]
STRIPE_FROM = 0.84  # s where the black stripes begin behind the nose pad
NAPE = -0.228  # z behind which the head's top is the coat's grey


def crown_w(z):
    return float(np.interp(z, CROWN_Z, CROWN_W))


def black_low(z):
    return float(np.interp(z, BLACK_Z, BLACK_LOW))


def cheek_low(z):
    return float(np.interp(z, CHEEK_Z, CHEEK_LOW))


def face_colour(c):
    x, y, z = c
    s = head_s(z)
    if s >= 0.90:
        return NOSE
    if y < cheek_low(z):
        return BLACK  # the throat and chin
    if z > NAPE and y > black_low(z):
        return body_colour(c)  # grey behind the ears
    if abs(x) < crown_w(z) and y > axis_y(z):
        return WHITE  # the crown stripe, nose to nape
    if y > black_low(z) and s < STRIPE_FROM:
        return BLACK  # the eye stripe, over the ear
    return WHITE if z < -0.20 else WHITE_SHADE  # the muzzle and cheeks


MASK_EDGES = [
    (lambda P: abs(P[0]) - crown_w(P[2]), lambda P: 0.12 < head_s(P[2]) < 0.90 and P[1] > axis_y(P[2])),
    (lambda P: P[1] - black_low(P[2]), lambda P: head_s(P[2]) < STRIPE_FROM + 0.02 and abs(P[0]) > crown_w(P[2]) - 0.004),
    (lambda P: P[1] - cheek_low(P[2]), lambda P: 0.40 < head_s(P[2]) < 0.86),
]


EYE_S = 0.55
EYE_UP = 0.024  # the eye's centre above the head axis, as on the sheet


def head(m, level):
    rows = [HEAD[i] for i in (0, 1, 3, 4, 6, 7)] if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.002,
         jitter=0.001 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        # cut the faces along the stripes' edges, so they have the sheet's shape
        # instead of whole facets'
        for f, where in MASK_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    tone = 0.03 + 0.06 * 0.6 * ORGANIC
    m.add(V, T, [np.clip(face_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])

    # Eyes: a faceted almond, black, seated in the stripe and looking forward
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.75 + t * 0.55 + v * 0.1)  # looking forward, as on the sheet's front panel
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)  # a ray straight in from the side
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.0125, y * 0.0092 - 0.0018 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0006, depth=0.003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.002)
    return t, u, v


EAR_BASE = np.array([0.062, 0.368, -0.258])


EAR_TIP = np.array([0.084, 0.424, -0.252])


def ear(m, level, side):
    """A small round ear low at the back of the skull, cupped open to the
    front and out, black with a white rim at the top."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))  # the opening looks forward and out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow and deep into the skull, so the ear stays attached when the head turns
    rows = [(-0.45, 0.014, 0.008), (0.35, 0.031, 0.011), (0.80, 0.025, 0.008)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        if i >= 2 or (c - base) @ axis > 0.75 * L:
            return WHITE  # the pale rim
        return EAR_IN if j == 1 else BLACK

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore stands back and the far hind forward (leg()).


FORE = [
    (0.070, -0.140, 0.300, 0.045, 0.050, 0.050),  # top of the shoulder blade, inside the body
    (0.094, -0.148, 0.222, 0.062, 0.074, 0.066),  # shoulder mass
    (0.100, -0.134, 0.148, 0.050, 0.054, 0.054),  # elbow, back under the body
    (0.092, -0.152, 0.072, 0.033, 0.035, 0.034),  # wrist
    (0.092, -0.172, 0.026, 0.039, 0.048, 0.036),  # the broad paw
    (0.092, -0.178, 0.0, 0.040, 0.054, 0.038),    # sole
]


HIND = [
    (0.072, 0.200, 0.300, 0.052, 0.060, 0.060),   # hip, inside the body
    (0.098, 0.196, 0.215, 0.068, 0.084, 0.078),   # haunch and thigh
    (0.106, 0.180, 0.138, 0.052, 0.058, 0.060),   # stifle, forward
    (0.098, 0.226, 0.074, 0.032, 0.034, 0.034),   # hock, back
    (0.096, 0.212, 0.024, 0.038, 0.050, 0.036),   # the foot
    (0.096, 0.206, 0.0, 0.039, 0.052, 0.040),     # sole
]
FAR_LEG = (0, 1, 2, 3, 5)
CLAWS = (-0.50, -0.17, 0.17, 0.50)  # each claw's place across the paw's front, a share of its width


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in FAR_LEG]
    # the far fore stands back of the near one, the far hind forward, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.07, 0.30)) if fore else ((0.0, 1.0) if side < 0 else (-0.07, 0.30))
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
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return PAW
        # the coat hangs over the shoulder and haunch in points
        hem = 0.205 + 0.03 * hash3(c * 31.0)
        return body_colour(np.array([c[0], max(c[1], 0.21), max(c[2], -0.14)])) if c[1] > hem else LEG

    skin(m, rings, col, start=path[0] + UP * 0.003, end="flat", jitter=0.0015 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    if level:
        return
    # the claws, pale: long digging ones on the fore paw, short behind
    _, _, _, w, f, _ = rows[-2]
    long_ = 0.034 if fore else 0.020
    for a in CLAWS:
        root = path[-2] + np.array([a * 1.5 * w, -0.006, -f * (0.86 - 0.5 * a * a)])
        tri = [root + np.array([0.0, 0.009, 0.0]), root + np.array([0.0075, -0.008, 0.0]), root + np.array([-0.0075, -0.008, 0.0])]
        skin(m, [np.array(tri)], lambda *_: CLAW, start=root + np.array([0.0, 0.0, 0.014]),
             end=root + np.array([0.0, -0.017, -long_]))


TAIL = [  # centre line, from inside the rump back and down to the tip, and the half-depth
    ((0.0, 0.250, 0.260), 0.032),
    ((0.0, 0.225, 0.300), 0.040),
    ((0.0, 0.185, 0.335), 0.042),
    ((0.0, 0.145, 0.362), 0.036),
    ((0.0, 0.112, 0.382), 0.022),
]


def tail(m, level):
    """A short, bushy tail hanging back from the rump: grey at the root, pale
    to the tip."""
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 5 if level == 0 else 4
    rings = []
    for r, (p, (t, u, v), (_, w)) in enumerate(zip(path, fr, rows)):
        pts = poly(sides, w * 1.2, w, math.pi / 2)
        if level == 0 and 1 <= r < len(rows) - 1:
            pts = [(x * (1.0 + 0.12 * (-1) ** (q + r)), y * (1.0 + 0.12 * (-1) ** (q + r))) for q, (x, y) in enumerate(pts)]
        rings.append(place(p, u, v, pts))

    def col(c, *_):
        return mix(COAT_BACK, TAIL_COL, smooth(0.30, 0.345, c[2]))

    end = path[-1] + (path[-1] - path[-2]) * 0.5
    skin(m, rings, col, start="flat", end=tuple(end), jitter=0.0015 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows forward, so it looks at something."""
    pivot = np.array([0.0, 0.30, -0.15])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.15, -0.22, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# With no neck bone the graze motor tips the head alone; as on the raccoon and
# skunk, the head joint sits low at the chest front so the neck swings down
# with the head.
FEED = {"feed_head": 1.05, "feed_crouch": 0.0}  # the nose 1 cm off the ground ahead of the fore paws; 1.25 tucked it back under

# The game's rig (library/creatures/badger.json "rig", which the skunk shares
# through `like`). One bone a leg and no neck bone. Joints in metres at the
# traced size (build() applies SCALE), and the blend past each joint.
BONES = [
    ("body", None, (0.0, 0.26, 0.03), 0.0),
    ("head", "body", (0.0, 0.25, -0.160), 0.07),  # low in the chest, so the neck swings down with the head (FEED)
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.012),
    ("ear_r", "head", tuple(EAR_BASE), 0.012),
    ("leg_fl", "body", (-0.085, 0.26, -0.150), 0.05),
    ("leg_fr", "body", (0.085, 0.26, -0.150), 0.05),
    ("leg_hl", "body", (-0.090, 0.27, 0.205), 0.05),
    ("leg_hr", "body", (0.090, 0.27, 0.205), 0.05),
    ("tail", "body", (0.0, 0.25, 0.270), 0.02),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl", leg, (-1, True, rest)), ("fore_r", "leg_fr", leg, (1, True, rest)),
              ("hind_l", "leg_hl", leg, (-1, False, rest)), ("hind_r", "leg_hr", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

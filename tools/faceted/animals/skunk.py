"""Striped skunk, traced from refs/skunk_sheet.jpg (the user's four-view sheet).

Started from the raccoon (raccoon.py) and on the same kind of rig, at a real
striped skunk's size (0.40 m nose to rump). Against the raccoon: a long low
body, broad and highest over the hips, short legs with pale claws, a small
pointed head with small round ears, black all over but for a white cap that
runs back as one band over the shoulders and splits into two stripes along
the back, a narrow white blaze up the face, and a big plume of a tail, white
along its middle and black at the edges, rising from the rump and curling over.

The game's skunk is `like` badger, whose rig is the raccoon's in shape: one
bone a leg, ear and tail bones, no neck bone.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "skunk"
TITLE = "Striped skunk"
GAME_CREATURE = "skunk"  # the library creature compare.py sets it against
SCALE = 1.35  # traced at a real skunk's size; the voxel skunk is about 1.5x as long
HEAD_FOCUS = tuple(np.array([0.0, 0.18, -0.17]) * SCALE)  # where views.py and compare.py aim their head shots
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# The side panel's shadow closes the gap under the belly: a floor cut 19 px
# above the soles.
REFS = {
    "side": dict(image="refs/skunk_sheet.jpg", crop=(1080, 80, 1920, 590), nose_px=20, rump_px=600,
                 ground_px=487, nose_z=-0.24, length=0.40, floor_cut=468, bg="rows"),
    "top": dict(image="refs/skunk_sheet.jpg", crop=(150, 700, 1030, 970), nose_px=21, rump_px=601,
                mid_px=150, nose_z=-0.24, length=0.40, bg="rows"),
}


COAT = rgb(58, 54, 50)          # black, a little warm
COAT_LIGHT = rgb(80, 72, 66)    # the lighter facets over the shoulder
LEG = rgb(42, 40, 38)
PAW = rgb(52, 49, 47)
CLAW = rgb(196, 186, 170)       # pale claws, painted on the paw's front
WHITE = rgb(222, 212, 197)      # the cap, stripes, blaze and tail
WHITE_SHADE = rgb(176, 166, 154)
MUZZLE = rgb(96, 84, 76)        # the grey-brown muzzle
EAR_IN = rgb(70, 62, 56)
NOSE = rgb(32, 28, 26)
LID = rgb(28, 24, 22)
EYE = rgb(12, 10, 10)
ACCENTS = [NOSE, LID, EYE, WHITE, CLAW]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, back, belly, half-width, keel: the back from the side view, widths from the top and front views
    (-0.125, 0.200, 0.120, 0.050, 0.45),  # chest front
    (-0.100, 0.210, 0.090, 0.064, 0.40),
    (-0.070, 0.210, 0.078, 0.070, 0.40),  # the shoulders
    (-0.035, 0.213, 0.072, 0.068, 0.45),
    (0.000, 0.224, 0.068, 0.071, 0.55),
    (0.035, 0.230, 0.066, 0.076, 0.58),
    (0.070, 0.229, 0.068, 0.079, 0.58),   # the hips, highest and broadest
    (0.100, 0.223, 0.076, 0.078, 0.55),
    (0.125, 0.213, 0.090, 0.071, 0.50),
    (0.145, 0.199, 0.110, 0.057, 0.50),
    (0.160, 0.180, 0.135, 0.034, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a round back, full sides and a broad,
    rounded belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.13 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


# The white band: its lower edge along the side (side view), and the black
# dorsal line that splits it into two stripes from mid-back (top view).
BAND_Z = [-0.14, -0.06, 0.00, 0.10, 0.17]
BAND_LOW = [0.182, 0.186, 0.182, 0.176, 0.170]
SPLIT_Z = [-0.03, 0.03, 0.12, 0.16]
SPLIT_W = [0.0, 0.028, 0.026, 0.008]


def band_low(z):
    return float(np.interp(z, BAND_Z, BAND_LOW))


def split_w(z):
    return float(np.interp(z, SPLIT_Z, SPLIT_W))


def stripe(c):
    """1 on the white band, 0 off it."""
    x, y, z = c
    return 1.0 if (y > band_low(z) and abs(x) >= split_w(z)) else 0.0


def body_colour(c, *_):
    x, y, z = c
    if stripe(c):
        return mix(WHITE, WHITE_SHADE, 0.4 * smooth(0.20, 0.17, y))
    col = mix(COAT, COAT_LIGHT, 0.5 * smooth(-0.04, -0.08, z) * smooth(0.10, 0.16, y))
    return mix(col, COAT_LIGHT, 0.25 * (0.5 + 0.5 * hash3(np.array([x, y, z]) * 9.1)))  # the painted mottle


# each edge of the white band, cut into the body's faces so the stripes have
# the sheet's shape rather than whole facets'
BAND_EDGES = [
    (lambda P: P[1] - band_low(P[2]), lambda P: -0.13 < P[2] < 0.165),
    (lambda P: abs(P[0]) - split_w(P[2]), lambda P: -0.02 < P[2] < 0.16 and P[1] > band_low(P[2]) - 0.01),
]


def body(m, level):
    rows = [BODY[i] for i in (0, 2, 3, 4, 5, 6, 7, 8, 10)] if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # a shaggy fringe under the belly: the lower side points in and out, ring by ring
            half = [(x * (1 + 0.05 * (1 if (i + q) % 2 else -1)), y) if q >= len(half) - 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    tmp = Model()
    skin(tmp, rings, lambda c, *_: body_colour(c), start=(0, 0.16, -0.13), end=(0, 0.16, 0.166),
         jitter=0.0010 if level == 0 else 0.0008, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        for f, where in BAND_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    tone = 0.03 + 0.06 * ORGANIC
    m.add(V, T, [np.clip(body_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: a short neck from inside the shoulders into the back of the head
    (-0.070, 0.205, 0.105, 0.060),
    (-0.090, 0.209, 0.112, 0.056),
    (-0.108, 0.210, 0.120, 0.052),
    (-0.124, 0.208, 0.128, 0.048),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate([NECK[k] for k in (0, 2, 3)]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:  # a shaggy ruff, small, as on the bear
            half = [(x * (1 + 0.05 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    def col(c, *_):
        return WHITE if c[1] > 0.183 + 0.004 * smooth(-0.07, -0.12, c[2]) else COAT

    skin(m, rings, col, start="flat", end=(0, 0.17, -0.130), jitter=0.001 if level == 0 else 0.0005, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.175, -0.120])


HEAD_NOSE = np.array([0.0, 0.156, -0.241])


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
# A small skull, flat on top, a long tapering muzzle to a black nose. The
# widths are the top view's (the front panel shows the shoulders behind).
HEAD = [  # in metres, from the side view's outline
    (0.05, (0.048, 0.036, 0.052, 0.92, 1.02, 0.004)),
    (0.20, (0.050, 0.041, 0.044, 0.94, 1.02, 0.006)),
    (0.35, (0.046, 0.042, 0.034, 0.98, 0.98, 0.003, 0.70)),
    (0.50, (0.040, 0.040, 0.030, 1.02, 0.94, 0.0, 0.55)),
    (0.63, (0.032, 0.034, 0.029, 0.96, 0.94, 0.0, 0.45)),
    (0.76, (0.025, 0.026, 0.025, 0.92, 0.92, 0.0, 0.40)),
    (0.88, (0.018, 0.015, 0.018, 0.90, 0.86, 0.0, 0.42)),
    (0.96, (0.011, 0.007, 0.010, 0.92, 0.80, 0.0, 0.50)),
]


def head_s(z):
    return (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])


BLAZE = 0.009   # the white blaze's half-width between the eyes


def face_colour(c):
    x, y, z = c
    s = head_s(z)
    ay = HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * s  # the head axis here
    if s >= 0.95 or (s >= 0.86 and y > ay - 0.004):
        return NOSE
    if s >= 0.78:
        return MUZZLE if ay - 0.012 < y < ay + 0.010 else COAT
    if s < 0.30 and y > ay + 0.026 and abs(x) < 0.040:
        return WHITE  # the cap over the crown, running back into the band
    if abs(x) < _blaze_w(c) and y > ay + 0.010 and 0.25 <= s < 0.76:
        return WHITE  # the blaze, widening up to the cap
    return COAT


# each edge of the blaze and cap, cut into the head's faces
def _blaze_w(P):
    s = head_s(P[2])
    return BLAZE + 0.016 * smooth(0.55, 0.28, s) - 0.004 * smooth(0.60, 0.76, s)


MASK_EDGES = [
    (lambda P: abs(P[0]) - _blaze_w(P), lambda P: 0.25 < head_s(P[2]) < 0.78 and P[1] > 0.17),
]


EYE_S = 0.54
EYE_UP = 0.011  # the eye's centre above the head axis, as on the sheet


def head(m, level):
    # The user's budget (about 900 near): the seven-point profile on six rows at both levels
    rows = [HEAD[i] for i in (0, 1, 3, 4, 6, 7)] if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.12), end=head_at(1.0) + fr[-1][2] * 0.002,
         jitter=0.001 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        # cut the faces along the mask's edges, so it has the sheet's shape
        # instead of whole facets' (the user allowed a little more detail for it)
        for f, where in MASK_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    tone = 0.03 + 0.06 * 0.6 * ORGANIC
    m.add(V, T, [np.clip(face_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])

    # Eyes: a faceted almond, black, seated in the mask and looking forward
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.75 + t * 0.55 + v * 0.1)  # looking forward, as on the sheet's front panel
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.2, -u * side)  # a ray straight in from the side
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
            ring.append((x * 0.0072, y * 0.0056 - 0.0012 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0005, sink=0.0004, depth=0.002)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0014)
    return t, u, v


EAR_BASE = np.array([0.038, 0.196, -0.136])


EAR_TIP = np.array([0.050, 0.222, -0.132])


def ear(m, level, side):
    """A round ear, broad at the root, cupped open to the front, dark behind
    with a pale rim."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.30 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow and deep into the skull, so the ear stays attached when the head turns
    rows = [(-0.40, 0.008, 0.005), (-0.05, 0.016, 0.007), (0.35, 0.017, 0.007), (0.70, 0.012, 0.005), (0.92, 0.006, 0.003)]
    rows = [rows[0], rows[2], rows[4]]  # three rings at both levels (the user's budget)
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        return EAR_IN if j == 1 else COAT

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore stands back and the far hind forward (leg()).


FORE = [
    (0.048, -0.085, 0.180, 0.024, 0.032, 0.032),  # top of the shoulder blade, inside the body
    (0.058, -0.090, 0.130, 0.030, 0.040, 0.040),  # shoulder mass
    (0.060, -0.092, 0.085, 0.025, 0.030, 0.032),  # elbow
    (0.058, -0.088, 0.050, 0.020, 0.022, 0.022),  # forearm
    (0.057, -0.090, 0.020, 0.018, 0.018, 0.018),  # wrist
    (0.057, -0.100, 0.008, 0.021, 0.034, 0.018),  # paw, the claws in front
    (0.057, -0.102, 0.0, 0.021, 0.036, 0.018),    # sole: toes at z -0.138
]


HIND = [
    (0.052, 0.110, 0.190, 0.028, 0.045, 0.045),   # hip, inside the body
    (0.064, 0.120, 0.140, 0.034, 0.040, 0.040),   # haunch and thigh
    (0.064, 0.118, 0.095, 0.027, 0.032, 0.036),   # stifle
    (0.062, 0.130, 0.055, 0.021, 0.024, 0.026),   # running down and back to the heel
    (0.060, 0.137, 0.022, 0.019, 0.020, 0.020),   # ankle
    (0.060, 0.116, 0.008, 0.021, 0.032, 0.028),   # the foot, flat from heel to toes
    (0.060, 0.116, 0.0, 0.021, 0.032, 0.028),     # sole: toes at 0.084, heel at 0.144
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 3, 5, 6) if level == 0 else (0, 2, 5, 6)
    rows = [rows[i] for i in keep]
    # the far fore stands a little back of the near one, the far hind forward, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.05, 0.16)) if fore else ((0.0, 1.0) if side < 0 else (-0.06, 0.16))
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
            # the claws: pale facets on the front of the paw
            return CLAW if c[2] < path[-1][2] - 0.6 * rows[-1][4] else PAW
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 0.12), c[2]])), smooth(0.10, 0.16, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.003, end="flat", jitter=0.001 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump up, over and down to the tip, and the half-depth
    ((0.0, 0.165, 0.140), 0.022),
    ((0.0, 0.175, 0.162), 0.036),
    ((0.0, 0.226, 0.181), 0.040),
    ((0.0, 0.274, 0.194), 0.036),
    ((0.0, 0.306, 0.222), 0.035),
    ((0.0, 0.308, 0.257), 0.034),
    ((0.0, 0.282, 0.284), 0.030),
    ((0.0, 0.248, 0.298), 0.022),
    ((0.0, 0.226, 0.301), 0.012),
]


def tail(m, level):
    """A plume rising from the rump and curling over: white along its middle,
    black at the edges, shaggy, as painted."""
    rows = [TAIL[i] for i in (0, 1, 2, 4, 5, 6, 7, 8)] if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 8)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = []
    for r, (p, (t, u, v), (_, w)) in enumerate(zip(path, fr, rows)):
        pts = poly(sides, w * 1.15, w, math.pi / 2)
        if level == 0 and 1 <= r < len(rows) - 1:
            pts = [(x * (1.0 + 0.12 * (-1) ** (q + r)), y * (1.0 + 0.12 * (-1) ** (q + r))) for q, (x, y) in enumerate(pts)]
        rings.append(place(p, u, v, pts))
    wid = [w for _, w in rows]

    def col(c, i, j):
        i = min(max(i, 0), len(rows) - 1)
        if i >= len(rows) - 1:
            return COAT  # the black tip
        if abs(c[0]) < 0.55 * wid[i] * 1.15 and i >= 1:
            return mix(WHITE, WHITE_SHADE, 0.5 * smooth(0.0, -0.01, (c - path[i]) @ fr[i][2]))
        return COAT

    end = path[-1] + (path[-1] - path[-2]) * 0.6
    skin(m, rings, col, start="flat", end=tuple(end), jitter=0.0012 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.16, -0.08])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.15, 0.21, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# With no neck bone the graze motor tips the head alone; as on the raccoon, the
# head joint sits low at the chest front so the neck swings down with the head.
FEED = {"feed_head": 1.25, "feed_crouch": 0.0}

# The game's rig (library/creatures/badger.json "rig", which the skunk takes
# through `like`: the raccoon's bones and roles). One bone a leg and no neck
# bone. Joints in metres at the traced size (build() applies SCALE), and the
# blend past each joint.
BONES = [
    ("body", None, (0.0, 0.15, 0.02), 0.0),
    ("head", "body", (0.0, 0.125, -0.100), 0.04),  # low in the chest, so the neck swings down with the head (FEED)
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.008),
    ("ear_r", "head", tuple(EAR_BASE), 0.008),
    ("leg_fl", "body", (-0.055, 0.15, -0.088), 0.03),
    ("leg_fr", "body", (0.055, 0.15, -0.088), 0.03),
    ("leg_hl", "body", (-0.060, 0.16, 0.115), 0.03),
    ("leg_hr", "body", (0.060, 0.16, 0.115), 0.03),
    ("tail", "body", (0.0, 0.17, 0.145), 0.015),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+head", neck, ()), ("head", "head", head, ()),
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

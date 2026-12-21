"""Raccoon, traced from refs/raccoon_sheet.jpg (the user's four-view sheet).

Started from the red fox (fox.py): the same parts, the tables traced from
the side, top and front panels, which are all drawn at one scale, at 0.60 m
nose to rump. Against the fox: a deep, rounded body hunched highest over
the hips on short legs, plantigrade hind feet flat from heel to toe, a
short broad head with a cheek ruff, a pointed muzzle, round ears with pale
rims, the black mask with white brows and muzzle, and a thick tail with
dark rings. On the raccoon's rig (library raccoon.json): one bone a leg and
no neck bone, so the neck skin rides on body and head, as the rabbit's.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "raccoon"
TITLE = "Raccoon"
GAME_CREATURE = "raccoon"  # the library creature compare.py sets it against
SCALE = 1.0  # traced at a real raccoon's size; see the size note sent to the user
HEAD_FOCUS = tuple(np.array([0.0, 0.33, -0.27]) * SCALE)  # where views.py and compare.py aim their head shots
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# The side panel's shadow joins the paws: a floor cut just above the soles.
# Between the legs the corner mask is unreliable, so the belly and legs were
# read off the gridded panel.
REFS = {
    "side": dict(image="refs/raccoon_sheet.jpg", crop=(1080, 120, 1890, 600), nose_px=16, rump_px=605,
                 ground_px=441, nose_z=-0.35, length=0.60, floor_cut=436),
    "top": dict(image="refs/raccoon_sheet.jpg", crop=(130, 720, 950, 980), nose_px=30, rump_px=620,
                mid_px=125, nose_z=-0.35, length=0.60, bg="rows", edge="top"),
}


COAT = rgb(122, 104, 88)       # the grey-brown sides, mottled
COAT_TOP = rgb(108, 92, 78)   # the darker back
COAT_LIGHT = rgb(150, 132, 112)  # the paler haunch and flank facets
BELLY = rgb(98, 84, 72)        # under the body and the chest, darker
LEG = rgb(96, 80, 68)          # the legs darken toward the paws
PAW = rgb(76, 66, 58)
MASK = rgb(52, 42, 35)         # the black mask across the eyes
WHITE = rgb(224, 214, 200)     # brows, muzzle, the ear rims
CHEEK = rgb(192, 178, 160)     # the pale cheek ruff below the mask
BRIDGE = rgb(78, 62, 52)       # the dark stripe down the bridge of the nose
FACE = rgb(140, 120, 98)       # forehead and crown
EAR_BACK = rgb(70, 56, 46)
EAR_IN = rgb(110, 92, 78)
RING_DARK = rgb(52, 42, 35)    # the tail's dark rings and tip
RING_LIGHT = rgb(176, 152, 122)  # the tan rings between
NOSE = rgb(36, 32, 28)
LID = rgb(36, 30, 26)
EYE = rgb(14, 12, 11)
ACCENTS = [NOSE, LID, EYE, MASK, RING_DARK, WHITE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, back, belly, half-width, keel: the back from the side view, widths from the top view
    (-0.195, 0.330, 0.225, 0.060, 0.45),  # chest front
    (-0.165, 0.370, 0.175, 0.085, 0.38),
    (-0.120, 0.378, 0.158, 0.097, 0.36),  # behind the shoulders
    (-0.070, 0.380, 0.148, 0.101, 0.45),
    (-0.010, 0.385, 0.142, 0.108, 0.55),  # the round belly
    (0.050, 0.390, 0.142, 0.110, 0.58),
    (0.100, 0.390, 0.150, 0.112, 0.55),   # the hunch, over the hips
    (0.150, 0.383, 0.165, 0.110, 0.50),
    (0.200, 0.360, 0.185, 0.095, 0.50),
    (0.235, 0.325, 0.210, 0.068, 0.50),
    (0.255, 0.290, 0.235, 0.038, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a round back, full sides and a broad,
    rounded belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.13 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(BELLY, COAT, smooth(0.17, 0.24, y))
    col = mix(col, COAT_TOP, smooth(0.33, 0.39, y))
    # paler facets over the haunch and the flank, as painted
    col = mix(col, COAT_LIGHT, 0.6 * smooth(0.10, 0.18, z) * smooth(0.36, 0.30, y) * smooth(0.20, 0.26, y))
    col = mix(col, COAT_LIGHT, 0.35 * (0.5 + 0.5 * hash3(np.array([x, y, z]) * 9.1)))  # the painted mottle
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # the shaggy fringe under the belly: the lower side points in and out, ring by ring
            half = [(x * (1 + 0.06 * (1 if (i + q) % 2 else -1)), y) if q >= len(half) - 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 0.28, -0.20), end=(0, 0.27, 0.262), jitter=0.0016 if level == 0 else 0.0012,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: a short thick neck from inside the shoulders into the back of the head
    (-0.110, 0.365, 0.200, 0.090),
    (-0.145, 0.385, 0.205, 0.088),
    (-0.172, 0.395, 0.218, 0.082),
    (-0.198, 0.390, 0.245, 0.070),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate(NECK):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:  # a shaggy ruff, small, as on the bear
            half = [(x * (1 + 0.05 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    def col(c, *_):
        return mix(BELLY, mix(COAT, FACE, 0.4), smooth(0.25, 0.32, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.33, -0.215), jitter=0.002 if level == 0 else 0.001, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.330, -0.190])


HEAD_NOSE = np.array([0.0, 0.285, -0.355])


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
# A broad skull whose cheek ruff flares to 0.107 m a side below the mask
# (front panel), a flat forehead, then a short pointed muzzle to a black nose.
# Eyes 3.8 cm either side of the midline (front panel).


HEAD = [  # in metres, from the side view's outline, widths from the front and top views
    (0.04, (0.072, 0.085, 0.095, 0.92, 1.05, 0.026)),
    (0.20, (0.074, 0.091, 0.076, 0.94, 1.04, 0.033)),
    (0.35, (0.066, 0.084, 0.059, 1.00, 0.98, 0.022, 0.70)),
    (0.48, (0.052, 0.073, 0.046, 1.04, 0.94, 0.006, 0.55)),
    (0.62, (0.038, 0.054, 0.036, 0.96, 0.96, 0.0, 0.40)),
    (0.76, (0.029, 0.034, 0.027, 0.92, 0.92, 0.0, 0.36)),
    (0.88, (0.021, 0.021, 0.018, 0.90, 0.86, 0.0, 0.40)),
    (0.95, (0.015, 0.013, 0.012, 0.92, 0.80, 0.0, 0.50)),
]


# The mask, painted by position: the top and bottom edges of the black band
# through the eyes, along z, from the side panel. It narrows to a point toward
# the nose and widens back and down to the jaw; the white brow sits over it,
# the dark stripe runs down the middle of the face between the eyes.
MASK_Z = [-0.318, -0.300, -0.272, -0.240, -0.210, -0.185]
MASK_TOP = [0.300, 0.322, 0.346, 0.352, 0.342, 0.330]
MASK_BOT = [0.294, 0.296, 0.300, 0.283, 0.262, 0.248]
BROW = 0.016     # the white brow's depth over the mask
STRIPE = 0.013   # the dark stripe's half-width


def mask_top(z):
    return float(np.interp(z, MASK_Z, MASK_TOP))


def mask_bot(z):
    return float(np.interp(z, MASK_Z, MASK_BOT))


def head_s(z):
    return (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])


def face_colour(c):
    x, y, z = c
    s = head_s(z)
    ay = HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * s  # the head axis here
    if s >= 0.97 or (s >= 0.88 and y > ay - 0.006):
        return NOSE
    if y < ay - 0.022:  # the lower jaw and chin: white at the front, the throat darker
        return WHITE if s > 0.45 else mix(CHEEK, BELLY, smooth(0.35, 0.0, s))
    top, bot = mask_top(z), mask_bot(z)
    if abs(x) < STRIPE and y > bot and 0.20 < s:
        return BRIDGE  # the dark stripe between the eyes, down to the nose
    if bot < y < top and -0.318 < z < -0.195:
        return MASK
    if top <= y < top + BROW and -0.305 < z < -0.205:
        return WHITE  # the brow
    if z < -0.300:
        return WHITE  # the muzzle
    if z >= -0.205 and y < top + 0.004:
        return CHEEK  # the pale ruff behind the mask
    return FACE


def _band(z0, z1, near=None):
    """Where a cut applies: z0 < z < z1, and within `near` of the mask's middle height."""
    def where(P):
        if not z0 < P[2] < z1 or abs(P[0]) < STRIPE * 0.5:
            return False
        return near is None or abs(P[1] - 0.5 * (mask_top(P[2]) + mask_bot(P[2]))) < near
    return where


# each edge of the mask, and the stretch of face it is cut along
MASK_EDGES = [
    (lambda P: P[1] - mask_top(P[2]), _band(-0.32, -0.19, 0.05)),
    (lambda P: P[1] - mask_bot(P[2]), _band(-0.32, -0.19, 0.05)),
    (lambda P: P[1] - mask_top(P[2]) - BROW, _band(-0.31, -0.20, 0.05)),
    (lambda P: abs(P[0]) - STRIPE, lambda P: -0.34 < P[2] < -0.24 and P[1] > mask_bot(P[2])),
]


EYE_S = 0.48
EYE_UP = 0.022  # the eye's centre above the head axis: 0.33 m up, as on the sheet


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.003,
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
            ring.append((x * 0.0115, y * 0.0085 - 0.0020 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005, depth=0.003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0014)
    return t, u, v


EAR_BASE = np.array([0.058, 0.392, -0.200])


EAR_TIP = np.array([0.090, 0.448, -0.190])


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
    rows = [(-0.40, 0.018, 0.010), (-0.05, 0.035, 0.015), (0.35, 0.036, 0.014), (0.70, 0.026, 0.011), (0.92, 0.012, 0.006)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if f > 0.62:
            return WHITE  # the pale rim round the top
        if j in (0, 2):
            return mix(EAR_IN, WHITE, smooth(0.2, 0.6, f))  # the pale edges
        return EAR_IN if j == 1 else EAR_BACK

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore stands back and the far hind forward (leg()).


FORE = [
    (0.058, -0.110, 0.330, 0.020, 0.030, 0.030),  # top of the shoulder blade, inside the body
    (0.072, -0.130, 0.270, 0.035, 0.050, 0.050),  # shoulder mass
    (0.075, -0.140, 0.200, 0.033, 0.042, 0.045),  # upper arm
    (0.073, -0.126, 0.140, 0.030, 0.036, 0.040),  # elbow
    (0.070, -0.120, 0.090, 0.026, 0.030, 0.030),  # forearm
    (0.070, -0.117, 0.040, 0.024, 0.026, 0.026),  # wrist
    (0.070, -0.128, 0.014, 0.030, 0.045, 0.028),  # paw
    (0.070, -0.130, 0.0, 0.030, 0.050, 0.030),    # sole
]


HIND = [
    (0.055, 0.150, 0.330, 0.025, 0.050, 0.050),   # hip
    (0.075, 0.170, 0.270, 0.040, 0.080, 0.080),   # haunch
    (0.080, 0.170, 0.200, 0.037, 0.065, 0.070),   # thigh
    (0.076, 0.160, 0.150, 0.030, 0.045, 0.050),   # stifle
    (0.072, 0.185, 0.100, 0.025, 0.035, 0.035),   # running down and back to the heel
    (0.070, 0.210, 0.048, 0.024, 0.030, 0.030),   # ankle
    (0.070, 0.190, 0.015, 0.028, 0.060, 0.045),   # the foot, flat from heel to toes
    (0.070, 0.190, 0.0, 0.028, 0.058, 0.045),     # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 5, 6, 7) if fore else (0, 1, 3, 5, 6, 7)
        rows = [rows[i] for i in keep]
    # the far fore stands a little back of the near one, the far hind forward, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (0.05, 0.30)) if fore else ((0.0, 1.0) if side < 0 else (-0.08, 0.30))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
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
        body_c = body_colour(np.array([c[0], max(c[1], 0.20), c[2]]))
        return mix(mix(PAW, LEG, smooth(0.03, 0.10, c[1])), body_c, smooth(0.14, 0.24, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.003, end="flat", jitter=0.001 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down and back to the tip, and the half-width
    ((0.0, 0.320, 0.215), 0.030),
    ((0.0, 0.280, 0.250), 0.040),
    ((0.0, 0.230, 0.285), 0.047),
    ((0.0, 0.180, 0.320), 0.050),
    ((0.0, 0.140, 0.355), 0.050),
    ((0.0, 0.105, 0.390), 0.046),
    ((0.0, 0.082, 0.420), 0.036),
]
TAIL_TIP = (0.0, 0.070, 0.447)


RING = 0.052       # one dark ring and one tan ring along the tail
RING_DARK_LEN = 0.024
RING_START = 0.05  # the root, in the body's coat


def tail(m, level):
    """A thick round tail with five dark rings and a dark tip. The rings of
    faces sit on the bands' edges, so each band is a whole ring of faces;
    rows spaced evenly blurred the rings into two or three smudges."""
    pts = np.array([p for p, _ in TAIL] + [TAIL_TIP])
    ws = [w for _, w in TAIL] + [0.0]
    seg = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    end = seg[-2]  # the last ring; the tip closes the tail beyond it
    if level == 0:
        st = [0.0, 0.025, RING_START]
        k = 0
        while True:
            for d in (RING_DARK_LEN, RING):
                v = RING_START + k * RING + d
                if v < end - 0.004:
                    st.append(v)
            k += 1
            if RING_START + k * RING >= end:
                break
        st.append(end)
    else:
        st = list(seg[:-1][[0, 2, 3, 5, 6]])
    path = [np.array([np.interp(v, seg, pts[:, i]) for i in range(3)]) for v in st]
    wid = [float(np.interp(v, seg, ws)) for v in st]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, wid)]

    def col(c, i, j):
        if i < 0:
            return mix(COAT, COAT_TOP, 0.5)
        if i >= len(st) - 1:
            return RING_DARK  # the dark tip
        mid = 0.5 * (st[i] + st[i + 1])
        if mid < RING_START:
            return mix(COAT, COAT_TOP, 0.5)
        return RING_DARK if ((mid - RING_START) % RING) < RING_DARK_LEN else RING_LIGHT

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.0012 if level == 0 else 0.0, seed=7, organic=0.5 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.30, -0.12])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.28, 0.38, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# With no neck bone the graze motor tips the head alone; about a joint in the
# skull that left the nose 14 cm off the ground. As on the jackrabbit, the head
# joint sits low at the chest front and the head turns 1.25 rad, which puts the nose
# on the ground just ahead of the fore paws. One-bone legs can't bend, so no crouch.
FEED = {"feed_head": 1.25, "feed_crouch": 0.0}

# The game's rig (library/creatures/raccoon.json "rig"): one bone a leg and no
# neck bone, so the neck skin rides on body and head. Joints in metres at the
# traced size (build() applies SCALE), and the blend past each joint.
BONES = [
    ("body", None, (0.0, 0.26, 0.02), 0.0),
    ("head", "body", (0.0, 0.20, -0.17), 0.06),  # low in the chest, so the neck swings down with the head (FEED)
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.072, 0.24, -0.13), 0.05),
    ("leg_fr", "body", (0.072, 0.24, -0.13), 0.05),
    ("leg_hl", "body", (-0.075, 0.26, 0.17), 0.05),
    ("leg_hr", "body", (0.075, 0.26, 0.17), 0.05),
    ("tail", "body", (0.0, 0.31, 0.225), 0.03),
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

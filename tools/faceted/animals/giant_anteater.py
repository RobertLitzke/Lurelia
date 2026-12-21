"""Giant anteater, traced from refs/giant_anteater_sheet.jpg (the user's four-view sheet).

Built from the bear (bear.py): body rings, neck slices, heavy one-bone legs, organic
facets. What differs: the head is a long tapering tube on a curved axis that runs down
to a small nose pad, the fore feet are knuckle-walking fists with the claws curled under
(painted as facets), and the tail is a big flag, deep and narrow, hanging back and down
from the rump with shaggy locks along its edges (red_squirrel.py's plume, laid out as
vertical slices). Markings by place: the black diagonal band from the throat over the
shoulder with its white edge behind it, pale fore legs with a black wrist band, darker
hind quarters and legs.

The sheet's backdrop is a soft gradient no `--bg` cut cleanly (every cut took the floor
shadow in and filled the gap between the legs): the side and top panels use masks cut
along the painted outline (`refs/giant_anteater_side_mask.png`, `_top_mask.png`). The
front panel is at the side panel's scale and gave the widths of the legs and head.

Traced at 2.3 m nose to tail tip and 1.05 m at the hump, the voxel anteater's size.
The library rig (giant_anteater.json): body, neck, head, tail_1, tail_2 and four
one-bone legs; the ears are tagged `head`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "giant_anteater"
TITLE = "Giant anteater"
GAME_CREATURE = "giant_anteater"
HEAD_FOCUS = (0.0, 0.70, -0.90)  # after SCALE
SCALE = 1.0
ORGANIC = 1.0
REFS = {
    # crop pixels: nose tip x 24, tail tip x 1139, ground y 530; the length is nose to tail tip
    "side": dict(image="refs/giant_anteater_sheet.jpg", crop=(1320, 200, 2480, 770), nose_px=24, rump_px=1139,
                 ground_px=530, nose_z=-1.15, length=2.3, mask="refs/giant_anteater_side_mask.png"),
    "top": dict(image="refs/giant_anteater_sheet.jpg", crop=(150, 930, 1270, 1250), nose_px=15, rump_px=1105,
                mid_px=164, nose_z=-1.15, length=2.3, mask="refs/giant_anteater_top_mask.png"),
}


# Colours: medians over patches of the side panel.
COAT = rgb(121, 106, 93)        # the grey-brown fore back and neck
COAT_MID = rgb(134, 112, 95)    # the warmer middle of the back
BACK_LIGHT = rgb(146, 128, 112)  # the pale crest of the mane
HAUNCH = rgb(98, 82, 70)        # the darker hind quarters
FLANK = rgb(78, 64, 55)         # the shaggy lower flank
BELLY = rgb(58, 49, 44)
BLACK = rgb(42, 38, 35)
WHITE = rgb(211, 198, 179)
FORELEG = rgb(190, 178, 160)
FOREPAW = rgb(176, 160, 142)
HINDLEG = rgb(72, 60, 54)
HINDFOOT = rgb(92, 76, 67)
HEAD_C = rgb(150, 124, 105)
SNOUT = rgb(160, 133, 118)
HEAD_TOP = rgb(128, 110, 96)
EAR_IN = rgb(70, 56, 47)
TAIL = rgb(96, 80, 66)
TAIL_DARK = rgb(60, 51, 47)
TAIL_TIP = rgb(118, 102, 88)
NOSE = rgb(40, 36, 33)
CLAW = rgb(204, 194, 176)       # the hind feet's pale claws
CLAW_DARK = rgb(96, 84, 74)     # the fore claws, curled under the pale fists
LID = rgb(44, 34, 29)
EYE = rgb(12, 10, 9)
ACCENTS = [NOSE, LID, EYE, CLAW]


# ------------------------------------------------------------------ markings


def up_edge(z):
    """The black's upper edge: level under the head, then up the shoulder to the tip on the back."""
    return max(0.73, 0.735 + (z + 0.55) * 0.335)


def lo_edge(z):
    """The black's lower edge (the white's upper); in front of the shoulder the black runs
    down the chest to the fore leg."""
    if z < -0.42:
        return 0.50
    if z < -0.30:
        return 0.58 + (z + 0.42) * 1.0   # the black point running down the front of the shoulder
    return 0.70 + (z + 0.30) * 0.60


def wl_edge(z):
    """The white band's ragged lower edge behind the shoulder."""
    return 0.84 + z * 0.70


EDGE = 0.024   # the thin white line over the black
TIP = 0.06     # where the black runs out on the back; the white runs on to 0.22


def band(c):
    """The markings measured off the side panel (a metre grid over it): 'black', 'white',
    'pale' (the shoulder over the fore leg) or None."""
    x, y, z = abs(c[0]), c[1], c[2]
    up, lo = up_edge(z), lo_edge(z)
    if y > 0.99:
        return None                     # the spine stays grey between the two bands
    if z < TIP and lo <= y < up:
        return "black"
    if z < -0.47 and x < 0.13 and y < up:
        return "black"                  # the bib under the throat, between the fore legs
    if -0.58 < z < TIP and up <= y < up + EDGE:
        return "white"
    if -0.25 < z < 0.22 and wl_edge(z) <= y < (lo if z < TIP else up + EDGE):
        return "white"
    if -0.42 <= z <= -0.25 and y < lo:
        return "pale"
    return None


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_MID, smooth(-0.35, 0.0, z))
    col = mix(col, HAUNCH, smooth(0.05, 0.35, z))
    col = mix(col, BACK_LIGHT, 0.45 * smooth(0.96, 1.03, y))
    col = mix(col, FLANK, 0.7 * smooth(0.66, 0.50, y))
    col = mix(col, BELLY, smooth(0.48, 0.42, y))
    b = band(c)
    if b == "black":
        return BLACK
    if b == "white":
        return WHITE
    if b == "pale":
        return mix(FORELEG, WHITE, 0.3)
    return col


# each edge of the markings, cut into the faces so the band has the sheet's shape
# rather than whole facets' (near level only)
BAND_EDGES = [
    (lambda P: P[1] - up_edge(P[2]), lambda P: P[2] < TIP + 0.02 and P[1] < 0.99),
    (lambda P: P[1] - up_edge(P[2]) - EDGE, lambda P: -0.60 < P[2] < 0.22 and P[1] < 0.99),
    (lambda P: P[1] - lo_edge(P[2]), lambda P: -0.43 < P[2] < TIP + 0.02),
    (lambda P: P[1] - wl_edge(P[2]), lambda P: -0.26 < P[2] < 0.23 and P[1] < 0.99),
    (lambda P: P[2] + 0.25, lambda P: P[1] < lo_edge(P[2]) + 0.01),
    (lambda P: P[2] + 0.42, lambda P: P[1] < 0.66 and abs(P[0]) > 0.11),
]


def painted(m, rings, colour, level, **kw):
    """skin() with the markings' edges cut in, coloured by place afterwards."""
    tmp = Model()
    skin(tmp, rings, lambda c, *_: colour(c), **kw)
    V, T, _ = tmp.arrays()
    if level == 0:
        for f, where in BAND_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    tone = 0.03 + 0.06 * kw.get("organic", 0.0)
    m.add(V, T, [np.clip(colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the front and top views
    (-0.56, 0.88, 0.60, 0.15, 0.50),  # chest front: low on top, the neck skin makes the front of the hump
    (-0.48, 0.97, 0.52, 0.22, 0.50),
    (-0.38, 1.02, 0.48, 0.265, 0.55),  # the shoulders: as wide as the front panel, the legs' tops inside
    (-0.26, 1.035, 0.45, 0.26, 0.58),
    (-0.12, 1.03, 0.42, 0.235, 0.62),  # the shaggy fringe under the belly
    (0.02, 1.03, 0.41, 0.24, 0.64),
    (0.14, 1.035, 0.43, 0.245, 0.64),
    (0.26, 1.01, 0.47, 0.25, 0.62),   # the haunch
    (0.36, 0.96, 0.51, 0.235, 0.60),
    (0.44, 0.90, 0.57, 0.20, 0.60),
    (0.50, 0.83, 0.63, 0.14, 0.60),
]
BODY_FAR = (0, 2, 4, 6, 8, 10)


def section(top, bot, w, keel, level):
    """A rounded back, full sides, a deep shaggy belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.90 * w, top - 0.20 * d), (w, top - 0.46 * d),
                (0.94 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.84 * w, top - 0.12 * d), (w, top - 0.46 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and 0 < i < len(rows) - 1:
            # the shaggy fringe: the lower side points in and out, ring by ring
            half = [(x * (1 + 0.06 * (1 if (i + q) % 2 else -1)), y) if q >= len(half) - 3 and 0 < q < len(half) - 1
                    else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    painted(m, rings, body_colour, level, start=(0, 0.76, -0.60), end=(0, 0.74, 0.55),
            jitter=0.008 if level == 0 else 0.005, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width
    (-0.40, 1.00, 0.55, 0.19),   # started inside the hump
    (-0.50, 0.975, 0.57, 0.165),
    (-0.58, 0.95, 0.61, 0.14),
    (-0.65, 0.925, 0.645, 0.115),
    (-0.71, 0.895, 0.668, 0.096),
]
NECK_FAR = (0, 1, 3, 4)


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.82), (w, a * 0.10), (w * 0.94, -b * 0.45), (w * 0.58, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in NECK_FAR]
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:  # a shaggy mane, kept small (0.07 spiked the bear's crest when it fed)
            half = [(x * (1 + 0.035 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    painted(m, rings, body_colour, level, start="flat", end=(0, 0.78, -0.735), jitter=0.006 if level == 0 else 0.0,
            seed=1, organic=ORGANIC)


# The head: a tube on a curved axis from the poll down to the nose, its centre and
# vertical half-depth from the side panel's columns, half-widths from the top and front
# panels. z, centre y, vertical half-depth, half-width.
HEAD = [
    (-0.64, 0.800, 0.118, 0.098),   # behind the head joint: carries the skull back over the neck's end
    (-0.70, 0.792, 0.125, 0.096),   # the ears
    (-0.76, 0.775, 0.122, 0.090),
    (-0.82, 0.745, 0.110, 0.080),   # the eye
    (-0.88, 0.705, 0.094, 0.066),
    (-0.95, 0.655, 0.080, 0.054),
    (-1.02, 0.585, 0.070, 0.045),
    (-1.08, 0.528, 0.060, 0.040),
    (-1.125, 0.497, 0.046, 0.035),  # the nose pad
]
HEAD_FAR = (0, 2, 3, 5, 7, 8)
HEAD_TIP = np.array([0.0, 0.485, -1.158])
EYE_AT = np.array([0.0, 0.727, -0.83])


def head_half(w, a, b, level=0):
    """A rounded tube, a little flat on top, deeper than wide."""
    pts = [(0, a), (0.55 * w, 0.95 * a), (0.92 * w, 0.62 * a), (w, 0.12 * a), (0.96 * w, -0.38 * b),
           (0.72 * w, -0.80 * b), (0.32 * w, -0.98 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [np.array([0.0, c, z]) for z, c, _, _ in rows]
    fr = path_frames(path)
    rings = []
    for p, (t, u, v), (z, c, a, w) in zip(path, fr, rows):
        cos = math.sqrt(max(0.0, 1.0 - t[1] ** 2))  # half-depths are vertical: square to the axis they shrink
        rings.append(place(p, u, v, full_ring(head_half(w, a * cos, a * cos, level))))
    k = len(rings[0])

    def col(c, i, j):
        z = c[2]
        if z < -1.122:
            return NOSE
        side_j = min(j, k - 1 - j)
        base = mix(HEAD_C, SNOUT, smooth(-0.85, -1.0, z))
        if side_j <= 1:
            base = mix(base, HEAD_TOP, 0.6 * smooth(-0.95, -0.80, z))  # the grey crown and bridge
        if z > -0.86 and c[1] < min(up_edge(z), 0.70 + (z + 0.83) * 0.25):
            return BLACK  # the black throat under the jaw, behind and below the eye, running into the band
        return base

    skin(m, rings, col, start=(0.0, 0.80, -0.60), end=tuple(HEAD_TIP), jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: small and dark, set on the side of the head, looking out and a little forward
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([EYE_AT + np.array([0, 0.02, 0.02]), EYE_AT - np.array([0, 0.02, 0.02])])[0]
    n_lid = 8 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.35 + v * 0.05)  # prey: mostly out to the side
        c, n = surface_hit(HV, HT, EYE_AT + u * side * 0.5, -u * side)
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.014, y * 0.011))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.003, depth=0.004)
        # one closed skin: the lid band, its end cap sunk to the eyeball in the eye's colour
        skin(m, [outer, lid], lambda c, i, j: EYE if i >= 1 else LID, start="flat", end=ball)
    return t, u, v


EAR_BASE = np.array([0.070, 0.835, -0.695])
EAR_TIP = np.array([0.128, 0.890, -0.685])


def ear(m, level, side):
    """A small round ear on the side of the crown, cupped out and forward."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.70 * side, 0.15, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.45, 0.018, 0.016), (0.0, 0.032, 0.018), (0.45, 0.036, 0.016), (0.80, 0.028, 0.013), (1.0, 0.012, 0.008)]
    if level:
        rows = [rows[0], rows[1], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15, c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th, c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.0 < f < 0.85:
            return EAR_IN
        return HEAD_C

    skin(m, rings, col, start="flat", end=base + axis * L * 1.08, organic=0.0)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach, at the rest pose (legs square
# under the body); leg() strides them as the side panel stands them.


FORE = [
    (0.120, -0.42, 0.80, 0.070, 0.09, 0.09),   # top of the shoulder blade, inside the hump
    (0.155, -0.43, 0.64, 0.088, 0.11, 0.11),   # the shoulder, inside the body's outline
    (0.190, -0.44, 0.46, 0.110, 0.095, 0.105),  # elbow, shaggy behind
    (0.185, -0.43, 0.30, 0.088, 0.074, 0.080),  # forearm
    (0.180, -0.43, 0.21, 0.077, 0.066, 0.068),  # the black wrist band, one ring span
    (0.172, -0.43, 0.12, 0.075, 0.068, 0.062),
    (0.160, -0.42, 0.045, 0.082, 0.100, 0.070),  # the fist, curled in
    (0.155, -0.42, 0.0, 0.076, 0.100, 0.060),   # the knuckles it walks on
]
FORE_FAR = (0, 1, 2, 4, 5, 6, 7)

HIND = [
    (0.120, 0.24, 0.84, 0.080, 0.11, 0.11),    # hip, inside the rump
    (0.150, 0.23, 0.68, 0.092, 0.14, 0.13),    # the haunch, inside the body's outline
    (0.190, 0.21, 0.48, 0.105, 0.12, 0.11),    # thigh to the stifle
    (0.190, 0.245, 0.30, 0.082, 0.080, 0.085),  # shank
    (0.185, 0.265, 0.15, 0.068, 0.065, 0.070),  # ankle
    (0.180, 0.245, 0.05, 0.075, 0.110, 0.075),  # the long plantigrade foot
    (0.180, 0.235, 0.0, 0.075, 0.125, 0.075),
]
HIND_FAR = (0, 1, 2, 3, 4, 5, 6)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FORE_FAR if fore else HIND_FAR)]
    # as painted: the far fore leg reaches forward, the near one back; the far hind
    # leg is forward of the near one
    stride, top = ((0.07 if side < 0 else -0.07), 0.80) if fore else ((0.10 if side < 0 else -0.10), 0.85)
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 7 if level == 0 else 5
    rings = []
    for i, (p, (t, u, v), (x, z, y, w, f, b)) in enumerate(zip(path, path_frames(path, flip_up=False), rows)):
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides
            ca, sa = math.cos(ang), math.sin(ang)
            reach = b if sa > 0 else f
            shag = 1.0 + (0.08 * (1 if (i + q) % 2 else -1) if level == 0 and 2 <= i <= 3 else 0.0)  # shaggy
            pts.append((w * ca * shag, reach * sa * shag))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)
    foot = path[-1]
    band_i = next((k for k, r in enumerate(rows) if abs(r[2] - 0.21) < 1e-6), -9)

    def col(c, i, j):
        y = c[1]
        front = (c[2] - foot[2]) < -0.04
        inner = abs(c[0]) < abs(foot[0]) - 0.01
        if fore:
            if i == band_i:
                return BLACK  # the wrist band, between the rings at 0.21 and 0.12
            if y < 0.08:
                # the fist: the long claws curled under along its inner side and front
                return CLAW_DARK if (inner and y < 0.06) or (front and (inner or y < 0.035)) else FOREPAW
            if y < 0.66:
                return FORELEG
            return body_colour(c)
        if y < 0.08:
            return CLAW if front and y < 0.03 else HINDFOOT
        body_c = body_colour(np.array([c[0], max(c[1], 0.62), c[2]]))
        return mix(HINDLEG, body_c, smooth(0.50, 0.78, y))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.005 if level == 0 else 0.0,
         seed=3 + side + (0 if fore else 4), organic=0.8 * ORGANIC)


# ------------------------------------------------------------------ tail
# The flag: vertical slices from inside the rump down and back to the tip, deep and
# narrow, the lower edge in long locks. z, centre y, half-depth, half-width.


TAIL_ROWS = [
    (0.32, 0.82, 0.11, 0.10),
    (0.40, 0.765, 0.175, 0.12),
    (0.50, 0.66, 0.25, 0.125),
    (0.60, 0.585, 0.27, 0.12),
    (0.70, 0.500, 0.255, 0.125),
    (0.80, 0.430, 0.230, 0.125),
    (0.90, 0.395, 0.210, 0.115),
    (0.98, 0.385, 0.165, 0.095),
    (1.05, 0.375, 0.105, 0.065),
    (1.10, 0.365, 0.060, 0.040),
]
TAIL_FAR = (0, 2, 4, 6, 8, 9)
TAIL_END = (0.0, 0.36, 1.155)


def tail_half(w, a, level):
    if level == 0:
        return [(0, a), (0.6 * w, 0.85 * a), (w, 0.4 * a), (w, -0.15 * a), (0.8 * w, -0.65 * a), (0.4 * w, -0.92 * a), (0, -a)]
    return [(0, a), (0.8 * w, 0.6 * a), (w, -0.2 * a), (0.5 * w, -0.85 * a), (0, -a)]


def tail(m, level):
    rows = TAIL_ROWS if level == 0 else [TAIL_ROWS[i] for i in TAIL_FAR]
    rings = []
    for i, (z, c, a, w) in enumerate(rows):
        half = tail_half(w, a, level)
        if level == 0 and 1 <= i < len(rows) - 1:
            # shaggy: the side and lower points pushed out and in, ring by ring, as the painted locks
            half = [(x * (1 + 0.16 * (1 if (i + q) % 2 else -1)), y * (1 + (0.20 if y < 0 else 0.05) * (1 if (i + q) % 2 else -1)))
                    if 0 < q < len(half) - 1 else (x, y) for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    centre = {round(z, 3): cc for z, cc, _, _ in rows}

    def col(c, i, j):
        zc = min(centre, key=lambda zz: abs(zz - c[2]))
        rel = c[1] - centre[zc]
        col = mix(TAIL, TAIL_DARK, 0.7 * smooth(0.0, -0.15, rel))
        col = mix(col, TAIL_TIP, 0.45 * smooth(0.05, 0.18, rel) * smooth(0.5, 0.8, c[2]))
        return col

    skin(m, rings, col, start="flat", end=TAIL_END, jitter=0.006 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.75, -0.48])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.50, -0.70, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Feeding at an ant nest: the graze motor's 1.3 rad on the neck curls this long head back
# under the chest, so the head lifts 0.85 on the neck and the snout points about 60 degrees
# down, its tip 0.9 m ahead of the body's middle, just ahead of the fore feet. Measured on the
# posed export: the tip is 2 cm up at rest in the pose and touches the ground at the bottom
# of the nibble (feed_head + 0.08). No crouch: the legs are one bone each.
FEED = {"feed_head": -0.85}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/giant_anteater.json): bone, parent, joint in metres
# at the traced size, blend.
BONES = [
    ("body", None, (0.0, 0.75, -0.05), 0.0),
    ("neck", "body", (0.0, 0.70, -0.46), 0.30),
    ("head", "neck", (0.0, 0.80, -0.68), 0.10),
    ("tail_1", "body", (0.0, 0.80, 0.42), 0.12),
    ("tail_2", "tail_1", (0.0, 0.52, 0.72), 0.12),
    ("leg_fl", "body", (-0.18, 0.80, -0.43), 0.18),
    ("leg_fr", "body", (0.18, 0.80, -0.43), 0.18),
    ("leg_hl", "body", (-0.18, 0.84, 0.23), 0.18),
    ("leg_hr", "body", (0.18, 0.84, 0.23), 0.18),
]


def build(level=0, head_turn=20.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "head", ear, (-1,)), ("ear_r", "head", ear, (1,))]
    marks += [("fore_l", "leg_fl", leg, (-1, True, rest)), ("fore_r", "leg_fr", leg, (1, True, rest)),
              ("hind_l", "leg_hl", leg, (-1, False, rest)), ("hind_r", "leg_hr", leg, (1, False, rest)),
              ("tail", "tail_1+tail_2", tail, ())]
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

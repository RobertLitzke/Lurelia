"""Coyote, traced from refs/coyote_sheet.jpg (the user's four-view sheet).

Body, neck, legs and tail are traced from the side and top panels at 1.05 m nose
to rump. The face and ears are read point by point off the side and front
panels (2026-12-21): upright slices with a flat crown, the skull narrowing
through a stop to a long muzzle, a dark band back from each eye over pale cheeks, and
tall broad ears, dark in the hollow. The near level is kept at about the 874
triangles of the mesh it replaced in the game (refs/coyote-v3.json).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import kit  # noqa: E402
from kit import *  # noqa: E402,F401,F403

NAME = "coyote"
TITLE = "Coyote"
GAME_CREATURE = "coyote"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 0.80, -0.60)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the paws.
# The tables are traced at a real coyote's size (1.05 m nose to rump, 0.62 m
# at the shoulder); the game's voxel coyote is about 1.3 times that. The user chose
# halfway: 1.21 m nose to rump, 0.71 m at the shoulder. overlay.py undoes it.
SCALE = 1.15
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/coyote_sheet.jpg", crop=(1080, 40, 1820, 600), nose_px=31, rump_px=640,
                 ground_px=525, nose_z=-0.66, length=1.05, floor_cut=521),
    "top": dict(image="refs/coyote_sheet.jpg", crop=(140, 745, 935, 935), nose_px=17, rump_px=650,
                mid_px=101, nose_z=-0.66, length=1.05, bg="rows"),
}


COAT = rgb(168, 124, 84)       # tawny sides
COAT_TOP = rgb(160, 128, 96)  # grizzled grey-brown back
SADDLE = rgb(74, 61, 52)      # the dark patches over the back and the top of the tail
CREAM = rgb(218, 200, 168)     # throat, chest, belly, cheeks, inside the ears
FACE = rgb(176, 150, 124)      # forehead and crown, greyish
MUZZLE = rgb(206, 148, 92)     # the bridge of the muzzle, orange-tan
COAT_DARK = rgb(128, 90, 62)
LEG = rgb(176, 126, 80)
PAW = rgb(204, 166, 120)
NOSE = rgb(28, 24, 22)
TAIL_TIP = rgb(42, 36, 30)
LID = rgb(40, 32, 28)
EYE = rgb(14, 12, 11)
CROWN = rgb(150, 126, 106)     # the forehead, grey-brown
BAND = rgb(104, 86, 74)        # back from the eye
EAR_DARK = rgb(66, 48, 38)     # deep in the ear
EAR_BACK = rgb(182, 126, 78)
ACCENTS = [NOSE, TAIL_TIP, LID, EYE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (1.05 m nose to rump), widths from the top view; they carve the muscle groups:
    (-0.37, 0.55, 0.40, 0.065, 0.45),  # brisket
    (-0.33, 0.61, 0.35, 0.10, 0.32),
    (-0.27, 0.65, 0.32, 0.118, 0.30),  # under the shoulder mass
    (-0.20, 0.655, 0.315, 0.120, 0.32),
    (-0.13, 0.645, 0.315, 0.112, 0.38),  # the crease behind the shoulder
    (-0.05, 0.635, 0.32, 0.13, 0.48),  # ribcage, full
    (0.02, 0.635, 0.335, 0.132, 0.50),
    (0.09, 0.632, 0.355, 0.112, 0.48),  # flank hollow, the belly tucked up
    (0.16, 0.625, 0.37, 0.105, 0.45),  # under the haunch mass
    (0.24, 0.61, 0.39, 0.110, 0.45),
    (0.31, 0.58, 0.41, 0.09, 0.45),
    (0.36, 0.54, 0.44, 0.055, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a narrow back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.50 * w, top - 0.05 * d), (0.90 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def patch(c, scale, seed=0.0):
    """-1 to 1, the same for a whole patch of coat about 1 / `scale` metres across."""
    return hash3(np.floor(np.array([abs(c[0]), c[1], c[2]]) * scale) * 1.7 + seed)


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(CREAM, COAT, smooth(0.35, 0.43, y))  # pale belly
    col = mix(col, COAT_TOP, 0.7 * smooth(0.52, 0.60, y))
    # the grizzle: tawny broken by darker and paler patches, as the sheet's
    p = patch(c, 11.0)
    col = mix(col, COAT_DARK, 0.45 * max(0.0, p)) if p > 0 else mix(col, CREAM, 0.30 * -p)
    # the saddle: dark over the back from behind the shoulder to the loin
    sad = smooth(0.50, 0.57, y) * smooth(-0.22, -0.13, z) * smooth(0.27, 0.15, z)
    col = mix(col, SADDLE, (0.62 + 0.38 * patch(c, 14.0, 5.0)) * sad)
    # a pale edge in front of it, over the shoulders
    col = mix(col, CREAM, 0.55 * smooth(0.50, 0.57, y) * smooth(-0.30, -0.24, z) * smooth(-0.17, -0.21, z))
    # the chest front is cream
    return mix(col, CREAM, smooth(-0.28, -0.36, z) * smooth(0.58, 0.48, y))


def body(m, level):
    rows = [BODY[i] for i in ((0, 1, 2, 4, 5, 6, 7, 8, 10, 11) if level == 0 else (0, 2, 4, 6, 8, 11))]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.47, -0.39), end=(0, 0.50, 0.38), jitter=0.0025 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view; a thick ruff
    (-0.21, 0.645, 0.37, 0.095),
    (-0.29, 0.70, 0.37, 0.115),
    (-0.35, 0.745, 0.39, 0.11),
    (-0.40, 0.78, 0.44, 0.10),
    (-0.44, 0.775, 0.51, 0.092),
    (-0.455, 0.765, 0.565, 0.085),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate([NECK[q] for q in ((0, 1, 2, 3, 5) if level == 0 else (0, 2, 5))]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:
            # the ruff (not on the first slice, inside the shoulders): side points
            # pushed out and in, the pattern shifting each slice
            half = [(x * (1 + 0.07 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    zs = [z for z, *_ in NECK][::-1]
    crest = [t for _, t, _, _ in NECK][::-1]
    throat = [b for _, _, b, _ in NECK][::-1]

    def col(c, *_):
        # grey-tan ruff over the top and sides, a cream band down the throat
        hi, lo = np.interp(c[2], zs, crest), np.interp(c[2], zs, throat)
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        col = mix(CREAM, mix(COAT, COAT_TOP, 0.45), smooth(0.20, 0.42, f))
        p = patch(c, 12.0, 2.0)
        col = mix(col, COAT_DARK, 0.6 * p) if p > 0 else mix(col, CREAM, 0.4 * -p)
        return mix(col, SADDLE, 0.35 * smooth(0.70, 0.78, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.69, -0.49), jitter=0.008 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


# Upright slices of the face from behind the ears to the nose pad, read off the sheet:
# z, top, bottom, then (x, y) of the crown's corner, the temple (the top of the dark
# band), the band's lower edge, the cheek ruff and the jaw.
FACE_ROWS = [
    (-0.385, 0.750, 0.600, (0.045, 0.746), (0.076, 0.715), (0.086, 0.675), (0.082, 0.635), (0.045, 0.606)),
    (-0.450, 0.782, 0.572, (0.050, 0.779), (0.096, 0.722), (0.112, 0.682), (0.126, 0.632), (0.062, 0.578)),
    (-0.505, 0.768, 0.578, (0.044, 0.764), (0.080, 0.716), (0.094, 0.678), (0.096, 0.630), (0.050, 0.584)),
    (-0.545, 0.735, 0.583, (0.030, 0.730), (0.054, 0.698), (0.066, 0.668), (0.064, 0.630), (0.038, 0.588)),
    (-0.585, 0.690, 0.584, (0.020, 0.686), (0.034, 0.670), (0.041, 0.648), (0.043, 0.620), (0.028, 0.589)),
    (-0.632, 0.655, 0.586, (0.017, 0.652), (0.026, 0.642), (0.029, 0.626), (0.029, 0.610), (0.020, 0.590)),
    (-0.655, 0.641, 0.594, (0.013, 0.639), (0.019, 0.632), (0.020, 0.622), (0.017, 0.608), (0.011, 0.598)),
]


def head(m, level):
    rows = [FACE_ROWS[i] for i in (range(7) if level == 0 else (0, 1, 3, 5, 6))]
    rings = [np.array([(x, y, r[0]) for x, y in full_ring([(0.0, r[1]), *r[3:], (0.0, r[2])])]) for r in rows]
    n, k = len(rows), len(rings[0])

    def col(c, i, j):
        q = min(j, k - 1 - j)  # 0 the top, 1 corner to temple, 2 the band, 3 cheek, 4 jaw, 5 under
        z = c[2]
        if i >= n - 2:
            return NOSE if q <= 2 else CREAM
        if q == 0:
            return mix(CROWN, MUZZLE, smooth(-0.50, -0.58, z))
        if q == 1:
            return mix(mix(CROWN, COAT_TOP, 0.4), MUZZLE, smooth(-0.50, -0.55, z))
        if q == 2:
            return mix(BAND, mix(MUZZLE, CREAM, 0.25), smooth(-0.515, -0.555, z))
        if q == 3:
            return mix(mix(CREAM, COAT_TOP, 0.30), CREAM, smooth(-0.44, -0.50, z))
        return CREAM

    fit, kit.RING_FIT = kit.RING_FIT, False  # the corners are the shape
    skin(m, rings, col, start="flat", end=(0.0, 0.619, -0.665), seed=2)
    kit.RING_FIT = fit

    # Eyes: a slanted dark almond on the slope between the brow and the muzzle, turned forward
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    for side in (-1, 1):
        s3 = np.array([side, 1.0, 1.0])
        look = unit(np.array([0.72, 0.10, -0.70]) * s3)
        c, nrm = surface_hit(HV, HT, np.array([0.053, 0.700, -0.528]) * s3 + look * 0.2, -look)
        o = unit(nrm + 0.35 * look)
        tt = unit(np.array([-0.55 * side, -0.32, -0.75]))  # toward the nose, dropping
        tt = unit(tt - o * (tt @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        q = 6 if level == 0 else 4
        ring = [(math.cos(a) * 0.0185, math.sin(a) * 0.0105) for a in (2 * math.pi * i / q for i in range(q))]
        outer, _, ball = seat_eye(HV, HT, c, o, tt, vv, [(x * 1.35, y * 1.45) for x, y in ring], lift=0.0008, sink=0.002, depth=0.0)
        lid = np.array([ball + tt * x + vv * y for x, y in ring])
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.003)


EAR_BASE = np.array([0.076, 0.752, -0.435])


EAR_TIP = np.array([0.122, 0.892, -0.445])


def ear(m, level, side):
    """A tall ear, broad at the base, its hollow open forward and out: a pale rim
    of fur round a dark middle."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.50 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow into the skull, so no corner hangs beside it
    rows = [(-0.30, 0.030, 0.024), (0.08, 0.052, 0.038), (0.50, 0.045, 0.028), (0.86, 0.021, 0.012)]
    if level:
        rows = [rows[0], rows[1], rows[2]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # front edge, the hollow's two sides, the other edge, the back
        rings.append(np.array([c + across * w, c + across * w * 0.30 - face * th * 0.5, c - across * w * 0.30 - face * th * 0.5,
                               c - across * w, c - face * th * 1.3]))

    def col(c, i, j):
        if j in (0, 1, 2):
            if i >= len(rows) - 1:
                return mix(EAR_BACK, CREAM, 0.4)
            return EAR_DARK if j == 1 else CREAM
        return mix(EAR_BACK, SADDLE, 0.35 * smooth(0.4, 0.9, (c - base) @ axis / L))

    fit, kit.RING_FIT = kit.RING_FIT, False
    skin(m, rings, col, start="flat", end=tip)
    kit.RING_FIT = fit


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps forward and the far hind further (leg()).


FORE = [
    (0.045, -0.20, 0.56, 0.030, 0.045, 0.045),  # top of the shoulder blade
    (0.092, -0.25, 0.49, 0.042, 0.075, 0.075),  # shoulder mass
    (0.098, -0.30, 0.42, 0.044, 0.060, 0.065),  # point of the shoulder, upper arm
    (0.092, -0.26, 0.33, 0.040, 0.050, 0.060),  # elbow
    (0.085, -0.255, 0.25, 0.031, 0.037, 0.037),  # forearm
    (0.080, -0.252, 0.16, 0.025, 0.029, 0.029),
    (0.078, -0.252, 0.10, 0.027, 0.031, 0.030),  # wrist
    (0.078, -0.262, 0.055, 0.027, 0.030, 0.030),  # pastern
    (0.078, -0.282, 0.028, 0.034, 0.050, 0.036),  # paw
    (0.078, -0.290, 0.0, 0.034, 0.058, 0.036),   # sole
]


HIND = [
    (0.045, 0.23, 0.535, 0.030, 0.060, 0.060),   # hip
    (0.092, 0.25, 0.47, 0.050, 0.125, 0.115),   # haunch
    (0.094, 0.245, 0.37, 0.048, 0.110, 0.100),  # thigh
    (0.090, 0.235, 0.29, 0.040, 0.070, 0.070),  # stifle
    (0.084, 0.27, 0.22, 0.033, 0.045, 0.050),   # gaskin
    (0.080, 0.315, 0.16, 0.028, 0.035, 0.045),  # hock, pointed behind
    (0.078, 0.315, 0.10, 0.025, 0.030, 0.030),  # hind cannon
    (0.078, 0.31, 0.055, 0.026, 0.030, 0.030),
    (0.078, 0.29, 0.028, 0.032, 0.050, 0.036),  # paw
    (0.078, 0.282, 0.0, 0.032, 0.058, 0.036),   # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 6, 9) if fore else (0, 1, 3, 5, 9)
    else:
        keep = (0, 1, 3, 4, 6, 7, 8, 9) if fore else (0, 1, 2, 3, 5, 6, 8, 9)
    rows = [rows[i] for i in keep]
    # the far legs (side 1) stand a little forward of the near ones, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (-0.04, 0.62)) if fore else ((0.0, 1.0) if side < 0 else (-0.11, 0.58))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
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
        if i >= n - 2 + level:
            return mix(PAW, NOSE, 0.75) if i == n - 2 and c[1] < 0.012 and c[2] < path[-1][2] - 0.03 else PAW  # the claws
        body_c = body_colour(np.array([c[0], max(c[1], 0.40), c[2]]))
        leg_c = mix(LEG, PAW, 0.5 * smooth(0.22, 0.08, c[1]))
        return mix(leg_c, body_c, smooth(0.30, 0.42, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.005, end="flat", jitter=0.002 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down and back to the tip; side view centre, top view half-width
    ((0.0, 0.55, 0.29), 0.036),
    ((0.0, 0.51, 0.345), 0.046),
    ((0.0, 0.43, 0.38), 0.054),
    ((0.0, 0.345, 0.41), 0.058),
    ((0.0, 0.27, 0.445), 0.052),
    ((0.0, 0.21, 0.475), 0.036),
]


def tail(m, level):
    rows = [TAIL[i] for i in ((0, 1, 3, 4, 5) if level == 0 else (0, 2, 3, 5))]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 4
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]
    tip = (0.0, 0.165, 0.50)

    def col(c, *_):
        col = mix(COAT, COAT_TOP, 0.4)
        col = mix(col, SADDLE, 0.6 * smooth(0.35, 0.55, c[1]))
        return mix(col, TAIL_TIP, smooth(0.30, 0.24, c[1]))

    skin(m, rings, col, start="flat", end=tip, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.55, -0.22])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.55, 0.78, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/coyote.json "rig"): bone, parent, joint in
# metres on the rest pose (standing square, head straight) at the traced size
# (build() applies SCALE), and how far past the joint the surface blends from
# the parent's turn into the bone's own. The neck skin is split three ways:
# body behind the neck's joint, neck, head past the head's. The fore legs'
# lower joint is the wrist and the hind legs' the hock, the narrowest rows.
BONES = [
    ("body", None, (0.0, 0.50, 0.0), 0.0),
    ("neck", "body", (0.0, 0.54, -0.24), 0.12),
    ("head", "neck", (0.0, 0.68, -0.40), 0.07),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.09, 0.46, -0.27), 0.10),
    ("leg_fl_low", "leg_fl", (-0.085, 0.27, -0.255), 0.05),
    ("leg_hl", "body", (-0.085, 0.50, 0.24), 0.10),
    ("leg_hl_low", "leg_hl", (-0.08, 0.17, 0.31), 0.05),
    ("leg_fr", "body", (0.09, 0.46, -0.27), 0.10),
    ("leg_fr_low", "leg_fr", (0.085, 0.27, -0.255), 0.05),
    ("leg_hr", "body", (0.085, 0.50, 0.24), 0.10),
    ("leg_hr_low", "leg_hr", (0.08, 0.17, 0.31), 0.05),
    ("tail", "body", (0.0, 0.55, 0.30), 0.04),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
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
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

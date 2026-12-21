"""Coyote, traced from refs/coyote_sheet.jpg (the user's four-view sheet).

Started from the cow elk (cow_elk.py): same structure (body rings, neck
slices, head rows, traced leg tables), the tables traced from the side and top
panels at 1.05 m nose to rump. A canid instead of a deer: a long narrow muzzle
with a nose pad, big upright ears, slim legs on paws with claws, and a bushy
tail hanging behind the hocks.

No longer the game's coyote (2026-12-13): library/meshes/coyote.json is
another model's coyote-v3 (refs/coyote-v3.json) with larger eyes and a
smoother coat, made by retouch.py; export.py won't overwrite it without
--force. This module stays the canid template the wolves came from.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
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
COAT_TOP = rgb(156, 132, 110)  # grizzled grey-brown back
SADDLE = rgb(104, 90, 80)      # the dark patches over the back and the top of the tail
CREAM = rgb(218, 200, 168)     # throat, chest, belly, cheeks, inside the ears
FACE = rgb(176, 150, 124)      # forehead and crown, greyish
MUZZLE = rgb(206, 148, 92)     # the bridge of the muzzle, orange-tan
LEG = rgb(176, 126, 80)
PAW = rgb(204, 166, 120)
NOSE = rgb(28, 24, 22)
TAIL_TIP = rgb(42, 36, 30)
LID = rgb(40, 32, 28)
EYE = rgb(14, 12, 11)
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


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(CREAM, COAT, smooth(0.34, 0.44, y))  # pale belly
    col = mix(col, COAT_TOP, smooth(0.53, 0.62, y))
    # the saddle: dark over the back from behind the shoulder to the loin
    sad = smooth(0.50, 0.60, y) * smooth(-0.24, -0.12, z) * smooth(0.24, 0.10, z)
    col = mix(col, SADDLE, 0.9 * sad)
    # the chest front is cream
    return mix(col, CREAM, smooth(-0.28, -0.36, z) * smooth(0.58, 0.48, y))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.47, -0.39), end=(0, 0.50, 0.38), jitter=0.0025 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view; a thick ruff
    (-0.22, 0.66, 0.37, 0.11),
    (-0.29, 0.70, 0.37, 0.115),
    (-0.35, 0.745, 0.39, 0.11),
    (-0.40, 0.78, 0.44, 0.10),
    (-0.44, 0.79, 0.51, 0.092),
    (-0.47, 0.785, 0.565, 0.085),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate(NECK):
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
        col = mix(CREAM, mix(COAT, COAT_TOP, 0.55), smooth(0.16, 0.30, f))
        return mix(col, SADDLE, 0.35 * smooth(0.66, 0.76, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.69, -0.49), jitter=0.008 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.69, -0.42])


HEAD_NOSE = np.array([0.0, 0.625, -0.665])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.76 * w, 0.98 * a), (brow * w, 0.80 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. The skull
# with its cheek ruff, a stop in front of the eyes (s 0.5), then a long narrow
# muzzle to the nose pad.


HEAD = [  # in metres, from the side view's columns and the top view's half-widths
    (0.04, (0.082, 0.112, 0.125, 0.90, 1.03)),
    (0.14, (0.088, 0.114, 0.113, 0.92, 1.03)),
    (0.24, (0.085, 0.111, 0.100, 0.96, 1.02)),
    (0.34, (0.077, 0.104, 0.088, 1.08, 0.98)),
    (0.42, (0.070, 0.095, 0.078, 1.10, 0.86)),
    (0.50, (0.056, 0.080, 0.072, 0.92, 0.84)),
    (0.58, (0.047, 0.062, 0.067, 0.86, 0.84)),
    (0.68, (0.045, 0.040, 0.061, 0.86, 0.84)),
    (0.78, (0.040, 0.032, 0.055, 0.86, 0.82)),
    (0.88, (0.031, 0.026, 0.042, 0.88, 0.80)),
    (0.96, (0.022, 0.020, 0.026, 0.88, 0.78)),
]


EYE_S = 0.42


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8, 10)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        return col_face(c, i, j, min(j, k - 1 - j))

    def col_face(c, i, j, side_j):
        if i >= len(rows) - 1:
            return NOSE if side_j <= 3 else mix(CREAM, NOSE, 0.45)  # nose pad over the lip
        s = ss[max(i, 0)]
        if s >= 0.94 and side_j <= 1:
            return NOSE  # the top of the nose pad
        low = (4 <= side_j <= half) if level == 0 else (3 <= side_j <= half)
        if low:
            # cream lips, chin and cheeks
            return mix(CREAM, mix(CREAM, MUZZLE, 0.35), smooth(0.2, 0.0, s))
        top = side_j <= 1
        base = mix(FACE, MUZZLE, smooth(0.40, 0.60, s) if top else smooth(0.30, 0.55, s))
        if s >= 0.66 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.6)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.002 if level == 0 else 0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: a thin dark lid line flush with the face around a black domed eye,
    # under the brow (an amber iris read oddly at this size; the user asked for black). Every point is cast onto the head's
    # surface (kit.surface_hit), as on the elk.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.75 - t * 0.30 + v * 0.1)  # a canid's eyes look further forward than an elk's
        c0 = head_at(EYE_S) + v * (0.34 * a)
        c, n = surface_hit(HV, HT, c0 + look * 0.3, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            # almond: pointed toward the nose, the front corner dropped, slanted
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.017, y * 0.0105 - 0.004 * max(0.0, x)))

        def on_face(x, y, lift):
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.1, -o)
            return (q if hit is None else hit) + o * lift

        outer = np.array([on_face(x, y, -0.0008) for x, y in ring])
        rim = np.array([on_face(x * 0.86, y * 0.82, 0.0010) for x, y in ring])
        iris = np.array([on_face(x * 0.78, y * 0.72, 0.0006) for x, y in ring])
        skin(m, [outer, rim, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=c + o * 0.0026)  # a black domed eye

    # Nostrils: comma slits on the front of the nose pad, cast onto it.
    tn, un, vn = path_frames([head_at(0.94), head_at(0.99)])[0]
    for side in (-1, 1):
        o = unit(un * side * 0.45 + tn * 0.9)
        c, _ = surface_hit(HV, HT, head_at(0.97) + un * side * 0.010 + vn * 0.004 + o * 0.1, -o)
        along = unit(vn * 0.6 + un * side * 0.6)  # the slit curls up and out
        across = unit(np.cross(o, along))
        sl = [c + along * 0.008 * math.cos(q * 2 * math.pi / 5) + across * 0.0035 * math.sin(q * 2 * math.pi / 5)
              for q in range(5)]
        sl = [(h if h is not None else q) + o * 0.0015 for q in sl for h in [surface_hit(HV, HT, q + o * 0.05, -o)[0]]]
        skin(m, [np.array(sl)], lambda *_: NOSE * 0.3, end=c + o * 0.0005)
    return t, u, v


EAR_BASE = np.array([0.064, 0.775, -0.43])


EAR_TIP = np.array([0.120, 0.893, -0.48])


def ear(m, level, side):
    """A tall pointed ear, broad across, cupped open to the front."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.25 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow and deep into the skull: a wide root at the
    # skull's edge left the ear's outer corner hanging in the air beside it
    rows = [(-0.34, 0.024, 0.018), (-0.04, 0.040, 0.030), (0.30, 0.047, 0.027), (0.62, 0.030, 0.018), (0.86, 0.013, 0.008)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # front edge, the hollow, the other front edge, the back
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        if j in (0, 1):
            return CREAM if i >= 0 else FACE
        back = mix(FACE, MUZZLE, 0.45)
        return mix(back, SADDLE, 0.45 * smooth(0.3, 0.9, (c - base) @ axis / L))

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps forward and the far hind further (leg()).


FORE = [
    (0.060, -0.19, 0.585, 0.022, 0.045, 0.045),  # top of the shoulder blade
    (0.095, -0.26, 0.51, 0.046, 0.085, 0.075),  # shoulder mass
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
    (0.055, 0.23, 0.555, 0.026, 0.060, 0.060),   # hip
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
        keep = (0, 1, 3, 4, 6, 8, 9) if fore else (0, 1, 2, 4, 5, 7, 8, 9)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand a little forward of the near ones, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (-0.04, 0.62)) if fore else ((0.0, 1.0) if side < 0 else (-0.11, 0.58))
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
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 3:
            return PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.40), c[2]]))
        return mix(LEG, body_c, smooth(0.30, 0.42, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.005, end="flat", jitter=0.002 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    if level == 0:
        # claws: four dark points along the front of the paw
        sole = path[-1]
        for q in (-1.5, -0.5, 0.5, 1.5):
            at = sole + np.array([q * 0.016, 0.010, -rows[-1][4] * 0.92 + abs(q) * 0.008])
            d = unit(np.array([q * 0.15, -0.35, -1.0]))
            horn(m, [at, at + d * 0.010], 0.0055, 0.004, 3, 0.008, NOSE, tip_from=0.9, mid_col=NOSE, tip_col=NOSE)


TAIL = [  # centre line, from inside the rump down and back to the tip; side view centre, top view half-width
    ((0.0, 0.55, 0.29), 0.036),
    ((0.0, 0.51, 0.345), 0.046),
    ((0.0, 0.43, 0.38), 0.054),
    ((0.0, 0.345, 0.41), 0.058),
    ((0.0, 0.27, 0.445), 0.052),
    ((0.0, 0.21, 0.475), 0.036),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3, 5)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 5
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

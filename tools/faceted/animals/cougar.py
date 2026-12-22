"""Cougar, traced from refs/cougar_sheet.jpeg (the user's four-view sheet).

The head is _cat.py's, shared by all the big cats. The rest was built from the
lion and lioness (lion.py, lion_female.py): the same body section, two-bone legs and tail code, with the cougar's own
tables, traced from the side and top panels at 1.40 m nose to rump. A long
low tan cat with a small head, a white muzzle and chin with black marks at
the whisker pads, dark-backed ears, a plain neck pale down the throat and a
long thick tail with a black tip.

The side panel's mask is refs/cougar_side_mask.png: the `sat` cut, which is
clean everywhere but the white muzzle, joined with the corner cut round the
head. The front panel is about 1.17 times the top view's widths; the body's
widths are the top view's times 1.06, between the two.

The forms (cougar_juvenile, jaguar, tiger) are modules that swap this one's
colours and tables through _form.swapped, and add their markings through
MARKS, called after each part is built.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _cat  # noqa: E402
from kit import *  # noqa: E402,F401,F403

NAME = "cougar"
TITLE = "Cougar"
GAME_CREATURE = "cougar"
# Traced at 1.40 m nose to rump (the sheet's back is 0.86 m, its belly 0.38).
# The voxel cougar is 1.34 m nose to rump, 0.78-0.80 m at the back, belly
# 0.38: the sheet's cat stands a little taller for its length, so 0.94 splits
# the difference (1.32 m long, back 0.78-0.83 m).
SCALE = 0.94
HEAD_FOCUS = tuple(np.array([0.0, 0.82, -0.78]) * SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/cougar_sheet.jpeg", crop=(1380, 140, 2460, 745), nose_px=28, rump_px=818,
                 ground_px=593, nose_z=-0.90, length=1.40, mask="refs/cougar_side_mask.png"),
    "top": dict(image="refs/cougar_sheet.jpeg", crop=(200, 960, 1330, 1270), nose_px=16, rump_px=845,
                mid_px=141, nose_z=-0.90, length=1.40, bg="rows"),
}

COAT = rgb(198, 144, 92)        # tawny sides
COAT_TOP = rgb(184, 130, 82)    # the back, a little darker
BELLY = rgb(228, 208, 178)      # under the belly and inside the legs
CREAM = rgb(234, 222, 200)      # throat and chest
PAW = rgb(200, 150, 100)
FACE = rgb(204, 158, 106)
BROW = rgb(186, 138, 90)
MUZZLE = rgb(236, 230, 216)     # the white whisker pads
CHIN = rgb(240, 236, 226)
NOSE = rgb(150, 98, 88)         # the dusky pink-brown nose leather
DARK = rgb(40, 32, 26)          # the black marks at the whisker pads, lip line, ear backs
EAR_BACK = rgb(92, 72, 58)
TUFT = rgb(40, 32, 26)          # the tail's black tip
LID = rgb(44, 32, 24)
EYE = rgb(14, 11, 9)             # the pupil
IRIS = rgb(188, 140, 62)        # the amber eye
ACCENTS = [NOSE, DARK, TUFT, LID, EYE, IRIS]  # export.py keeps these exact, out of the coat's k-means

MARKS = None  # a form's markings: MARKS(m, level, part, args, rest) after each part is added


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the side columns between the legs, widths the top view's x 1.06
    (-0.565, 0.86, 0.52, 0.105, 0.45),   # brisket, inside the neck
    (-0.50, 0.890, 0.44, 0.145, 0.36),
    (-0.42, 0.885, 0.41, 0.168, 0.30),  # under the shoulder mass
    (-0.33, 0.872, 0.38, 0.186, 0.32),
    (-0.24, 0.840, 0.372, 0.178, 0.38),  # the crease behind the shoulder
    (-0.06, 0.845, 0.380, 0.184, 0.50),  # ribs, full
    (0.12, 0.870, 0.420, 0.158, 0.48),  # flank hollow, the belly tucked up
    (0.23, 0.880, 0.470, 0.180, 0.45),  # under the haunch mass
    (0.35, 0.862, 0.510, 0.184, 0.45),
    (0.465, 0.800, 0.555, 0.135, 0.50),
    (0.505, 0.735, 0.590, 0.070, 0.55),
]
BODY_FAR = (0, 1, 3, 5, 6, 8, 9, 10)


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad back, full upper ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, COAT, smooth(0.42, 0.56, y))  # pale belly
    col = mix(col, COAT_TOP, smooth(0.76, 0.86, y))
    return mix(col, CREAM, smooth(-0.40, -0.54, c[2]) * smooth(0.66, 0.56, y))  # the pale chest


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.72, -0.59), end=(0, 0.67, 0.53), jitter=0.003 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck


NECK = [  # z, crest, throat, half-width: the side columns; the top view's 0.115-0.135
    (-0.40, 0.860, 0.46, 0.140),   # inside the shoulders
    (-0.555, 0.925, 0.53, 0.120),
    (-0.61, 0.945, 0.61, 0.122),
    (-0.665, 0.950, 0.69, 0.118),  # into the back of the head, inside its back ring, as wide as it
]
NECK_FAR = (0, 1, 3)
NECK_END = np.array([0.0, 0.82, -0.71])


def neck_half(a, w, b):
    """Crest to throat through the full side (the lion's mane section, smaller)."""
    angs = (90, 66, 42, 18, -8, -34, -60, -90)
    return [(w * math.cos(math.radians(t)) ** 0.8 if abs(t) < 90 else 0.0,
             (a if t > 0 else b) * math.sin(math.radians(t))) for t in angs]


def neck_colour(c, *_):
    zs = [z for z, *_ in NECK][::-1]
    lo = np.interp(c[2], zs, [b for _, _, b, _ in NECK][::-1])
    hi = np.interp(c[2], zs, [t for _, t, _, _ in NECK][::-1])
    f = (c[1] - lo) / max(hi - lo, 1e-6)
    col = mix(CREAM, COAT, smooth(0.22, 0.45, f))  # pale down the throat and chest
    return mix(col, COAT_TOP, smooth(0.75, 0.95, f))


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in NECK_FAR]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        half = neck_half(a, w, a)
        if level:
            half = [half[q] for q in (0, 2, 4, 6, 7)]
        rings.append(np.array([(x, (top + bot) / 2 + y, z) for x, y in full_ring(half)]))
    skin(m, rings, neck_colour, start="flat", end=NECK_END, jitter=0.003 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ head


# The head and ears are _cat.py's, point for point the sheet's: (0, 0, 0) of its
# pixels, the nose tip, sits here, at the sheet's scale.
NOSE_AT = (0.0, 0.767, -0.90)
HEAD_PX = 0.001772
HEAD_PTS, EAR_PTS = _cat.P, _cat.EAR
HEAD_OVER = dict(PADS=mix(DARK, FACE, 0.12))  # colour roles set outright; the cougar's dark whisker marks
EYE_KW = None
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP = _cat.axis(NOSE_AT, HEAD_PX)  # for views.py


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_colours():
    return _cat.colours(FACE, BROW, CHIN, NOSE, DARK, IRIS, EAR_BACK, **HEAD_OVER)


def head(m, level):
    _cat.head(m, level, HEAD_PTS, head_colours(), NOSE_AT, HEAD_PX, EYE_KW)


def ear(m, level, side):
    _cat.ear(m, level, side, EAR_PTS, head_colours(), NOSE_AT, HEAD_PX)


EAR_BASE = _cat.ear_root(EAR_PTS, NOSE_AT, HEAD_PX)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).


FORE = [
    (0.080, -0.36, 0.800, 0.038, 0.060, 0.060),   # top of the shoulder blade
    (0.118, -0.40, 0.680, 0.058, 0.100, 0.090),   # the shoulder mass
    (0.124, -0.44, 0.550, 0.058, 0.095, 0.085),   # point of the shoulder, upper arm
    (0.122, -0.35, 0.410, 0.054, 0.075, 0.090),   # elbow
    (0.118, -0.33, 0.300, 0.052, 0.068, 0.065),   # forearm
    (0.113, -0.33, 0.100, 0.043, 0.050, 0.047),   # wrist
    (0.113, -0.335, 0.055, 0.050, 0.060, 0.046),  # pastern
    (0.113, -0.350, 0.025, 0.062, 0.092, 0.047),  # paw
    (0.113, -0.355, 0.0, 0.060, 0.094, 0.046),    # sole
]
FORE_FAR = (0, 1, 2, 3, 4, 5, 7, 8)

HIND = [
    (0.070, 0.26, 0.800, 0.038, 0.064, 0.064),   # hip
    (0.105, 0.34, 0.680, 0.058, 0.155, 0.135),   # the haunch, inside the rump's outline
    (0.112, 0.36, 0.560, 0.057, 0.135, 0.120),   # thigh
    (0.112, 0.39, 0.430, 0.050, 0.100, 0.085),   # stifle
    (0.110, 0.44, 0.320, 0.042, 0.068, 0.070),   # gaskin
    (0.108, 0.50, 0.225, 0.036, 0.048, 0.050),   # hock, pointed behind
    (0.108, 0.47, 0.150, 0.033, 0.044, 0.040),   # cannon
    (0.108, 0.445, 0.029, 0.046, 0.075, 0.042),  # paw
    (0.108, 0.440, 0.0, 0.045, 0.078, 0.040),    # sole
]
HIND_FAR = (0, 1, 2, 4, 5, 6, 7, 8)
# the far legs (side 1) stand as painted: the fore a little forward, the hind further
STRIDE = {True: (-0.08, 0.58), False: (-0.22, 0.58)}  # (stride at the sole, height where it fades out)
LEG_SIDES = (5, 5)


def leg_path(side, fore, rest=False, level=0):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FORE_FAR if fore else HIND_FAR)]
    stride, top = STRIDE[fore]
    if rest or side < 0:
        stride = 0.0
    return [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows], rows


def leg_colour(c, i, j, n, path):
    if i >= n - 3:
        # paws, toe lines painted on the front
        front = (c[2] - path[-1][2]) < -0.055
        return mix(PAW, DARK, 0.35) if front and c[1] < 0.015 and j % 2 else PAW
    body_c = body_colour(np.array([c[0], max(c[1], 0.46), c[2]]))
    return mix(mix(COAT, BELLY, 0.3), body_c, smooth(0.40, 0.60, c[1]))


def leg(m, level, side, fore, rest=False):
    path, rows = leg_path(side, fore, rest, level)
    sides = LEG_SIDES[1 if level else 0]
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides
            ca, sa = math.cos(ang), math.sin(ang)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)
    skin(m, rings, lambda c, i, j: leg_colour(c, i, j, n, path), start=path[0] + UP * 0.015, end="flat",
         jitter=0.003 if level == 0 else 0.0, seed=3 + side, organic=0.8 * ORGANIC)


TAIL = [  # centre line from inside the rump, hanging down and curling back up to the tip; the top view's half-widths
    ((0.0, 0.735, 0.430), 0.050),
    ((0.0, 0.745, 0.490), 0.046),
    ((0.0, 0.695, 0.535), 0.042),
    ((0.0, 0.440, 0.582), 0.037),
    ((0.0, 0.320, 0.612), 0.037),
    ((0.0, 0.235, 0.662), 0.038),
    ((0.0, 0.175, 0.795), 0.044),   # the black tip starts here
    ((0.0, 0.192, 0.852), 0.042),
]
TAIL_FAR = (0, 1, 3, 4, 6, 7)
TAIL_TIP = (0.0, 0.215, 0.893)
TIP_FROM = 0.765


def tail_colour(c, *_):
    return mix(COAT, TUFT, smooth(TIP_FROM - 0.01, TIP_FROM + 0.02, c[2]) * smooth(0.30, 0.26, c[1]))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]
    skin(m, rings, tail_colour, start="flat", end=TAIL_TIP, jitter=0.003 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows toward the head, so it looks at something."""
    pivot = np.array([0.0, 0.72, -0.42])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.44, -0.64, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# ------------------------------------------------------------------ markings, for the forms
# A face takes the colour at its centre, and the coat's faces are 5-8 cm
# across, so spots and stripes smaller than that are separate thin pieces
# lying a few mm over the part they are on (the hyena's diamonds), one
# m.add per part, tagged as the part is. Each is wound to face out along
# the surface normal where it was cast.


def part_mesh(m, k=1):
    """The k-th piece back of those added (1, the last): its vertices and triangles, indexed from 0."""
    start = m.nv - sum(len(v) for v in m.V[-k:])
    return m.V[-k], m.T[-k] - start


def outward(V, T, normals):
    """Wind each triangle so its normal agrees with the surface normal it was cast on."""
    out = []
    for t, n in zip(T, normals):
        a, b, c = (np.asarray(V[i]) for i in t)
        out.append(t if np.cross(b - a, c - a) @ n >= 0 else (t[0], t[2], t[1]))
    return out


def spot_shapes(PV, PT, casts, lift=0.004):
    """Diamonds and rosettes on a part. casts: (origin, direction, length, width, angle, hollow, colour);
    a hollow one is a ring of four quads round a coat-coloured middle (a rosette, 8 triangles),
    a solid one a diamond (2). Returns V, T, C for one m.add."""
    V, T, C = [], [], []
    for p, d, L, W, ang, hollow, col in casts:
        c, n = surface_hit(PV, PT, np.asarray(p, float), unit(np.asarray(d, float)))
        if c is None:
            continue
        ref = np.array([0.0, math.sin(ang), math.cos(ang)])
        if abs(ref @ n) > 0.9:
            ref = np.array([math.cos(ang), 0.0, math.sin(ang)])
        a = unit(ref - n * (n @ ref))
        b = np.cross(n, a)
        c = c + n * lift
        i = len(V)
        outer = [c + a * L, c + b * W, c - a * L, c - b * W]
        if hollow:
            k = hollow
            V += outer + [c + a * L * k, c + b * W * k, c - a * L * k, c - b * W * k]
            tris = []
            for q in range(4):
                o0, o1, n0, n1 = i + q, i + (q + 1) % 4, i + 4 + q, i + 4 + (q + 1) % 4
                tris += [(o0, o1, n1), (o0, n1, n0)]
        else:
            V += outer
            tris = [(i, i + 1, i + 2), (i, i + 2, i + 3)]
        T += outward(V, tris, [n] * len(tris))
        C += [col * (1.0 if q % 2 else 0.93) for q in range(len(tris))]
    return V, T, C


def stripe(PV, PT, casts, half_widths, along, colour, lift=0.004):
    """A thin strip cast onto a part, pointed at both ends: casts is a list of
    (origin, direction) rays, half_widths the strip's half-width at each
    (0 at the ends), along the direction the width runs (roughly across the
    stripe). Returns V, T, C, or None if a ray misses."""
    pts, ns = [], []
    for p, d in casts:
        c, n = surface_hit(PV, PT, np.asarray(p, float), unit(np.asarray(d, float)))
        if c is None:
            return None
        pts.append(c + n * lift)
        ns.append(n)
    V, T, normals = [], [], []
    idx = []
    for p, n, w in zip(pts, ns, half_widths):
        if w <= 0:
            idx.append((len(V),))
            V.append(p)
        else:
            b = unit(np.asarray(along, float) - n * (n @ np.asarray(along, float)))
            idx.append((len(V), len(V) + 1))
            V += [p + b * w, p - b * w]
    for q in range(len(idx) - 1):
        a, b = idx[q], idx[q + 1]
        n = unit(ns[q] + ns[q + 1])
        if len(a) == 1 and len(b) == 2:
            T.append((a[0], b[0], b[1])); normals.append(n)
        elif len(a) == 2 and len(b) == 1:
            T.append((a[0], a[1], b[0])); normals.append(n)
        elif len(a) == 2:
            T += [(a[0], a[1], b[1]), (a[0], b[1], b[0])]; normals += [n, n]
    T = outward(V, T, normals)
    return V, T, [colour * (1.0 if q % 2 else 0.94) for q in range(len(T))]


def add_pieces(m, pieces):
    """One m.add for every piece (V, T, C) cast on the part just added."""
    V, T, C = [], [], []
    for pv, pt, pc in pieces:
        if not pt:
            continue
        n = len(V)
        V += list(pv)
        T += [(a + n, b + n, c + n) for a, b, c in pt]
        C += list(pc)
    if T:
        P = np.asarray(V, float)[np.asarray(T)]
        if np.einsum("ij,ij->i", P[:, 0], np.cross(P[:, 1], P[:, 2])).sum() < 0:
            print("WARNING: markings with negative volume: Model.add turns them inside out")
        m.add(V, T, C)


def body_point(z, f):
    """The body's centre line at z and its height at a share f from the belly (0) to the back (1)."""
    zs = [b[0] for b in BODY]
    top, bot = np.interp(z, zs, [b[1] for b in BODY]), np.interp(z, zs, [b[2] for b in BODY])
    return bot + (top - bot) * f, (top + bot) / 2


def tail_path_at(fracs):
    """Points and half-widths along TAIL at shares of its length (rows for a ringed tail)."""
    P = np.array([p for p, _ in TAIL] + [TAIL_TIP], float)
    W = np.array([w for _, w in TAIL] + [TAIL[-1][1] * 0.8])
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    s /= s[-1]
    return [(tuple(np.array([np.interp(f, s, P[:, k]) for k in range(3)])), float(np.interp(f, s, W))) for f in fracs]


def tail_frac(c):
    """How far along the tail (0 root, 1 tip) a point lies: its nearest point on the centre line."""
    P = np.array([p for p, _ in TAIL] + [TAIL_TIP], float)
    seg = np.diff(P, axis=0)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(seg, axis=1))])
    best, out = 1e9, 0.0
    for k in range(len(seg)):
        t = np.clip((np.asarray(c) - P[k]) @ seg[k] / (seg[k] @ seg[k]), 0, 1)
        d = np.linalg.norm(P[k] + seg[k] * t - c)
        if d < best:
            best, out = d, (s[k] + t * (s[k + 1] - s[k])) / s[-1]
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The cougar's own rig (library/creatures/cougar.json): body, neck, head,
# ears, two-bone legs, tail. Joints in metres on the rest pose at the traced
# size; build() applies SCALE. Blends are game metres (export.py), the
# lioness's times 0.7 for a cat 0.7 times her length. The neck joint sits low
# at the withers, as on the lioness, so the head reaches the kill.
BONES = [
    ("body", None, (0.0, 0.62, 0.0), 0.0),
    ("neck", "body", (0.0, 0.55, -0.42), 0.13),
    ("head", "neck", (0.0, 0.83, -0.67), 0.055),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.12, 0.70, -0.39), 0.11),
    ("leg_fl_low", "leg_fl", (-0.122, 0.41, -0.35), 0.055),
    ("leg_hl", "body", (-0.11, 0.70, 0.33), 0.11),
    ("leg_hl_low", "leg_hl", (-0.108, 0.225, 0.50), 0.05),
    ("leg_fr", "body", (0.12, 0.70, -0.39), 0.11),
    ("leg_fr_low", "leg_fr", (0.122, 0.41, -0.35), 0.055),
    ("leg_hr", "body", (0.11, 0.70, 0.33), 0.11),
    ("leg_hr_low", "leg_hr", (0.108, 0.225, 0.50), 0.05),
    ("tail", "body", (0.0, 0.75, 0.47), 0.04),
]
FEED = {"feed_head": -0.35, "feed_crouch": 0.08}


def parts(rest):
    return [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("head", "head", head, ()),
            ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,)),
            ("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
            ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
            ("tail", "tail", tail, ())]


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    for name, tag, fn, args in parts(rest):
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        if MARKS is not None:
            MARKS(m, level, name, args, rest)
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

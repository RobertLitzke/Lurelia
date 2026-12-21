"""Whale shark, no sheet: a stylised whale shark at about 650 triangles near,
the user's budget for it (500-800), built on the reef shark's plan
(reef_shark.py) and the faceted fish's lens fins (cod.py, mola.py).

library/creatures/whale_shark.json has its own fish rig (body and tail). The
tables are in units of the fish's length (the mouth at z -0.5, the upper
lobe's tip at +0.5) and SCALE is the voxel whale shark's length, 7.74 m. The
body's axis sits 0.225 of the length up, so the fish spans the voxel one's
height off the ground (0.25 to 3.7 m).

What makes it a whale shark:
- a very broad, flat head, wider than deep, its front almost straight across
  (a flat front cap on a wide flat ring), the dark mouth spanning the whole
  front edge below the snout; small eyes low on the sides behind its corners;
- twelve-point rings whose upper points stand a little proud, so three
  ridges run as straight facet edges along each upper flank (no organic
  sliding, which would wander them);
- five dark gill slits on each side behind the head, thin pieces seated on
  the surface;
- the pattern: thin pale stripes across the back and upper flanks, each a
  narrow band of faces between a pair of close rings, and between them rows
  of small pale spots, each a flat diamond seated on the surface and lifted
  a few mm (about four faces seen);
- a tall first dorsal set well back, a small second dorsal and anal fin, long
  sickle pectorals, small pelvics, and a tall crescent tail with the longer
  lobe above; dark blue-grey over a pale belly.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "whale_shark"
TITLE = "Whale shark"
GAME_CREATURE = "whale_shark"
SCALE = 7.74
REFS = {}
AXIS = 0.225
HEAD_FOCUS = (0.0, AXIS * SCALE, -0.40 * SCALE)  # after SCALE

# ------------------------------------------------------------------ colours
# The entry: back (58, 68, 84), belly (236, 236, 230), spot (176, 192, 208),
# dark (36, 28, 24), eye (8, 8, 10).
BACK = rgb(58, 68, 84)
FLANK = rgb(66, 78, 96)
SPOT = rgb(176, 192, 208)
BELLY = rgb(236, 236, 230)
FIN = rgb(52, 62, 78)
MOUTH = rgb(36, 28, 24)
SLIT = rgb(30, 30, 36)
EYE = rgb(8, 8, 10)
ACCENTS = [EYE, SPOT, MOUTH, SLIT]

# ------------------------------------------------------------------ body
# The body's outline along z: (z, top, bottom, half-width). Rings are cut
# from it at RING_Z, so the stripes' ring pairs can sit anywhere.
PROFILE = [
    (-0.500, 0.252, 0.188, 0.100),   # the flat front: the mouth below the snout
    (-0.475, 0.268, 0.172, 0.118),
    (-0.420, 0.286, 0.158, 0.126),   # the broad flat head, the eyes
    (-0.340, 0.302, 0.146, 0.126),   # the gills
    (-0.260, 0.311, 0.139, 0.122),
    (-0.150, 0.318, 0.134, 0.115),
    (-0.040, 0.320, 0.135, 0.107),
    (0.070, 0.313, 0.142, 0.092),
    (0.170, 0.296, 0.158, 0.068),
    (0.250, 0.276, 0.176, 0.044),
    (0.290, 0.262, 0.190, 0.030),    # the tail stock
]
STRIPES = [-0.255, -0.145, -0.035, 0.075, 0.175]   # each a narrow band of faces
STRIPE_W = 0.012
RING_Z = sorted([-0.500, -0.475, -0.420, -0.340] + STRIPES + [s + STRIPE_W for s in STRIPES] + [0.250, 0.290])
RING_Z_FAR = [-0.500, -0.420, -0.340, -0.255, -0.145, -0.035, 0.075, 0.175, 0.290]
BODY_END = (0.0, AXIS, 0.330)

# The half-profile, top to keel, as (out, down) fractions of half-width and
# depth: three ridge points standing a little proud, the widest point, the
# belly's edge, the keel.
HALF = [(0.0, 0.0), (0.45, 0.03), (0.80, 0.15), (1.03, 0.34), (1.0, 0.56), (0.78, 0.86), (0.0, 1.0)]
HEAD_HALF = [(0.0, 0.0), (0.42, 0.06), (0.76, 0.20), (0.97, 0.40), (1.0, 0.60), (0.86, 0.90), (0.0, 1.0)]


def outline(z):
    zs = [r[0] for r in PROFILE]
    return [float(np.interp(z, zs, [r[k] for r in PROFILE])) for k in (1, 2, 3)]


def ring(z):
    top, bot, w = outline(z)
    d = top - bot
    half = HEAD_HALF if z < -0.40 else HALF
    return np.array([(x, y, z) for x, y in full_ring([(a * w, top - b * d) for a, b in half])])


def in_stripe(z):
    return any(s < z < s + STRIPE_W for s in STRIPES)


def body_colour(c, i, j):
    x, y, z = c
    if z < -0.497:   # the flat front
        return MOUTH if y < AXIS + 0.004 else BACK
    k = min(j, 11 - j)  # 0-2 the back and ridges, 3 the upper flank, 4 the side, 5 the belly
    if k >= 4:
        return BELLY
    if in_stripe(z) and z > -0.30:
        return SPOT
    if z < -0.475 and k == 3:
        return MOUTH     # the mouth's corners wrap round the front
    return BACK if k < 3 else FLANK


def body(m, level):
    zs = RING_Z if level == 0 else RING_Z_FAR
    skin(m, [ring(z) for z in zs], body_colour, start="flat", end=BODY_END)


# ------------------------------------------------------------------ on the surface
def cast(BV, BT, z, theta, side):
    """The surface point at z, theta radians round from the spine on one side,
    and its normal: a ray in from outside toward the axis."""
    d = np.array([side * math.sin(theta), math.cos(theta), 0.0])
    p, n = surface_hit(BV, BT, np.array([0.0, AXIS, z]) + d * 0.5, -d)
    return p, n


def patch(m, c, n, a, b, r_a, r_b, lift, depth, col):
    """A flat diamond on the surface: corners at c +- a r_a, c +- b r_b on the
    tangent plane, lifted, closed by a point sunk inside and one just above."""
    rim = np.array([c + a * r_a, c + b * r_b, c - a * r_a, c - b * r_b]) + n * lift
    skin(m, [rim], lambda *_: col, start=c - n * depth, end=c + n * (lift * 1.6))


def tangents(n):
    a = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])   # along the body
    return a, unit(np.cross(n, a))


# Spots: rows round the body (radians from the spine), columns between the
# stripes, every other row shifted half a column for the checkerboard.
SPOT_ROWS = [0.30, 0.68, 1.03, 1.36]
SPOT_ROWS_FAR = [0.30, 0.85]
SPOT_COLS = [-0.20, -0.09, 0.02, 0.125, 0.215]
SPOT_HEAD = [-0.43, -0.39]     # a few on the head's top, ahead of the gills
SPOT_R = 0.011
LIFT = 0.0003                  # about 2 mm on the scaled fish


def spots(m, level, BV, BT):
    rows = SPOT_ROWS if level == 0 else SPOT_ROWS_FAR
    for r, theta in enumerate(rows):
        cols = SPOT_COLS if r % 2 == 0 else [c + 0.045 for c in SPOT_COLS[:-1]] + [-0.25 + 0.045]
        if r == 0:
            cols = cols + SPOT_HEAD
        for z in cols:
            for side in (-1, 1):
                c, n = cast(BV, BT, z, theta, side)
                if c is None:
                    continue
                a, b = tangents(n)
                patch(m, c, n, a, b, SPOT_R, SPOT_R * 0.85, LIFT, 0.004, SPOT)


# Gill slits: five each side behind the head, thin and upright.
SLITS = [-0.372, -0.352, -0.332, -0.312, -0.292]


def gills(m, level, BV, BT):
    if level:
        return
    for z in SLITS:
        for side in (-1, 1):
            c, n = cast(BV, BT, z, 1.55, side)
            if c is None:
                continue
            a, b = tangents(n)
            patch(m, c, n, a, b, 0.0035, 0.030, LIFT, 0.004, SLIT)


# ------------------------------------------------------------------ fins
def lens(m, rim, mid, normal, th, col):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    nn = unit(np.asarray(normal, float))
    paint = col if callable(col) else (lambda c, *_: col * (1.0 + 0.04 * hash3(c * 53.0)))
    skin(m, [rim], paint, start=mid - nn * th, end=mid + nn * th)


def midline_fin(m, pts, th, col, mid=None):
    rim = [(0.0, y, z) for z, y in pts]
    mid = np.mean(rim, axis=0) if mid is None else (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col)


DORSAL1 = [(-0.030, 0.312), (0.070, 0.452), (0.115, 0.446), (0.100, 0.380), (0.135, 0.300)]
DORSAL2 = [(0.200, 0.288), (0.236, 0.334), (0.268, 0.274)]
ANAL = [(0.200, 0.166), (0.236, 0.134), (0.262, 0.178)]
# a tall crescent, the upper lobe longer
TAIL = [(0.285, 0.262), (0.380, 0.360), (0.500, 0.470), (0.430, 0.300), (0.405, 0.225),
        (0.420, 0.135), (0.450, 0.034), (0.360, 0.140), (0.285, 0.190)]
TAIL_FAR = (0, 2, 4, 6, 8)
TAIL_MID = (0.370, 0.225)
PECTORAL = dict(root=(0.100, 0.160, -0.250), run=(0.85, -0.22, 0.45), length=0.290, chord=0.090,
                rim=[(0.0, 0.5), (0.60, 0.32), (1.0, -0.12), (0.28, -0.5)])
PELVIC = dict(root=(0.050, 0.140, 0.120), run=(0.55, -0.45, 0.70), length=0.070, chord=0.030,
              rim=[(0.0, 0.5), (1.0, 0.0), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    shape = fin["rim"] if level == 0 or len(fin["rim"]) <= 3 else [fin["rim"][0], fin["rim"][2], fin["rim"][3]]
    rim = [root + run * L * a + up * ch * b for a, b in shape]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.004, FIN)


def dorsal(m, level):
    midline_fin(m, DORSAL1, 0.008, FIN)


def small_fins(m, level):
    midline_fin(m, DORSAL2, 0.006, FIN)
    midline_fin(m, ANAL, 0.006, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.008, FIN, mid=TAIL_MID)


# ------------------------------------------------------------------ eyes
# small, low on the sides behind the mouth's corners
EYE_AT = (-0.430, 1.75)   # z, radians round from the spine
EYE_R = 0.0085
EYE_LOOK = (0.92, 0.0, -0.38)


def eyes(m, level, BV, BT):
    n_pts = 5 if level == 0 else 4
    for side in (-1, 1):
        c, n = cast(BV, BT, EYE_AT[0], EYE_AT[1], side)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        a, b = tangents(n)
        rim = [c + a * math.cos(t) * EYE_R * 1.2 + b * math.sin(t) * EYE_R + n * 0.0004
               for t in (2 * math.pi * q / n_pts for q in range(n_pts))]
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - n * 0.006, end=c + o * 0.003)


# ------------------------------------------------------------------ rig
# The whale shark's own fish rig: body and tail, the tail joint behind the
# first dorsal so the rear half bends in a curve, as on the reef shark.
BONES = [
    ("body", None, (0.0, AXIS, -0.150), 0.0),
    ("tail", "body", (0.0, AXIS, 0.080), 0.200 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The whale shark at rest, straight. No head bone, so head_turn does nothing."""
    m = Model()
    parts = {}

    def add(name, tag, fn, *args):
        a, t0 = m.nv, len(m.T)
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        if len(m.T) > t0:
            V = np.vstack(m.V[t0:])
            T = np.vstack([t - a for t in m.T[t0:]])
            parts[name] = (V, T)

    add("body", "body+tail", body)
    add("eyes", "body:rigid", eyes, *parts["body"])
    add("gills", "body:rigid", gills, *parts["body"])
    add("spots", "body+tail", spots, *parts["body"])
    add("dorsal", "body+tail", dorsal)
    add("small_fins", "body+tail", small_fins)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    if level == 0:
        add("pelv_l", "body+tail", paired, -1, PELVIC)
        add("pelv_r", "body+tail", paired, 1, PELVIC)
    add("tail", "tail", tail)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here, in table units (it applies SCALE)
HEAD_BACK = np.array([0.0, AXIS, -0.30])
HEAD_NOSE = np.array([0.0, AXIS, -0.50])
EYE_S = (EYE_AT[0] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

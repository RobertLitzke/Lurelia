"""Parrotfish, no sheet: built from the koi (koi.py) as a stylised reef
parrotfish, as few triangles as still read as one.

library/creatures/parrotfish.json is `like` herring at scale 1.9, so it takes
the herring's fish rig (body and tail). The tables are in units of the fish's
length (beak at z -0.5, the tail's tips at +0.5) and SCALE is the voxel
parrotfish's length, 0.60 m.

What makes it a parrotfish: a stout, deep, blunt-headed body with a steep
forehead; the fused teeth as a pale beak of their own, upper and lower plates
meeting at a dark bite line; big scales as facets, each body face its own
shade of teal and green; the entry's pink on the belly, round the beak and
as a stripe back from the eye; a long low dorsal and an anal fin in the
entry's yellow edged pink; and a crescent tail with long pointed lobes.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "parrotfish"
TITLE = "Parrotfish"
GAME_CREATURE = "parrotfish"
SCALE = 0.60
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.24 * SCALE, -0.36 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring (60, 160, 160) the teal, silver (232, 128, 150) the pink,
# fin (240, 200, 44).
TEAL = rgb(60, 160, 160)
TEAL_DK = rgb(38, 126, 138)
GREEN = rgb(86, 178, 138)
PINK = rgb(232, 128, 150)
BELLY = rgb(242, 164, 176)    # the pink, lighter: the underside is always in shade
ORANGE = rgb(236, 150, 96)     # the pink toward the fins' yellow: the edging
FIN = rgb(240, 200, 44)
BEAK = rgb(224, 238, 226)
BEAK_LO = rgb(190, 212, 204)
EYE = rgb(14, 12, 12)
ACCENTS = [EYE, BEAK, BEAK_LO, PINK]

# ------------------------------------------------------------------ body
# Rings along z, beak to tail stock: (z, top, bottom, half-width).
AXIS = 0.215
BODY = [
    (-0.420, 0.320, 0.120, 0.064),   # behind the beak: the steep forehead
    (-0.290, 0.385, 0.068, 0.098),   # the gill cover's back edge
    (-0.100, 0.400, 0.052, 0.112),   # deepest
    (0.080, 0.378, 0.068, 0.100),
    (0.220, 0.312, 0.122, 0.062),
    (0.320, 0.262, 0.168, 0.030),    # the tail stock
]
BODY_FAR = (0, 2, 4, 5)
NOSE = (0.0, 0.200, -0.455)          # inside the beak
BODY_END = (0.0, AXIS, 0.345)
UPPER, LOWER = 0.30, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.96 * w, top - UPPER * d), (0.92 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


def scale_tone(c):
    # each big face a scale of its own shade, the same both sides
    h = hash3(np.array([abs(c[0]), c[1], c[2]]) * 37.0 + 0.3)
    return mix(TEAL, GREEN, 0.5 + 0.5 * h) if h > -0.3 else TEAL_DK


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 2:
        return BELLY
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        if z < -0.36 and f > 0.4:
            return PINK  # round the mouth
        if -0.36 < z < -0.22 and 0.35 < f < 0.6:
            return ORANGE  # the stripe back from the eye
    return scale_tone(c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=13,
         organic=ORGANIC)


# ------------------------------------------------------------------ beak
# The fused teeth: a blunt wedge of its own at the front of the head, a ring
# sunk inside the head and closed on the tip; the upper plate paler than the
# lower, the ring's middle points the bite.
BEAK_RING = [(0.0, 0.262), (0.042, 0.236), (0.046, 0.207), (0.042, 0.178), (0.0, 0.150)]
BEAK_Z = -0.410
BEAK_TIP = (0.0, 0.207, -0.500)


def beak(m, level):
    ring = np.array([(x, y, BEAK_Z) for x, y in full_ring(BEAK_RING)])
    skin(m, [ring], lambda c, i, j: BEAK if j in (0, 1, 6, 7) else BEAK_LO, start="flat", end=BEAK_TIP)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL = [(-0.270, 0.365), (-0.220, 0.420), (0.180, 0.405), (0.255, 0.300), (0.080, 0.345)]
ANAL = [(0.050, 0.090), (0.120, 0.040), (0.250, 0.095), (0.260, 0.150), (0.150, 0.110)]
# a crescent: the lobes run out to long points
TAIL = [(0.300, 0.250), (0.420, 0.330), (0.500, 0.415), (0.430, 0.215),
        (0.500, 0.015), (0.420, 0.100), (0.300, 0.180)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.370, AXIS)


def lens(m, rim, mid, normal, th, col):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    n = unit(np.asarray(normal, float))
    paint = col if callable(col) else (lambda c, *_: col * (1.0 + 0.05 * hash3(c * 53.0)))
    skin(m, [rim], paint, start=mid - n * th, end=mid + n * th)


def midline_fin(m, pts, th, col, mid=None):
    rim = [(0.0, y, z) for z, y in pts]
    mid = np.mean(rim, axis=0) if mid is None else (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col)


def dorsal(m, level):
    # yellow, the long top edge pink
    midline_fin(m, DORSAL, 0.005, lambda c, i, j: PINK if j == 1 else FIN)


def anal(m, level):
    midline_fin(m, ANAL, 0.005, lambda c, i, j: PINK if j == 1 else FIN)


def tail_colour(c, i, j):
    # teal at the root, the lobes pink edged, the middle yellow
    if j in (1, 4):
        return ORANGE
    if j in (0, 5, 6):
        return TEAL
    return FIN


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    col = tail_colour if level == 0 else (lambda c, i, j: TEAL if j in (0, 4) else FIN)
    midline_fin(m, pts, 0.005, col, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.092, 0.190, -0.240), run=(0.55, -0.20, 0.81), length=0.160, chord=0.070,
                rim=[(0.0, 0.5), (1.0, 0.15), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.003, lambda c, i, j: PINK if j == 1 else FIN)


# ------------------------------------------------------------------ eyes
# On the flank face, between the ring's upper and lower points (on a ridge at
# a ring point the eye broke up), high on the head behind the beak.
EYE_AT = (0.0, 0.232, -0.345)
EYE_R = 0.022
EYE_LOOK = (0.92, 0.10, -0.38)


def eyes(m, level, BV, BT):
    n_pts = 5 if level == 0 else 4
    for side in (-1, 1):
        _, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.3, -d)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts + math.pi / 2
            p = c + tt * math.cos(a) * EYE_R * 1.1 + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * 0.002)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.010, end=c + o * 0.006)


# ------------------------------------------------------------------ rig
# The herring's fish rig (parrotfish -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.130), 0.0),
    ("tail", "body", (0.0, AXIS, 0.160), 0.150 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The parrotfish at rest, straight. No head bone, so head_turn does nothing."""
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
    add("beak", "body:rigid", beak)
    add("eyes", "body:rigid", eyes, *parts["body"])
    add("dorsal", "body+tail", dorsal)
    add("anal", "body+tail", anal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    add("tail", "tail", tail)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here, in table units (it applies SCALE)
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.20])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.50])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

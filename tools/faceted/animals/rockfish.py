"""Rockfish, no sheet: built from the parrotfish (parrotfish.py, from the koi)
as a stylised rockfish, as few triangles as still read as one.

library/creatures/rockfish.json is `like` herring at scale 1.6, so it takes
the herring's fish rig (body and tail). The tables are in units of the fish's
length (the lower jaw's tip at z -0.5, the tail's edge at +0.5) and SCALE is
the voxel rockfish's length, 0.505 m.

What makes it a rockfish: a big head a third of the body, its forehead
sloping down to a large mouth whose lower jaw juts past the upper (the lower
jaw paler than the upper, a dark gape line on the ridge between them); big eyes high on the head; a spiny dorsal fin whose
rim is a row of spine points, then a soft rounded rear dorsal; a broad square
tail; orange-red mottled with brown, as single faces, over a paler belly.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "rockfish"
TITLE = "Rockfish"
GAME_CREATURE = "rockfish"
SCALE = 0.505
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.24 * SCALE, -0.34 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring and fin (176, 84, 52), silver (214, 150, 108).
RED = rgb(176, 84, 52)
ORANGE = rgb(204, 108, 58)
BROWN = rgb(98, 50, 34)        # the mottling
BLOTCH = rgb(226, 156, 112)    # pale blotches on the back
BELLY = rgb(214, 150, 108)
FIN = rgb(176, 84, 52)
FIN_DK = rgb(132, 62, 42)
JAW = rgb(236, 190, 150)
GAPE_COL = rgb(52, 26, 20)
EYE = rgb(14, 12, 12)
ACCENTS = [EYE, GAPE_COL]

# ------------------------------------------------------------------ body
# Rings along z, jaw to tail stock: (z, top, bottom, half-width).
AXIS = 0.215
BODY = [
    (-0.400, 0.290, 0.120, 0.052),   # behind the mouth
    (-0.250, 0.352, 0.075, 0.090),   # the gill cover's back edge: the big head
    (-0.060, 0.366, 0.070, 0.094),   # deepest, under the spiny dorsal
    (0.120, 0.345, 0.090, 0.078),
    (0.250, 0.295, 0.140, 0.046),
    (0.330, 0.262, 0.172, 0.026),    # the tail stock
]
BODY_FAR = (0, 1, 3, 5)
NOSE = (0.0, 0.172, -0.500)          # the lower jaw's tip, jutting
BODY_END = (0.0, AXIS, 0.350)
UPPER, LOWER = 0.22, 0.68


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.94 * w, top - UPPER * d), (0.94 * w, top - LOWER * d), (0.0, bot)]


def mottle(c):
    # brown blotches over orange-red, each a whole face, the same both sides
    h = hash3(np.array([abs(c[0]), c[1], c[2]]) * 29.0 + 1.7)
    if h > 0.25:
        return BROWN
    if h < -0.65:
        return BLOTCH
    return ORANGE if h < -0.2 else RED


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if z < -0.40:
        # the jaws: the lower jaw pale under the upper's orange, the ridge
        # between them the gape
        return JAW if band == 2 else ORANGE
    if band == 2:
        return BELLY
    return mottle(c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=17,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# the spiny front, a point per spine, then the soft rounded rear
DORSAL = [(-0.250, 0.340), (-0.225, 0.440), (-0.185, 0.385), (-0.140, 0.450), (-0.095, 0.388),
          (-0.050, 0.440), (-0.005, 0.388), (0.060, 0.420), (0.200, 0.410), (0.270, 0.300),
          (0.050, 0.350)]
DORSAL_FAR = (0, 1, 3, 5, 7, 8, 9, 10)
ANAL = [(0.080, 0.100), (0.130, 0.035), (0.240, 0.080), (0.255, 0.150), (0.160, 0.110)]
# broad and square
TAIL = [(0.310, 0.250), (0.420, 0.355), (0.500, 0.395), (0.500, 0.040), (0.420, 0.080), (0.310, 0.180)]
TAIL_FAR = (0, 2, 3, 5)
TAIL_MID = (0.380, AXIS)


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


def fin_mottle(c, i, j):
    return FIN_DK if hash3(np.array([0.0, c[1], c[2]]) * 41.0) > 0.3 else FIN


def dorsal(m, level):
    pts = DORSAL if level == 0 else [DORSAL[i] for i in DORSAL_FAR]
    midline_fin(m, pts, 0.004, fin_mottle, mid=(-0.030, 0.360))


def anal(m, level):
    midline_fin(m, ANAL, 0.004, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, fin_mottle, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
# A rockfish's pectorals are big fans.
PECTORAL = dict(root=(0.080, 0.170, -0.200), run=(0.55, -0.30, 0.78), length=0.170, chord=0.110,
                rim=[(0.0, 0.5), (0.85, 0.45), (1.0, -0.1), (0.0, -0.5)])
PECTORAL_FAR = [(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)]


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    shape = fin["rim"] if level == 0 else PECTORAL_FAR
    rim = [root + run * L * a + up * ch * b for a, b in shape]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.003, ORANGE)


# ------------------------------------------------------------------ eyes
# Each is a flat lens seated on the flank face (between the ring's upper and
# lower points: on a ridge at a ring point an eye broke up), turned by `look`.
EYE_AT = (0.0, 0.224, -0.315)
EYE_R = 0.034
EYE_LOOK = (0.92, 0.12, -0.38)


def seat(m, BV, BT, at, r, n_pts, col, look, lift, aspect=(1.1, 1.0), depth=0.010):
    for side in (-1, 1):
        _, y, z = at
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.3, -d)
        lk = unit(np.array(look) * np.array([side, 1.0, 1.0]))
        o = unit(n + lk)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts + math.pi / 2
            p = c + tt * math.cos(a) * r * aspect[0] + vv * math.sin(a) * r * aspect[1]
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * lift)
        skin(m, [np.array(rim)], lambda *_: col, start=c - o * depth, end=c + o * (lift + 0.004))


def eyes(m, level, BV, BT):
    seat(m, BV, BT, EYE_AT, EYE_R, 5 if level == 0 else 4, EYE, EYE_LOOK, 0.002)


# The gape: a thin dark strip along the ridge between the jaws, from the lower
# jaw's tip back under the eye, cast onto the head along the ridge's normal.
GAPE = [(-0.492, 0.176), (-0.430, 0.178), (-0.365, 0.186)]
GAPE_W = 0.007


def gape(m, level, BV, BT):
    if level:
        return
    for side in (-1, 1):
        d = unit(np.array([side, -0.6, 0.0]))
        pts = []
        for z, y in GAPE:
            h, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.3, -d)
            pts.append((h, n))
        (a, na), (b, nb), (c, nc) = pts
        lift = 0.004
        rim = [a + na * lift, b + nb * lift + UP * GAPE_W, c + nc * lift, b + nb * lift - UP * GAPE_W]
        mid = np.mean(rim, axis=0)
        skin(m, [np.array(rim)], lambda *_: GAPE_COL, start=mid - nb * 0.006, end=mid + nb * 0.002)


# ------------------------------------------------------------------ rig
# The herring's fish rig (rockfish -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.130), 0.0),
    ("tail", "body", (0.0, AXIS, 0.170), 0.150 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The rockfish at rest, straight. No head bone, so head_turn does nothing."""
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
    add("gape", "body:rigid", gape, *parts["body"])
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

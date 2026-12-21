"""Red-bellied piranha, no sheet: built from the butterflyfish (butterflyfish.py,
from the angelfish and koi) to the entry's notes and the voxel piranha.

The tables are in units of the fish's length (snout at z -0.5, the tail's edge
at +0.5, y up from the voxel grid's floor) and SCALE is the voxel piranha's
length, 0.36 m, so the mesh sits where the voxel fish is drawn.

What makes it a piranha: a deep, flat-sided body (about 0.42 of its length
deep) with a blunt, steep forehead; a heavy underslung lower jaw jutting ahead
of the snout; silver-grey flanks under a darker back, the belly and throat
red; a small dark dorsal fin over the middle, a red anal fin, and a tail with
a shallow fork whose trailing half is dark.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "piranha"
TITLE = "Red-bellied piranha"
GAME_CREATURE = "piranha"
SCALE = 0.36
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.40 * SCALE, -0.36 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: silver (150, 154, 152), back (84, 92, 92), red (204, 66, 44),
# redfin (196, 70, 46), fin (70, 74, 74), mouth (70, 28, 24), eye (200, 150, 40).
SILVER = rgb(150, 154, 152)
BACK = rgb(84, 92, 92)
RED = rgb(204, 66, 44)
REDFIN = rgb(196, 70, 46)
FIN = rgb(70, 74, 74)
TAIL_COL = rgb(128, 132, 130)  # the tail's front half, grey rays
TAIL_EDGE = rgb(40, 42, 44)    # its dark trailing half
MOUTH = rgb(70, 28, 24)
IRIS = rgb(200, 150, 40)
PUPIL = rgb(14, 12, 12)
ACCENTS = [IRIS, PUPIL, MOUTH]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width), read off
# the voxel piranha's columns (y 0.21-0.63 at the deepest, half-width 0.125 in
# voxels; the real fish is flatter, so 0.10).
AXIS = 0.400
BODY = [
    (-0.455, 0.470, 0.300, 0.038),   # the blunt snout, over the jaw
    (-0.370, 0.575, 0.250, 0.078),   # the steep forehead, the eye's ring
    (-0.200, 0.645, 0.205, 0.102),   # behind the gill cover, deepest
    (0.110, 0.580, 0.250, 0.085),
    (0.200, 0.500, 0.320, 0.052),
    (0.265, 0.455, 0.345, 0.032),    # the tail stock
]
BODY_FAR = (0, 1, 2, 3, 5)
NOSE = (0.0, 0.400, -0.490)
BODY_END = (0.0, AXIS, 0.290)
UPPER, LOWER = 0.26, 0.68


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.95 * w, top - LOWER * d), (0.0, bot)]


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        return BACK
    if band == 2:
        return RED
    # the flank: silver, flushed red low on the throat behind the jaw
    if z < -0.30 and y < 0.37:
        return RED
    return SILVER


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# The underslung lower jaw: a wedge under the snout whose tip juts ahead of it,
# its upper faces the dark mouth line, the rest red (the throat).
JAW = [(-0.400, 0.300, 0.205, 0.062), (-0.480, 0.320, 0.250, 0.042)]
JAW_TIP = (0.0, 0.305, -0.525)
JAW_ROOT = (0.0, 0.265, -0.330)


def jaw(m, level):
    rings = [np.array([(x, y, z) for x, y in full_ring([(0.0, top), (w, (top + bot) / 2), (0.0, bot)])])
             for z, top, bot, w in JAW]

    def col(c, i, j):
        return MOUTH if c[1] > 0.29 else RED
    skin(m, rings, col, start=JAW_ROOT, end=JAW_TIP)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# a small dark dorsal over the middle, a red anal fin under the rear of the
# belly, a tail with a shallow fork
DORSAL = [(-0.110, 0.610), (-0.040, 0.705), (0.060, 0.690), (0.120, 0.585)]
ANAL = [(0.000, 0.235), (0.080, 0.130), (0.185, 0.150), (0.235, 0.330)]
TAIL = [(0.240, 0.445), (0.400, 0.600), (0.500, 0.615), (0.445, 0.400), (0.500, 0.185), (0.400, 0.200),
        (0.240, 0.355)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.330, AXIS)
TAIL_DARK = 0.405  # faces whose centre lies past this are the dark trailing half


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
    midline_fin(m, DORSAL, 0.006, FIN)


def anal(m, level):
    midline_fin(m, ANAL, 0.006, REDFIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]

    def col(c, *_):
        return TAIL_EDGE if c[2] > TAIL_DARK else TAIL_COL
    midline_fin(m, pts, 0.006, col, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.075, 0.300, -0.250), run=(0.40, -0.35, 0.85), length=0.110, chord=0.055,
                rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.004, REDFIN)


# ------------------------------------------------------------------ eyes
# A flat lens seated on the flank face of the forehead (between the ring's
# upper and lower points), turned a little forward, lifted `lift`.
EYE_AT = (0.0, 0.455, -0.355)
EYE_R = 0.030
EYE_LOOK = (0.92, 0.05, -0.38)


def seat(m, BV, BT, at, r, n_pts, col, look, lift, depth=0.012):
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
            p = c + tt * math.cos(a) * r * 1.05 + vv * math.sin(a) * r
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * lift)
        skin(m, [np.array(rim)], lambda *_: col, start=c - o * depth, end=c + o * (lift + 0.006))


def eyes(m, level, BV, BT):
    seat(m, BV, BT, EYE_AT, EYE_R, 5 if level == 0 else 4, IRIS, EYE_LOOK, 0.003)
    if level == 0:
        seat(m, BV, BT, EYE_AT, EYE_R * 0.55, 4, PUPIL, EYE_LOOK, 0.012)


# ------------------------------------------------------------------ rig
# The piranha's fish rig: body and tail, the tail joint at the voxel rig's
# (16, 9.5, 22.3) in the grid, z 0.22 here. Joints in the tables' units;
# blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.100), 0.0),
    ("tail", "body", (0.0, AXIS, 0.220), 0.100 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The piranha at rest, straight. No head bone, so head_turn does nothing."""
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
    add("jaw", "body:rigid", jaw)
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

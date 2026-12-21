"""Yellow tang, no sheet: built from the butterflyfish (butterflyfish.py) as a
stylised yellow tang, as few triangles as still read as one.

library/creatures/yellow_tang.json is `like` butterflyfish at scale 1.1, so it
takes the butterflyfish's fish rig (body and tail). The tables are in units of
the fish's length (snout at z -0.5, the tail's tips at +0.5) and SCALE is the
voxel yellow tang's length, 0.209 m.

What makes it a tang and not a butterflyfish: a taller oval, its tall dorsal
and anal fins running all the way back to the stock so the outline is nearly
round; a long snout set high, the forehead hollow above it; a tail with a
shallow crescent; all lemon yellow (the entry's notes), fins included; and the
white scalpel spine lying along each side of the tail stock. The entry's fin
colour (236, 236, 230) is near white, which would make every fin white against
"all lemon-yellow" in its notes: here it is the scalpel's colour only.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "yellow_tang"
TITLE = "Yellow tang"
GAME_CREATURE = "yellow_tang"
SCALE = 0.209
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.44 * SCALE, -0.34 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: body and band (240, 200, 44), fin (236, 236, 230).
YELLOW = rgb(240, 200, 44)
LEMON = rgb(248, 220, 60)      # the upper flank, a shade brighter
FIN = rgb(244, 204, 40)
SCALPEL = rgb(236, 236, 230)
IRIS = rgb(235, 235, 225)      # the butterflyfish's eye, as the voxel tang inherits it
PUPIL = rgb(14, 12, 12)
ACCENTS = [SCALPEL, IRIS, PUPIL]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
AXIS = 0.390
BODY = [
    (-0.430, 0.485, 0.390, 0.016),   # the snout, set high
    (-0.330, 0.575, 0.270, 0.036),   # the forehead hollow above it
    (-0.200, 0.650, 0.160, 0.048),
    (-0.030, 0.670, 0.130, 0.050),   # deepest
    (0.120, 0.620, 0.170, 0.042),
    (0.270, 0.465, 0.315, 0.016),    # the tail stock
]
BODY_FAR = (0, 1, 3, 5)
NOSE = (0.0, 0.450, -0.500)
BODY_END = (0.0, AXIS, 0.300)
UPPER, LOWER = 0.30, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.95 * w, top - LOWER * d), (0.0, bot)]


def body_colour(c, i, j):
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    return LEMON if band == 0 else YELLOW


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=9,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# tall, from the nape all the way back to the stock
DORSAL = [(-0.260, 0.610), (-0.110, 0.725), (0.120, 0.720), (0.270, 0.570), (0.300, 0.480), (0.180, 0.540)]
ANAL = [(-0.120, 0.150), (0.050, 0.065), (0.220, 0.120), (0.300, 0.300), (0.180, 0.250)]
# a shallow crescent
TAIL = [(0.260, 0.430), (0.400, 0.550), (0.500, 0.610), (0.455, 0.390),
        (0.500, 0.170), (0.400, 0.230), (0.260, 0.350)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.360, AXIS)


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
    midline_fin(m, ANAL, 0.006, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.006, FIN, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.040, 0.360, -0.190), run=(0.45, -0.20, 0.87), length=0.130, chord=0.060,
                rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.004, FIN)


# ------------------------------------------------------------------ eyes and scalpel
# Each is a flat lens seated on the flank face (between the ring's upper and
# lower points, where the face is flat), turned by `look`, lifted `lift`.
EYE_AT = (0.0, 0.430, -0.270)
EYE_R = 0.036
EYE_LOOK = (0.92, 0.05, -0.38)
SCALPEL_AT = (0.0, AXIS, 0.225)
SCALPEL_R = 0.052


def seat(m, BV, BT, at, r, n_pts, col, look, lift, aspect=(1.05, 1.0), depth=0.012):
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
        skin(m, [np.array(rim)], lambda *_: col, start=c - o * depth, end=c + o * (lift + 0.006))


def eyes(m, level, BV, BT):
    seat(m, BV, BT, EYE_AT, EYE_R, 5 if level == 0 else 4, IRIS, EYE_LOOK, 0.003)
    if level == 0:
        seat(m, BV, BT, EYE_AT, EYE_R * 0.55, 4, PUPIL, EYE_LOOK, 0.012)


def scalpel(m, level, BV, BT):
    # a long thin diamond along the stock, pointing forward
    seat(m, BV, BT, SCALPEL_AT, SCALPEL_R, 4, SCALPEL, (1.0, 0.0, 0.0), 0.004, aspect=(1.0, 0.28),
         depth=0.008)


# ------------------------------------------------------------------ rig
# The butterflyfish's fish rig (yellow_tang -> butterflyfish): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.100), 0.0),
    ("tail", "body", (0.0, AXIS, 0.170), 0.100 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The tang at rest, straight. No head bone, so head_turn does nothing."""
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
    add("scalpel", "body+tail", scalpel, *parts["body"])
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
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.15])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.50])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

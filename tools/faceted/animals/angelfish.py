"""Queen angelfish, no sheet: built from the koi (koi.py, from the salmon and
the trout) as a stylised reef angelfish, as few triangles as still read as one.

library/creatures/angelfish.json is `like` butterflyfish at scale 1.5, so it
takes the butterflyfish's fish rig (body and tail). Its notes and colours make
it a queen angelfish, blue and gold, not the silver, barred freshwater
angelfish, so it follows the entry. The tables are in units of the fish's
length (snout at z -0.5, the tail's edge at +0.5) and SCALE is the voxel
angelfish's length, 0.285 m.

What makes it an angelfish: a tall, laterally flat disc of a body with a small
pointed snout; dorsal and anal fins swept back into long tall triangles whose
points reach the tail's edge; a square tail; thin trailing pelvic streamers;
blue with a gold bar behind the eye (where the voxel fish has its band), gold
tail, pectorals and fin tips, and the dark crown on the forehead.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "angelfish"
TITLE = "Queen angelfish"
GAME_CREATURE = "angelfish"
SCALE = 0.285
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.42 * SCALE, -0.32 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: body (56, 116, 196), band (240, 200, 44), fin (240, 200, 44).
BLUE = rgb(56, 116, 196)
BLUE_LO = rgb(84, 140, 200)    # the lower flank, a paler blue
SNOUT = rgb(40, 90, 160)
CROWN = rgb(22, 36, 84)        # the dark crown on the forehead
GOLD = rgb(240, 200, 44)
FIN_TIP = rgb(244, 186, 40)
EYE = rgb(12, 12, 16)
ACCENTS = [EYE, GOLD, CROWN]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
AXIS = 0.395
BODY = [
    (-0.420, 0.470, 0.315, 0.030),   # behind the small mouth
    (-0.300, 0.590, 0.200, 0.050),   # the gill cover's back edge
    (-0.150, 0.650, 0.140, 0.060),   # the disc's front
    (0.000, 0.645, 0.145, 0.056),
    (0.130, 0.580, 0.205, 0.042),
    (0.240, 0.475, 0.310, 0.022),    # the tail stock
]
BODY_FAR = (0, 2, 3, 5)
NOSE = (0.0, 0.400, -0.500)
BODY_END = (0.0, AXIS, 0.270)
UPPER, LOWER = 0.30, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.95 * w, top - LOWER * d), (0.0, bot)]


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if -0.30 < z < -0.20 and band > 0:
        return GOLD  # the bar behind the eye, down to the throat
    if band == 0:
        if -0.42 < z < -0.20:
            return CROWN
        return mix(BLUE, SNOUT, smooth(-0.30, -0.45, z))
    if band == 1:
        return mix(BLUE, SNOUT, smooth(-0.32, -0.45, z))
    return BLUE_LO


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=11,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# swept back into a tall triangle, its point level with the tail's edge
DORSAL = [(-0.170, 0.620), (0.080, 0.735), (0.450, 0.775), (0.200, 0.505)]
ANAL = [(-0.060, 0.170), (0.100, 0.065), (0.450, 0.020), (0.200, 0.285)]
TAIL = [(0.220, 0.440), (0.400, 0.560), (0.500, 0.530), (0.500, 0.260), (0.400, 0.230), (0.220, 0.350)]
TAIL_FAR = (0, 2, 3, 5)
TAIL_MID = (0.330, AXIS)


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


def swept(c, i, j):
    # blue at the root, the faces out at the point gold
    return FIN_TIP if j in (1, 2) else BLUE


def dorsal(m, level):
    midline_fin(m, DORSAL, 0.006, swept)


def anal(m, level):
    midline_fin(m, ANAL, 0.006, swept)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.006, GOLD, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.040, 0.360, -0.220), run=(0.45, -0.20, 0.87), length=0.140, chord=0.060,
                rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)])
# long thin streamers from under the chest, trailing down and back
PELVIC = dict(root=(0.015, 0.185, -0.200), run=(0.10, -0.42, 0.90), length=0.300, chord=0.030,
              rim=[(0.0, 0.5), (1.0, 0.0), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.004, GOLD)


# ------------------------------------------------------------------ eyes
# on the flank face, between the ring's upper and lower points (on the
# ridge at a ring point, the eye broke up)
EYE_AT = (0.0, 0.430, -0.345)
EYE_R = 0.026
EYE_LOOK = (0.92, 0.05, -0.38)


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
            p = c + tt * math.cos(a) * EYE_R * 1.05 + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * 0.003)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.012, end=c + o * 0.009)


# ------------------------------------------------------------------ rig
# The butterflyfish's fish rig (angelfish -> butterflyfish): body and tail,
# the tail joint at the stock. Joints in the tables' units; blends in game
# metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.100), 0.0),
    ("tail", "body", (0.0, AXIS, 0.170), 0.100 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The angelfish at rest, straight. No head bone, so head_turn does nothing."""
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
    add("dorsal", "body+tail", dorsal)
    add("anal", "body+tail", anal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    add("pelv_l", "body:rigid", paired, -1, PELVIC)
    add("pelv_r", "body:rigid", paired, 1, PELVIC)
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

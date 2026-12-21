"""Koi, no sheet: built from the salmon (salmon.py, itself from the trout) as
a stylised kohaku koi, as few triangles as still read as one.

library/creatures/koi.json is `like` trout with no scale, so it takes the
herring's fish rig (body and tail) at the voxel trout's size. The tables are
in units of the fish's length (snout at z -0.5, the tail's tips at +0.5) and
SCALE is the voxel koi's length, 0.47 m.

What makes it a koi: a stocky carp body, deep and broad with an arched back
and a blunt, round snout; a long dorsal fin running back from the deepest
point nearly to the tail stock; big rounded pectorals; two barbels at the
mouth's corners as thin lens strips; a broad tail with a shallow fork; white
with red patches (head cap, saddle, a patch before the tail) as whole faces.

The entry's morphs are kohaku (red and white), ogon (gold) and shiro
(white); none has black, so there are no black patches. The mesh is the
kohaku, the commonest morph; the game does not recolour meshes by morph.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "koi"
TITLE = "Koi"
GAME_CREATURE = "koi"
SCALE = 0.47
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.26 * SCALE, -0.36 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring (212, 72, 42) the red, silver (238, 234, 226) the white,
# fin (226, 120, 70).
RED = rgb(212, 72, 42)
WHITE = rgb(238, 234, 226)
BELLY = rgb(244, 240, 232)
FIN = rgb(232, 160, 118)      # the entry's orange fin, toward white: the fins are translucent
FIN_W = rgb(236, 222, 208)
BARBEL = rgb(226, 196, 176)
EYE = rgb(12, 12, 16)
ACCENTS = [EYE, RED]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
BODY = [
    (-0.430, 0.300, 0.178, 0.064),   # behind the round snout
    (-0.280, 0.372, 0.130, 0.094),   # the gill cover's back edge
    (-0.100, 0.400, 0.112, 0.102),   # deepest, at the dorsal fin's front: the carp's arch
    (0.060, 0.380, 0.126, 0.088),
    (0.200, 0.326, 0.170, 0.058),
    (0.320, 0.286, 0.204, 0.030),    # the tail stock, thick
]
BODY_FAR = (0, 2, 4, 5)
NOSE = (0.0, 0.222, -0.500)
BODY_END = (0.0, 0.245, 0.345)
UPPER, LOWER = 0.30, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.90 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


# Red patches along z (from, to): the head cap, the saddle, one before the tail
PATCHES = [(-0.44, -0.25), (-0.14, 0.10), (0.17, 0.31)]


def red_at(z):
    return any(a < z < b for a, b in PATCHES)


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        return RED if red_at(z) else WHITE
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        # the patches run down the upper flank on the saddle only
        return RED if (f < 0.45 and -0.14 < z < 0.10) else WHITE
    return BELLY


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# the carp's long dorsal: a peak at the front, sloping back to the stock
DORSAL = [(-0.115, 0.385), (-0.070, 0.480), (0.050, 0.452), (0.205, 0.360), (0.190, 0.318),
          (0.040, 0.360)]
ANAL = [(0.150, 0.178), (0.190, 0.108), (0.255, 0.196)]
# broad, a shallow fork, the lobes rounded off
TAIL = [(0.300, 0.276), (0.410, 0.370), (0.495, 0.400), (0.455, 0.245),
        (0.495, 0.090), (0.410, 0.122), (0.300, 0.214)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.360, 0.245)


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
    pts = DORSAL if level == 0 else [DORSAL[i] for i in (0, 1, 3, 4)]
    midline_fin(m, pts, 0.004, lambda c, i, j: RED if j == 0 else FIN_W if j in (4, 5) else FIN)


def anal(m, level):
    midline_fin(m, ANAL, 0.003, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, lambda c, i, j: FIN_W if j in (0, 5, 6) else FIN, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.075, 0.168, -0.280), run=(0.55, -0.40, 0.73), length=0.130, chord=0.060,
                rim=[(0.0, 0.5), (0.70, 0.55), (1.0, 0.0), (0.75, -0.55), (0.0, -0.5)])
PELVIC = dict(root=(0.055, 0.130, -0.020), run=(0.35, -0.60, 0.72), length=0.090, chord=0.040,
              rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    shape = fin["rim"]
    if level and len(shape) > 3:
        shape = [shape[0], shape[len(shape) // 2], shape[-1]]
    rim = [root + run * L * a + up * ch * b for a, b in shape]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.0025, FIN)


# Barbels: a thin lens strip each side from the mouth's corner, back and down.
BARBEL_ROOT = (0.030, 0.200, -0.470)
BARBEL_RUN = (0.35, -0.55, 0.76)
BARBEL_LEN = 0.070
BARBEL_W = 0.010


def barbels(m, level):
    for side in (-1, 1):
        s3 = np.array([side, 1.0, 1.0])
        root = np.array(BARBEL_ROOT) * s3
        run = unit(np.array(BARBEL_RUN) * s3)
        across = unit(np.cross(run, np.array([side, 0.0, 0.0])))
        rim = [root + across * BARBEL_W * 0.5, root + run * BARBEL_LEN, root - across * BARBEL_W * 0.5]
        lens(m, rim, root + run * BARBEL_LEN * 0.3, np.cross(run, across), 0.0015, BARBEL)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.248, -0.370)
EYE_R = 0.0170
EYE_LOOK = (0.92, 0.05, -0.38)


def eyes(m, level, BV, BT):
    n_pts = 4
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
            p = c + tt * math.cos(a) * EYE_R * 1.15 + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * 0.003)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.012, end=c + o * 0.009)


# ------------------------------------------------------------------ rig
# The herring's fish rig (koi -> trout -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, 0.250, -0.130), 0.0),
    ("tail", "body", (0.0, 0.250, 0.140), 0.160 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The koi at rest, straight. No head bone, so head_turn does nothing."""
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
    add("barbels", "body:rigid", barbels)
    add("dorsal", "body+tail", dorsal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    if level == 0:
        add("pelv_l", "body:rigid", paired, -1, PELVIC)
        add("pelv_r", "body:rigid", paired, 1, PELVIC)
    add("anal", "body+tail", anal)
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

"""Atlantic salmon, no sheet: built from the trout (trout.py) as a stylised
ocean salmon, as few triangles as still read as one.

library/creatures/salmon.json is `like` trout at scale 1.7, so it takes the
herring's fish rig (body and tail). The tables here are in units of the
fish's length (snout at z -0.5, the tail's tips at +0.5) and SCALE is the
voxel salmon's length, 0.80 m.

What makes it a salmon and not a trout: a longer, sleeker torpedo with a
slimmer tail stock; a slightly hooked jaw (the snout's point set low under a
sloping forehead, a dark mouth line along the jaw); a tail with a shallow
fork; steel-blue back over bright silver flanks (the entry's bright morph);
small black spots on the back and the tail, as single dark faces.

Six six-point body rings (four far), four-point dorsal and anal fins, a
three-point adipose, four-point pectorals, no pelvics.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "salmon"
TITLE = "Salmon"
GAME_CREATURE = "salmon"
SCALE = 0.80
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.24 * SCALE, -0.36 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry's bright morph: herring (62, 80, 86) the back, silver (196, 200,
# 204) the flank, fin (56, 66, 70), spot (30, 32, 34).
BACK = rgb(58, 82, 98)        # steel blue, a shade bluer than the entry
SNOUT = rgb(50, 66, 78)
SILVER = rgb(196, 200, 204)
SHEEN = rgb(176, 190, 204)    # the upper flank, blue-silver
BELLY = rgb(236, 168, 172)    # the user: a rosy pink belly
ROSE = rgb(226, 178, 184)     # the lower flank, blending the pink up into the silver
FIN = rgb(56, 66, 70)
TAILC = rgb(70, 84, 92)
SPOT = rgb(30, 32, 34)
MOUTH = rgb(36, 40, 44)
EYE = rgb(12, 12, 16)
ACCENTS = [EYE, SPOT]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
BODY = [
    (-0.410, 0.268, 0.178, 0.046),   # behind the jaw, before the eye
    (-0.270, 0.318, 0.148, 0.070),   # the gill cover's back edge
    (-0.090, 0.338, 0.136, 0.076),   # deepest, ahead of the dorsal fin
    (0.050, 0.326, 0.150, 0.066),
    (0.180, 0.296, 0.182, 0.044),    # over the anal fin
    (0.320, 0.268, 0.214, 0.020),    # the tail stock, slim on a salmon
]
BODY_FAR = (0, 2, 4, 5)
NOSE = (0.0, 0.196, -0.500)          # low: the jaw's hook under a sloping brow
BODY_END = (0.0, 0.242, 0.345)
UPPER, LOWER = 0.34, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.92 * w, top - UPPER * d), (0.86 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


def spotted(c, salt, cut):
    return hash3(np.array([abs(c[0]), c[1], c[2]]) * 13.0 + salt) > cut


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        # spots only where the back's faces are small, toward the tail stock;
        # whole faces further forward read as blotches
        if 0.10 < z < 0.32 and spotted(c, 0.7, 0.0):
            return SPOT
        return mix(BACK, SNOUT, smooth(-0.30, -0.45, z))
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        col = SHEEN if f < 0.5 else ROSE
        # the mouth line along the jaw, ahead of the eye
        return mix(col, MOUTH, 0.75 * smooth(-0.40, -0.47, z) * (f > 0.5))
    return BELLY


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL = [(-0.075, 0.330), (-0.030, 0.420), (0.035, 0.405), (0.055, 0.322)]
ADIPOSE = [(0.215, 0.282), (0.255, 0.318), (0.282, 0.278)]
ANAL = [(0.140, 0.195), (0.170, 0.135), (0.245, 0.158), (0.250, 0.205)]
# a shallow fork: the middle point well behind the stock, the lobes past it
TAIL = [(0.300, 0.262), (0.400, 0.330), (0.500, 0.385), (0.462, 0.242),
        (0.500, 0.098), (0.400, 0.152), (0.300, 0.220)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.360, 0.242)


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


def tail_colour(c, i, j):
    # a few small black spots on the tail, the same both sides
    if j in (1, 4):
        return SPOT
    return TAILC * (1.0 + 0.05 * hash3(c * 53.0))


def dorsal(m, level):
    midline_fin(m, DORSAL, 0.004, lambda c, i, j: SPOT if j == 1 else FIN)


def adipose(m, level):
    midline_fin(m, ADIPOSE, 0.004, BACK)


def anal(m, level):
    midline_fin(m, ANAL, 0.003, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, tail_colour if level == 0 else TAILC, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `across`.
PECTORAL = dict(root=(0.055, 0.180, -0.265), run=(0.45, -0.30, 0.84), length=0.105, chord=0.030)


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + up * ch * 0.5, root + run * L, root + run * L * 0.55 - up * ch * 0.2, root - up * ch * 0.5]
    if level:
        rim = [rim[0], rim[1], rim[3]]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.0025, FIN)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.262, -0.385)
EYE_R = 0.0125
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
            rim.append((p if h is None else h) + o * 0.0012)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.012, end=c + o * 0.005)


# ------------------------------------------------------------------ rig
# The herring's fish rig (salmon -> trout -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, 0.240, -0.130), 0.0),
    ("tail", "body", (0.0, 0.245, 0.140), 0.160 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The salmon at rest, straight. No head bone, so head_turn does nothing."""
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
    add("dorsal", "body:rigid", dorsal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    add("adipose", "body+tail", adipose)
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

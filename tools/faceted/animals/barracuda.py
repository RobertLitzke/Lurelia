"""Great barracuda, no sheet: built from the salmon (salmon.py, from the
trout) as a stylised barracuda, as few triangles as still read as one.

library/creatures/barracuda.json is `like` herring at scale 4.0, so it takes
the herring's fish rig (body and tail). The tables are in units of the fish's
length (lower jaw at z -0.5, the tail's tips at +0.5) and SCALE is the voxel
barracuda's length, 1.26 m; STRETCH then draws it out 1.35x along z
(1.70 m) with the height kept, as the user asked for a longer fish. The voxel fish is the herring blown up four times,
so it is far deeper than a barracuda: matched on length, this one is about
two thirds its height.

What makes it a barracuda: a long thin torpedo, a long pointed head with the
lower jaw jutting past the upper (its own wedge under the snout); two small
dorsal fins well apart, the second over the anal fin near the tail; a forked
tail, dark as the entry's fins are; silver with faint dark bars on the back.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "barracuda"
TITLE = "Barracuda"
GAME_CREATURE = "barracuda"
SCALE = 1.26
STRETCH = 1.35   # the user: longer and slimmer; z only, so the height stays
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.24 * SCALE, -0.38 * SCALE * STRETCH)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring (112, 120, 126) the back, silver (150, 158, 168) the
# flank, fin (36, 28, 24).
BACK = rgb(112, 120, 126)
BAR = rgb(72, 80, 90)          # the faint bars: the back, a shade darker
SNOUT = rgb(98, 106, 114)
SILVER = rgb(168, 176, 186)
BELLY = rgb(214, 218, 222)
FIN = rgb(36, 28, 24)
FIN_PALE = rgb(110, 116, 120)
EYE = rgb(12, 12, 16)
ACCENTS = [EYE, FIN]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
BODY = [
    (-0.400, 0.258, 0.204, 0.024),   # behind the snout's point
    (-0.260, 0.288, 0.172, 0.042),   # the gill cover's back edge
    (-0.080, 0.298, 0.162, 0.048),
    (0.100, 0.292, 0.168, 0.044),
    (0.240, 0.270, 0.192, 0.030),    # under the second dorsal
    (0.340, 0.250, 0.212, 0.015),    # the tail stock
]
BODY_FAR = (0, 2, 4, 5)
NOSE = (0.0, 0.236, -0.478)          # the upper jaw's point, behind the lower
BODY_END = (0.0, 0.231, 0.360)
UPPER, LOWER = 0.32, 0.70

# the jutting lower jaw: a wedge in the midline plane, (z, y)
JAW = [(-0.380, 0.226), (-0.500, 0.228), (-0.420, 0.198)]
JAW_TH = 0.012


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.92 * w, top - UPPER * d), (0.88 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


# the faint bars on the back, (from, to) along z
BARS = [(-0.20, -0.12), (-0.02, 0.06), (0.14, 0.22)]


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    bar = any(a < z < b for a, b in BARS)
    if band == 0:
        return BAR if bar else mix(BACK, SNOUT, smooth(-0.30, -0.45, z))
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        return mix(SILVER, BAR, 0.35) if (bar and f < 0.5) else SILVER
    return BELLY


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=13,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL1 = [(-0.070, 0.290), (-0.040, 0.350), (0.030, 0.292)]
DORSAL2 = [(0.190, 0.272), (0.210, 0.322), (0.265, 0.262)]
ANAL = [(0.190, 0.190), (0.215, 0.146), (0.265, 0.200)]
# deeply forked, the lobes long
TAIL = [(0.330, 0.247), (0.420, 0.300), (0.500, 0.352), (0.440, 0.231),
        (0.500, 0.110), (0.420, 0.162), (0.330, 0.215)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.380, 0.231)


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
    midline_fin(m, DORSAL1, 0.004, FIN_PALE)
    midline_fin(m, DORSAL2, 0.004, FIN_PALE)


def anal(m, level):
    midline_fin(m, ANAL, 0.004, FIN_PALE)


def jaw(m, level):
    midline_fin(m, JAW, JAW_TH, SILVER)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, FIN, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `across`.
PECTORAL = dict(root=(0.040, 0.190, -0.250), run=(0.45, -0.25, 0.86), length=0.070, chord=0.022)


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + up * ch * 0.5, root + run * L, root - up * ch * 0.5]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.002, FIN_PALE)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.234, -0.340)
EYE_R = 0.0110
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
            p = c + tt * math.cos(a) * EYE_R * 1.05 / STRETCH + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.15, -o)
            rim.append((p if h is None else h) + o * 0.0012)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.012, end=c + o * 0.005)


# ------------------------------------------------------------------ rig
# The herring's fish rig (barracuda -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, 0.231, -0.100), 0.0),
    ("tail", "body", (0.0, 0.231, 0.180), 0.150 * SCALE * STRETCH),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The barracuda at rest, straight. No head bone, so head_turn does nothing."""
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
    add("jaw", "body:rigid", jaw)
    add("dorsal", "body+tail", dorsal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    add("anal", "body+tail", anal)
    add("tail", "tail", tail)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    k = np.array([SCALE, SCALE, SCALE * STRETCH])
    JOINTS.update({b: np.array(j) * k for b, _, j, _ in BONES})
    return V * k, T, C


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

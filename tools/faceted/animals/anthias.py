"""Anthias, no sheet: built from the parrotfish (parrotfish.py, from the koi)
as a stylised male anthias (sea goldie), as few triangles as still read as one.

library/creatures/anthias.json is `like` herring at scale 0.33, so it takes
the herring's fish rig (body and tail). The tables are in units of the fish's
length (snout at z -0.5, the tail's tips at +0.5) and SCALE is the voxel
anthias's length, 0.104 m.

What makes it an anthias: a small slim body with a short pointed snout and a
big eye; a lyre tail, deeply forked, its upper and lower lobes run out into
long thin tips; the male's long third dorsal spine standing up as a
streamer from the front of the dorsal fin; long pelvic fins; orange with the
entry's pink on the belly and a pink stripe from the eye down to the
pectoral.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "anthias"
TITLE = "Anthias"
GAME_CREATURE = "anthias"
SCALE = 0.104
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.24 * SCALE, -0.34 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring and fin (232, 120, 52), silver (232, 128, 150).
ORANGE = rgb(232, 120, 52)
GOLD = rgb(244, 150, 60)       # the back, a shade lighter
PINK = rgb(232, 128, 150)
BELLY = rgb(240, 160, 176)
FIN = rgb(232, 120, 52)
TIP = rgb(246, 176, 96)        # the fins' paler edges
STREAK = rgb(206, 64, 96)      # the long spine and the lyre's tips, deeper pink-red
EYE = rgb(14, 12, 12)
ACCENTS = [EYE, PINK, STREAK]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
AXIS = 0.215
BODY = [
    (-0.400, 0.275, 0.160, 0.042),   # behind the snout
    (-0.270, 0.325, 0.110, 0.066),   # the gill cover's back edge
    (-0.080, 0.340, 0.098, 0.070),   # deepest
    (0.100, 0.322, 0.112, 0.058),
    (0.230, 0.284, 0.150, 0.036),
    (0.315, 0.255, 0.178, 0.020),    # the tail stock
]
BODY_FAR = (0, 2, 4, 5)
NOSE = (0.0, 0.222, -0.500)
BODY_END = (0.0, AXIS, 0.335)
UPPER, LOWER = 0.25, 0.75


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.92 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 2:
        return BELLY
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        if -0.40 < z < -0.25 and f > 0.45:
            return PINK  # the stripe from the eye down to the pectoral
        return ORANGE
    return GOLD


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=19,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL = [(-0.220, 0.315), (-0.170, 0.372), (0.180, 0.370), (0.240, 0.290), (0.000, 0.320)]
# the male's third spine: a thin streamer of its own, standing from the fin's front
SPINE = [(-0.172, 0.330), (-0.150, 0.470), (-0.140, 0.330)]
SPINE_MID = (-0.156, 0.360)
ANAL = [(0.060, 0.115), (0.120, 0.060), (0.240, 0.105), (0.250, 0.160), (0.150, 0.130)]
# the lyre: forked deep, the lobes run out into long thin tips
TAIL = [(0.300, 0.245), (0.400, 0.330), (0.500, 0.430), (0.440, 0.285), (0.420, 0.215),
        (0.440, 0.145), (0.500, 0.000), (0.400, 0.100), (0.300, 0.185)]
TAIL_FAR = (0, 2, 4, 6, 8)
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
    midline_fin(m, DORSAL, 0.006, FIN)
    midline_fin(m, SPINE, 0.004, STREAK, mid=SPINE_MID)


def anal(m, level):
    midline_fin(m, ANAL, 0.006, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    if level == 0:
        col = lambda c, i, j: STREAK if j in (1, 2, 5, 6) else TIP if j in (3, 4) else FIN  # noqa: E731
    else:
        col = lambda c, i, j: STREAK if j in (1, 2) else FIN  # noqa: E731
    midline_fin(m, pts, 0.006, col, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.060, 0.180, -0.230), run=(0.50, -0.20, 0.84), length=0.130, chord=0.060,
                rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)], col=TIP)
# long thin pelvics trailing down and back from under the chest
PELVIC = dict(root=(0.025, 0.115, -0.200), run=(0.12, -0.55, 0.83), length=0.190, chord=0.035,
              rim=[(0.0, 0.5), (1.0, 0.0), (0.0, -0.5)], col=STREAK)


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.004, fin["col"])


# ------------------------------------------------------------------ eyes
# On the flank face, between the ring's upper and lower points (on a ridge at
# a ring point the eye broke up). An anthias's eye is big for its head.
EYE_AT = (0.0, 0.218, -0.360)
EYE_R = 0.030
EYE_LOOK = (0.92, 0.08, -0.38)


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
            rim.append((p if h is None else h) + o * 0.004)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.012, end=c + o * 0.012)


# ------------------------------------------------------------------ rig
# The herring's fish rig (anthias -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.130), 0.0),
    ("tail", "body", (0.0, AXIS, 0.160), 0.150 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The anthias at rest, straight. No head bone, so head_turn does nothing."""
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
    if level == 0:
        add("pelv_l", "body:rigid", paired, -1, PELVIC)
        add("pelv_r", "body:rigid", paired, 1, PELVIC)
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

"""Channel catfish, no sheet: built from the koi (koi.py, from the salmon and
the trout) as a stylised channel catfish, as few triangles as still read as one.

library/creatures/channel_catfish.json is `like` trout at scale 1.3, so it
takes the herring's fish rig (body and tail). The tables are in units of the
fish's length (snout at z -0.5, the tail's tips at +0.5) and SCALE is the
voxel catfish's length, 0.615 m.

What makes it a channel catfish: a flat, broad head, wider than it is deep,
with a wide flat snout; four barbels as thin lens strips (two long ones from
the mouth's corners, two short chin barbels); a small high dorsal fin set well
forward; an adipose fin; a long anal fin; a forked tail; grey-olive back over
a pale belly, with a few dark speckles on the flanks as single faces.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "channel_catfish"
TITLE = "Channel catfish"
GAME_CREATURE = "channel_catfish"
SCALE = 0.615
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.23 * SCALE, -0.36 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: herring (104, 104, 92) the back, silver (196, 190, 176) the
# belly, fin (84, 84, 74).
BACK = rgb(104, 104, 92)
SNOUT = rgb(92, 94, 82)
FLANK = rgb(150, 148, 132)     # between: the back fading to the belly
BELLY = rgb(196, 190, 176)
FIN = rgb(84, 84, 74)
SPECK = rgb(48, 48, 42)
BARBEL = rgb(62, 62, 54)
EYE = rgb(12, 12, 16)
ACCENTS = [EYE, SPECK]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width) and, on the
# head, the section's (upper, lower, upper width, lower width) to flatten it.
FLAT = (0.24, 0.80, 1.0, 1.0)
BODY = [
    (-0.420, 0.262, 0.186, 0.074) + FLAT,   # the broad flat head, behind the mouth
    (-0.290, 0.300, 0.170, 0.098) + FLAT,   # widest, at the gill
    (-0.120, 0.320, 0.158, 0.084),          # deepest, at the dorsal fin
    (0.050, 0.306, 0.166, 0.064),
    (0.200, 0.282, 0.188, 0.042),           # over the anal fin
    (0.320, 0.262, 0.206, 0.022),           # the tail stock
]
BODY_FAR = (0, 1, 3, 5)
NOSE = (0.0, 0.222, -0.500)
BODY_END = (0.0, 0.234, 0.345)
SECTION = (0.30, 0.62, 0.92, 0.90)


def section(top, bot, w, up, lo, ku, kl):
    d = top - bot
    return [(0.0, top), (ku * w, top - up * d), (kl * w, top - lo * d), (0.0, bot)]


def ring(row):
    z, top, bot, w = row[:4]
    shape = row[4:] if len(row) > 4 else SECTION
    return np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, *shape))])


def speckled(c):
    return hash3(np.array([abs(c[0]), c[1], c[2]]) * 13.0 + 0.3) > 0.45


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        return mix(BACK, SNOUT, smooth(-0.30, -0.45, z))
    if band == 1:
        if 0.0 < z < 0.30 and speckled(c):
            return SPECK
        return FLANK
    return BELLY


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    skin(m, [ring(r) for r in rows], body_colour, start=NOSE, end=BODY_END,
         jitter=0.001 if level == 0 else 0.0, seed=17, organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL = [(-0.165, 0.310), (-0.130, 0.405), (-0.050, 0.308)]
ADIPOSE = [(0.180, 0.276), (0.225, 0.302), (0.262, 0.266)]
ANAL = [(0.040, 0.176), (0.080, 0.122), (0.250, 0.150), (0.275, 0.196)]
TAIL = [(0.300, 0.258), (0.400, 0.312), (0.500, 0.356), (0.430, 0.234),
        (0.500, 0.112), (0.400, 0.156), (0.300, 0.210)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.360, 0.234)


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
    midline_fin(m, DORSAL, 0.004, FIN)


def adipose(m, level):
    midline_fin(m, ADIPOSE, 0.004, BACK)


def anal(m, level):
    midline_fin(m, ANAL, 0.003, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, FIN, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.075, 0.192, -0.270), run=(0.60, -0.25, 0.76), length=0.110, chord=0.045,
                rim=[(0.0, 0.5), (1.0, 0.15), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.0025, FIN)


# Barbels: thin lens strips, (root, run, length, width): the long pair from
# the mouth's corners, out, back and a little down; the short chin pair down.
BARBELS = [((0.062, 0.214, -0.455), (0.78, -0.12, 0.62), 0.200, 0.014),
           ((0.020, 0.194, -0.450), (0.30, -0.60, 0.74), 0.085, 0.010)]


def barbels(m, level):
    for root, run, L, w in BARBELS if level == 0 else BARBELS[:1]:
        for side in (-1, 1):
            s3 = np.array([side, 1.0, 1.0])
            r0 = np.array(root) * s3
            d = unit(np.array(run) * s3)
            across = unit(np.cross(d, UP))
            n = unit(np.cross(d, across))
            rim = [r0 + across * w * 0.5, r0 + d * L, r0 - across * w * 0.5]
            lens(m, rim, r0 + d * L * 0.3, n, 0.002, BARBEL)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.250, -0.340)
EYE_R = 0.0130
EYE_LOOK = (0.92, 0.05, -0.38)


def eyes(m, level, BV, BT):
    # The rim lies on the plane of the face the eye's centre hits, lifted a
    # little: on a convex body that plane stands outside every face beside it,
    # so a rim crossing a ridge no longer sinks into the next face, as one cast
    # point by point onto the surface did here.
    n_pts = 4
    for side in (-1, 1):
        _, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.3, -d)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - n * (-n[2]))
        vv = unit(np.cross(n, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts + math.pi / 2
            rim.append(c + tt * math.cos(a) * EYE_R * 1.15 + vv * math.sin(a) * EYE_R + n * 0.002)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - n * 0.012, end=c + o * 0.007)


# ------------------------------------------------------------------ rig
# The herring's fish rig (channel_catfish -> trout -> herring): body and tail.
# Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, 0.234, -0.120), 0.0),
    ("tail", "body", (0.0, 0.234, 0.150), 0.160 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The catfish at rest, straight. No head bone, so head_turn does nothing."""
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

"""Butterflyfish, no sheet: built from the angelfish (angelfish.py, from the
koi) as a stylised reef butterflyfish, as few triangles as still read as one.

library/creatures/butterflyfish.json is the root of the deep-bodied reef fish
and carries their fish rig (body and tail). The tables are in units of the
fish's length (snout at z -0.5, the tail's edge at +0.5) and SCALE is the
voxel butterflyfish's length, 0.19 m.

What makes it a butterflyfish: a small round disc, as deep as it is long
without the tail, with a short pointed snout; soft dorsal and anal fins that
round off the back of the disc; a small square tail; lemon yellow, paler on
the lower front; a black bar down through the eye (the entry's band, its eye
the entry's pale colour with a dark pupil); and a dark false eyespot high on
the rear of the body.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "butterflyfish"
TITLE = "Butterflyfish"
GAME_CREATURE = "butterflyfish"
SCALE = 0.19
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.40 * SCALE, -0.34 * SCALE)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: body and fin (240, 200, 44), band and dark (36, 28, 24), eye (235, 235, 225).
YELLOW = rgb(240, 200, 44)
PALE = rgb(252, 244, 206)      # the belly, toward white
FIN = rgb(244, 192, 40)
TAIL_COL = rgb(248, 222, 110)  # the tail, paler: thin rays
BAND = rgb(36, 28, 24)
IRIS = rgb(235, 235, 225)
PUPIL = rgb(14, 12, 12)
SPOT_RING = rgb(250, 244, 220)
ACCENTS = [BAND, IRIS, PUPIL]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width). The first
# two rings are the band's edges, so the band is whole faces.
AXIS = 0.385
BODY = [
    (-0.430, 0.465, 0.335, 0.020),   # the short snout
    (-0.360, 0.565, 0.225, 0.040),   # the band's front edge
    (-0.255, 0.640, 0.150, 0.052),   # the band's back edge
    (-0.100, 0.680, 0.120, 0.056),   # deepest
    (0.060, 0.650, 0.135, 0.050),
    (0.170, 0.570, 0.210, 0.036),
    (0.255, 0.460, 0.310, 0.018),    # the tail stock
]
BODY_FAR = (0, 1, 2, 4, 6)
NOSE = (0.0, 0.405, -0.500)
BODY_END = (0.0, AXIS, 0.285)
UPPER, LOWER = 0.30, 0.70
BAND_Z = (-0.36, -0.255)


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.95 * w, top - UPPER * d), (0.95 * w, top - LOWER * d), (0.0, bot)]


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if BAND_Z[0] < z < BAND_Z[1]:
        return BAND
    if band == 2:
        return mix(PALE, YELLOW, smooth(-0.20, 0.20, z))
    return YELLOW


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.001 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

# soft rays rounding off the back of the disc, the rear lobes reaching the stock
DORSAL = [(-0.230, 0.580), (-0.040, 0.715), (0.170, 0.700), (0.285, 0.560), (0.200, 0.500)]
ANAL = [(-0.040, 0.160), (0.110, 0.075), (0.250, 0.150), (0.285, 0.290), (0.200, 0.270)]
TAIL = [(0.240, 0.430), (0.390, 0.560), (0.500, 0.555), (0.500, 0.215), (0.390, 0.210), (0.240, 0.340)]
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


def dorsal(m, level):
    midline_fin(m, DORSAL, 0.006, FIN)


def anal(m, level):
    midline_fin(m, ANAL, 0.006, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.006, TAIL_COL, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `up`. `rim` is (along, across) as fractions of length and chord.
PECTORAL = dict(root=(0.040, 0.340, -0.200), run=(0.45, -0.25, 0.86), length=0.120, chord=0.060,
                rim=[(0.0, 0.5), (1.0, 0.1), (0.0, -0.5)])


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.3, np.cross(run, up), 0.004, TAIL_COL)


# ------------------------------------------------------------------ eyes and spot
# Each is a flat lens seated on the flank face (between the ring's upper and
# lower points, where the face is flat), turned by `look`, lifted `lift`.
EYE_AT = (0.0, 0.420, -0.310)
EYE_R = 0.034
EYE_LOOK = (0.92, 0.05, -0.38)
SPOT_AT = (0.0, 0.520, 0.120)
SPOT_R = 0.040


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


def spot(m, level, BV, BT):
    seat(m, BV, BT, SPOT_AT, SPOT_R, 5 if level == 0 else 4, BAND, (1.0, 0.0, 0.0), 0.004)


# ------------------------------------------------------------------ rig
# The butterflyfish's own fish rig: body and tail, the tail joint at the
# stock. Joints in the tables' units; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, AXIS, -0.100), 0.0),
    ("tail", "body", (0.0, AXIS, 0.170), 0.100 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The butterflyfish at rest, straight. No head bone, so head_turn does nothing."""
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
    add("spot", "body:rigid", spot, *parts["body"])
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

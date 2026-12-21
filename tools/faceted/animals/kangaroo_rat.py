"""Kangaroo rat: the rabbit (rabbit.py) reshaped, no sheet.

library/creatures/kangaroo_rat.json is `like: rabbit` (the hopper rig: body,
head, two ears, one bone a leg, a tail, no neck bone), so this is the
rabbit's code through `_form.swapped`, its tables rewritten in the rabbit's
traced frame and the whole scaled down to the voxel kangaroo rat. Against the
rabbit: a bigger head with bigger eyes, small round ears, a smaller body, tiny
fore paws, longer hind feet, and a very long tail with a dark tufted end held
up in an arc. Sandy above, white below, with a white stripe across the hip
and a white spot over each eye.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import rabbit as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, full_ring, mix, path_frames, place, poly, rgb, seat_eye, skin, smooth, surface_hit, unit  # noqa: E402

NAME = "kangaroo_rat"
TITLE = "Kangaroo rat"
GAME_CREATURE = "kangaroo_rat"
SCALE = 0.5
ORGANIC = base.ORGANIC
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
REFS = {}
HEAD_FOCUS = (0.0, 0.21 * SCALE, -0.20 * SCALE)

# ------------------------------------------------------------------ colours (the entry's sand and white)

SAND = rgb(196, 170, 130)
WHITE = rgb(230, 218, 196)
COLOURS = dict(
    COAT=SAND, COAT_TOP=rgb(176, 148, 108), COAT_DARK=rgb(150, 122, 88), CREAM=WHITE, BELLY=WHITE,
    FACE=rgb(200, 174, 134), CHEEK=mix(SAND, WHITE, 0.5), EAR_IN=rgb(206, 160, 142), EAR_RIM=rgb(160, 132, 96),
    PAW=WHITE, PUFF=WHITE, NOSE=rgb(150, 104, 96), MOUTH=rgb(98, 76, 60), LID=rgb(48, 36, 28), EYE=rgb(12, 9, 8),
)
TAIL_DARK = rgb(84, 66, 50)
ACCENTS = [COLOURS["LID"], COLOURS["EYE"], COLOURS["NOSE"], COLOURS["MOUTH"], TAIL_DARK]

# ------------------------------------------------------------------ tables (the rabbit's frame)

BODY = [  # smaller and pear-shaped: narrow at the shoulder, full at the haunch
    (-0.150, 0.180, 0.105, 0.032, 0.55),
    (-0.125, 0.210, 0.085, 0.042, 0.50),
    (-0.085, 0.222, 0.070, 0.050, 0.50),
    (-0.045, 0.224, 0.060, 0.054, 0.55),
    (0.000, 0.232, 0.054, 0.062, 0.60),
    (0.040, 0.240, 0.054, 0.072, 0.62),
    (0.080, 0.238, 0.058, 0.080, 0.64),
    (0.120, 0.222, 0.060, 0.080, 0.64),
    (0.150, 0.198, 0.064, 0.072, 0.62),
    (0.175, 0.170, 0.068, 0.058, 0.60),
    (0.195, 0.136, 0.074, 0.040, 0.60),
]
NECK = [
    (-0.070, 0.220, 0.095, 0.046),
    (-0.100, 0.250, 0.100, 0.048),
    (-0.122, 0.275, 0.120, 0.046),
    (-0.138, 0.285, 0.145, 0.042),
]
HEAD_BACK = np.array([0.0, 0.222, -0.112])
HEAD_NOSE = np.array([0.0, 0.196, -0.272])
HK = 1.16  # the head bigger than the rabbit's
HEAD = [(s, (w * HK, a * HK, b * HK, br, jw)) for s, (w, a, b, br, jw) in base.HEAD]
EYE_S = 0.40
EYE_R = 0.025  # big dark eyes

EAR_BASE = np.array([0.040, 0.300, -0.128])
EAR_TIP = np.array([0.064, 0.352, -0.116])

FORE = [  # tiny fore legs, the paws held under the chin
    (0.030, -0.100, 0.140, 0.016, 0.020, 0.020),
    (0.034, -0.108, 0.100, 0.012, 0.014, 0.014),
    (0.034, -0.116, 0.060, 0.010, 0.010, 0.010),
    (0.034, -0.120, 0.025, 0.009, 0.009, 0.009),
    (0.034, -0.124, 0.010, 0.011, 0.022, 0.010),
    (0.034, -0.126, 0.0, 0.011, 0.024, 0.010),
]
FOOT = [  # longer hind feet
    (0.066, 0.200, 0.036, 0.016),
    (0.066, 0.160, 0.040, 0.019),
    (0.064, 0.085, 0.026, 0.017),
    (0.062, 0.010, 0.018, 0.016),
    (0.060, -0.035, 0.011, 0.013),
]

TAIL = [  # (centre, radius): from inside the rump, up and back in a tall arc, the tuft curling over at the end
    ((0.0, 0.090, 0.178), 0.020),
    ((0.0, 0.105, 0.212), 0.013),
    ((0.0, 0.160, 0.250), 0.011),
    ((0.0, 0.225, 0.280), 0.010),
    ((0.0, 0.295, 0.305), 0.0095),
    ((0.0, 0.360, 0.322), 0.009),
    ((0.0, 0.405, 0.330), 0.012),   # the tuft starts
    ((0.0, 0.440, 0.330), 0.022),
    ((0.0, 0.460, 0.315), 0.024),
    ((0.0, 0.462, 0.290), 0.016),
]
TAIL_END = (0.0, 0.455, 0.270)


def body_colour(c, *_):
    P = COLOURS
    x, y, z = c
    col = mix(P["BELLY"], P["COAT"], smooth(0.085, 0.115, y))
    col = mix(col, P["COAT_TOP"], smooth(0.19, 0.23, y))
    col = mix(col, P["CREAM"], smooth(-0.10, -0.135, z) * smooth(0.19, 0.14, y))
    # the white stripe across the hip, from the flank back to the root of the tail
    band = smooth(0.030, 0.014, abs(y - (0.150 - 0.25 * max(0.0, z - 0.06)))) * smooth(0.03, 0.07, z)
    return mix(col, P["CREAM"], band * smooth(0.035, 0.055, abs(x)))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 7, 9)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, r, r, math.pi / 2)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return WHITE  # the tuft's pale tip
        if i >= n - 4:
            return TAIL_DARK
        # dark above, pale below along the shaft
        top = (j % sides) in (0, 1, sides - 1)
        return mix(COLOURS["COAT_TOP"], TAIL_DARK, 0.5) if top else WHITE

    skin(m, rings, col, start="flat", end=TAIL_END, seed=7, organic=ORGANIC)


def head(m, level):
    """The rabbit's head and skin colours, with bigger eyes and a white spot over each."""
    P = COLOURS
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:
            return P["NOSE"] if side_j <= 1 else (P["MOUTH"] if side_j == half - 1 else P["CHEEK"])
        s = ss[max(i, 0)]
        low = (4 <= side_j) if level == 0 else (3 <= side_j)
        if low:
            return mix(P["CHEEK"], WHITE, 0.6 if side_j >= half - 1 else 0.3)
        if side_j <= 1:
            return mix(P["COAT_TOP"], P["FACE"], smooth(0.10, 0.40, s))
        if 0.15 < s < 0.40 and side_j == 2:
            return WHITE  # the spot over the eye
        return mix(P["COAT"], P["FACE"], smooth(0.1, 0.3, s))

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.002, seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[2][1]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.45 + v * 0.10)
        c0 = head_at(EYE_S) + v * (0.22 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.2, -u * side)
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            ring.append((x * EYE_R, y * EYE_R * 0.9))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.001, depth=0.003)
        skin(m, [outer, lid], lambda *_: P["LID"])
        skin(m, [lid], lambda *_: P["EYE"], end=ball + o * 0.004)
    return t, u, v


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


K = SCALE / base.SCALE
BONES = [
    ("body", None, (0.0, 0.15, 0.02), 0.0),
    ("head", "body", (0.0, 0.20, -0.095), 0.06 * K),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015 * K),
    ("ear_r", "head", tuple(EAR_BASE), 0.015 * K),
    ("leg_fl", "body", (-0.034, 0.125, -0.100), 0.03 * K),
    ("leg_fr", "body", (0.034, 0.125, -0.100), 0.03 * K),
    ("leg_hl", "body", (-0.058, 0.150, 0.115), 0.04 * K),
    ("leg_hr", "body", (0.058, 0.150, 0.115), 0.04 * K),
    ("tail", "body", (0.0, 0.090, 0.185), 0.015 * K),
]
FEED = dict(base.FEED)

SWAP = dict(BODY=BODY, NECK=NECK, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EYE_S=EYE_S, EAR_BASE=EAR_BASE,
            EAR_TIP=EAR_TIP, FORE=FORE, FOOT=FOOT, BONES=BONES, SCALE=SCALE, body_colour=body_colour, tail=tail,
            head=head, head_at=head_at, **COLOURS)


def build(level=0, head_turn=22.0, rest=False):
    """rabbit.build with this module's tables, colours and parts at SCALE."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

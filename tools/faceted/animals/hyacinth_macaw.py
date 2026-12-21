"""Hyacinth macaw: the toco toucan (toco_toucan.py) reshaped and recoloured
through `_form.swapped`, with no sheet (2026-12-18: proceed without studies).

The toucan is the nearest perching module with a big bill: an upright body
leaning head-up, folded twins, short rounded wings, the toucan's bare eye
patch. For the macaw the bill is a huge deep black hook (its own skin along a
path that turns down to the tip, with `flip_up=False`), the bare skin round the
eye and a crescent at the lower bill's base are yellow, everything else cobalt
blue, darker on the wings and tail. The tail is long and pointed, trailing
back from the rump, on the library rig's two tail bones (`tail+tail2`).

Built in the toucan's traced frame and scaled to about the voxel macaw's
length (1.03 m with the tail).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import toco_toucan as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, rgb, skin  # noqa: E402

NAME = "hyacinth_macaw"
TITLE = "Hyacinth macaw"
GAME_CREATURE = "hyacinth_macaw"
SCALE = 1.16
FLOOR = 0.1103 / SCALE  # the voxel macaw's lowest voxel, game metres

BLUE = rgb(40, 66, 196)
BLUE_LIGHT = rgb(70, 100, 220)
DARK = rgb(28, 44, 150)
SOOT = rgb(40, 44, 70)  # the underwing and under the tail
BILL_BLACK = rgb(30, 28, 32)
BILL_LIT = rgb(62, 60, 66)
YELLOW = rgb(245, 205, 40)
EYE = base.EYE
ACCENTS = [EYE, YELLOW, BILL_BLACK]


def tone(c, seed=23.0):
    return mix(BLUE, BLUE_LIGHT, 0.6 * (hash3(np.asarray(c) * seed) * 0.5 + 0.5) ** 2)


def body_colour(c, i, j):
    return tone(c, 21.0)


def head_colour(c):
    return tone(c, 23.0)


def wing_colour(c, top, f=0.0):
    if not top:
        return mix(SOOT, DARK, 0.4 * (hash3(np.asarray(c) * 11.0) * 0.5 + 0.5))
    return mix(DARK, BLUE, 0.5 * (hash3(np.asarray(c) * 11.0) * 0.5 + 0.5))


# The bill: deep at the base, the upper mandible curving down into a hook,
# a deep lower mandible under it. z, y of the middle line; half-width, half-depth.
BILL_PATH = [
    (-0.050, 0.318, 0.034, 0.056),
    (-0.068, 0.318, 0.032, 0.054),
    (-0.088, 0.310, 0.027, 0.046),
    (-0.104, 0.296, 0.021, 0.036),
    (-0.114, 0.279, 0.015, 0.026),
    (-0.118, 0.262, 0.010, 0.016),
    (-0.115, 0.248, 0.005, 0.008),
]
BILL_TIP = np.array([0.0, 0.234, -0.106])
BILL_FAR = (0, 2, 4, 6)


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in BILL_FAR]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    if level == 0:
        half = lambda w, d: [(0, d), (0.70 * w, 0.80 * d), (w, 0.20 * d), (0.90 * w, -0.40 * d), (0.55 * w, -0.85 * d), (0, -d)]  # noqa: E731
    else:
        half = lambda w, d: [(0, d), (w, 0.0), (0, -d)]  # noqa: E731
    rings = [place(p, u, v, full_ring(half(w, d))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[2] > -0.075 and c[1] < 0.296 and abs(c[0]) > 0.012:  # the yellow crescent at the lower bill's base
            return YELLOW
        return mix(BILL_BLACK, BILL_LIT, 0.5 * (hash3(np.asarray(c) * 31.0) * 0.5 + 0.5) if c[1] > 0.33 else 0.0)

    skin(m, rings, col, start="flat", end=BILL_TIP)


# A long, pointed tail sloping down from the rump about 25 degrees, so that the
# body's forward tip in flight (fly_tip 0.67) leaves it trailing a little above level.
TAIL = [  # z, y, half-width, half-thickness
    (0.250, 0.090, 0.040, 0.022),
    (0.330, 0.052, 0.046, 0.012),
    (0.425, 0.008, 0.040, 0.008),
    (0.520, -0.036, 0.030, 0.006),
    (0.605, -0.076, 0.018, 0.004),
]
TAIL_TIP = np.array([0.0, -0.104, 0.668])
TAIL2_Z = 0.425


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring([(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)] if level == 0
                                      else [(0, h), (w, 0.0), (0, -h)]))
             for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]

    def col(c, i, j):
        under = c[1] < float(np.interp(c[2], [r[0] for r in TAIL], [r[1] for r in TAIL])) - 0.002
        tt = hash3(np.asarray(c) * 29.0) * 0.5 + 0.5
        return mix(SOOT, DARK, 0.4 * tt) if under else mix(DARK, BLUE, 0.5 * tt)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end=TAIL_TIP, seed=5, organic=0.5 * base.ORGANIC)


def marks():
    return [("body", "body", base.body, ()), ("head", "head", base.head, ()), ("bill", "head", bill, ()),
            ("tail", "tail+tail2", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", base.wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", base.wing, (1,)),
            ("leg_l", "leg_l", base.leg, (-1,)), ("leg_r", "leg_r", base.leg, (1,))]


K_BLEND = SCALE / base.SCALE
BONES = [(b, p, j, L * K_BLEND) for b, p, j, L in base.BONES]
BONES.insert(7, ("tail2", "tail", (0.0, float(np.interp(TAIL2_Z, [r[0] for r in TAIL], [r[1] for r in TAIL])), TAIL2_Z),
                 0.04 * K_BLEND))

NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, BONES=BONES, marks=marks, bill=bill, tail=tail,
    body_colour=body_colour, head_colour=head_colour, wing_colour=wing_colour, bib=lambda c: False,
    BLACK=BLUE, BLACK_LIGHT=BLUE_LIGHT, BROWN_BLACK=BLUE, WING_BLACK=DARK, UNDERWING=SOOT,
    WHITE=BLUE, WHITE_SHADE=BLUE_LIGHT, RED=BLUE, SKIN=YELLOW, RING=rgb(236, 180, 30), BILL_BLACK=BILL_BLACK,
    LEGS=rgb(96, 88, 88), CLAW=rgb(40, 38, 40), TAIL_COL=DARK,
)
FEED = base.FEED
WING_FOLD = base.WING_FOLD
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
HEAD_FOCUS = tuple(np.array([0.0, 0.31 + FLOOR, -0.04]) * SCALE)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

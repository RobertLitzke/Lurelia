"""Steller's jay: the sparrow (sparrow.py, the spotted towhee) reshaped and
recoloured through `_form.swapped`, with no sheet (2026-12-18), for the
library's `stellers_jay` (`like` sparrow at 1.6): a charcoal-black head, throat
and upper breast under a tall black crest (a thin faceted blade swept up and
back from the forehead, tagged `head`), a shining blue body, blue wings and a
longer blue tail, both barred black, a black bill and legs.

The sparrow's tables at K = 1.6 of its size (1.1 of the voxel jay's length), the tail a third longer."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, rgb, skin  # noqa: E402

NAME = "stellers_jay"
TITLE = "Steller's jay"
GAME_CREATURE = "stellers_jay"
K = 1.60  # of the sparrow's scale: 1.1 of the voxel jay's length (the entry's 1.6 / 0.85 came out 1.29)
FLOOR = 0.1120 / (base.SCALE * K)  # the voxel jay's lowest voxel, before SCALE
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array([0.0, 0.245 + FLOOR, -0.10]) * base.SCALE * K)
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY, RANGES, TAGS, JOINTS = base.CARRY, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
EYE = base.EYE
ACCENTS = [EYE]

CHAR = rgb(34, 36, 46)
CHAR_LIGHT = rgb(54, 58, 72)
CAP = rgb(22, 24, 32)
BLUE = rgb(40, 84, 156)
BLUE_LIGHT = rgb(62, 108, 180)
BREAST = rgb(58, 100, 166)
WING_BLUE = rgb(36, 92, 170)
BAR = rgb(18, 20, 30)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def tone(c, seed):
    return hash3(np.asarray(c) * seed) * 0.5 + 0.5


def charcoal(c, seed=23.0):
    return mix(CHAR, CHAR_LIGHT, 0.5 * tone(c, seed))


def blue(c, seed=23.0, col=BLUE):
    return mix(col, BLUE_LIGHT, 0.5 * tone(c, seed))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < -0.080 + (y - 0.15) * 0.4:  # the charcoal front: throat, upper breast, the nape's base
        return charcoal(c)
    if y < base.spine_at(z)[1] - 0.01:
        return blue(c, 23.0, BREAST)
    return blue(c)


def neck_colour(c, i, j):
    return charcoal(c, 27.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    if c[1] > base.head_at(s)[1] + 0.020:
        return mix(CAP, CHAR, 0.4 * tone(c, 29.0))
    return charcoal(c, 29.0)


def barred(c, seed, k=70.0):
    return BAR if (c[2] * k) % 1.0 < 0.22 else blue(c, seed, WING_BLUE)


def upper_colour(c, f):
    x = abs(c[0])
    if x < base.HAND_X and f < 0.5:  # the coverts
        return blue(c, 13.0, WING_BLUE)
    return barred(c, 13.0)


def lower_colour(c):
    return mix(CHAR, BLUE, 0.4 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return BAR
    if c[2] < -0.020 and j < n - 1:
        return blue(c, 11.0, WING_BLUE)
    return barred(c, 11.0, 80.0)


def tail_colour(c, *_):
    return barred(c, 29.0, 55.0)


TAIL = [(z if z < 0.09 else 0.085 + (z - 0.085) * 1.35, y if z < 0.09 else 0.108 + (y - 0.108) * 1.2, w, h)
        for z, y, w, h in base.TAIL]

# The crest: a thin blade from the forehead up and back (z, y, half-depth).
CREST = [
    (-0.112, 0.266, 0.0070),
    (-0.096, 0.288, 0.0120),
    (-0.076, 0.310, 0.0140),
    (-0.056, 0.328, 0.0120),
    (-0.040, 0.340, 0.0070),
]
CREST_TIP = (-0.028, 0.350)
CREST_W = 0.011


def crest(m, level):
    rows = CREST if level == 0 else [CREST[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring([(0, h), (CREST_W, 0.0), (0, -h)])) for p, (t, u, v), (_, _, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, *_: mix(CAP, CHAR, 0.4 * tone(c, 7.0)), start="flat",
         end=np.array([0.0, CREST_TIP[1], CREST_TIP[0]]))


_BASE_MARKS = base.marks


def marks():
    return _BASE_MARKS() + [("crest", "head", crest, ())]


NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, BONES=base.BONES, TAIL=TAIL, SPOTS=[], marks=marks,
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, upper_colour=upper_colour,
    lower_colour=lower_colour, folded_colour=folded_colour, tail_colour=tail_colour, hood=charcoal,
    INK=BAR, SLATE=WING_BLUE, BUFF=CHAR, RUF_DARK=CHAR, BILL=rgb(24, 24, 28), BILL_RIDGE=rgb(56, 56, 64),
    LEGS=rgb(30, 30, 34), CLAW=rgb(20, 20, 22), IRIS=rgb(30, 26, 26),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

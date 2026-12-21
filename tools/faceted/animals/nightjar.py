"""European nightjar: the starling (starling.py) recoloured and reshaped
through `_form.swapped`, with no sheet (2026-12-18), for the library's
`nightjar` (`like` starling at 1.4): cryptic grey-brown mottled like bark, a
flatter crown, a tiny dark bill, a big dark eye, a pale moustache, white spots
near the primary tips and the tail corners (the male's), long wings and tail.
K 1.4 of the starling's size."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import starling as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "nightjar"
TITLE = "European nightjar"
GAME_CREATURE = "nightjar"
K = 1.36
SCALE = base.SCALE * K
FLOOR = 0.1147 / SCALE  # the voxel nightjar's lowest voxel, before SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.24 + FLOOR, -0.10]) * SCALE)
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
EYE = base.EYE
WHITE = rgb(236, 232, 220)
ACCENTS = [EYE, WHITE]

GREY = rgb(132, 120, 104)
BROWN = rgb(98, 80, 62)
BUFF = rgb(176, 150, 112)
DARK = rgb(52, 42, 36)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def bark(c, seed=23.0, spots=0.0):
    """Mottled grey-brown, a dark streak or a buff fleck here and there."""
    h = hash3(np.asarray(c) * seed) * 0.5 + 0.5
    if h < 0.12:
        return DARK
    if h < 0.30:
        return BUFF
    return mix(GREY, BROWN, (h - 0.3) / 0.7)


def body_colour(c, i, j):
    return bark(c, 23.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    dy = c[1] - base.head_at(s)[1]
    if abs(c[0]) > 0.015 and -0.024 < dy < -0.014 and s > 0.4:  # the pale moustache
        return WHITE
    return bark(c, 29.0)


def upper_colour(c, f):
    x = abs(c[0])
    if base.HAND_X + 0.05 < x < base.HAND_X + 0.09 and f < 0.6:  # the white primary spots
        return WHITE
    return bark(c, 13.0)


def lower_colour(c):
    return mix(BUFF, BROWN, 0.5 * (hash3(np.asarray(c) * 13.0) * 0.5 + 0.5))


def folded_colour(c, outer, j, n):
    if not outer:
        return BROWN
    return bark(c, 11.0)


def tail_colour(c, *_):
    if c[2] > 0.185 and abs(c[0]) > 0.018:  # the white corners
        return WHITE
    return bark(c, 29.0)


HEAD = [(s, (w * 1.08, a * 0.80, b, brow)) for s, (w, a, b, brow) in base.HEAD]
BILL_PATH = [
    (-0.140, 0.230, 0.014, 0.007),
    (-0.146, 0.229, 0.010, 0.005),
    (-0.151, 0.228, 0.006, 0.0035),
    (-0.155, 0.227, 0.003, 0.0022),
]
BILL_TIP = np.array([0.0, 0.225, -0.160])
TAIL = [(z if z < 0.09 else 0.085 + (z - 0.085) * 1.4, y, w * 1.1, h) for z, y, w, h in base.TAIL]

NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, HEAD=HEAD, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, TAIL=TAIL, EYE_R=base.EYE_R * 1.35,
    coat=bark, body_colour=body_colour, head_colour=head_colour, upper_colour=upper_colour,
    lower_colour=lower_colour, folded_colour=folded_colour, tail_colour=tail_colour,
    BILL=DARK, BILL_BASE=rgb(40, 32, 28), LEGS=rgb(120, 100, 86), CLAW=DARK, IRIS=rgb(20, 16, 14), LORE=BROWN,
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

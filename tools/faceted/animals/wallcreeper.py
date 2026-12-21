"""Wallcreeper: the sparrow (sparrow.py, the spotted towhee) reshaped and
recoloured through `_form.swapped`, with no sheet (2026-12-18), for the
library's `wallcreeper` (`like` sparrow at 0.9): ash-grey above and below, a
black throat and breast (summer), crimson coverts and crimson bases to the
flight feathers with black tips and white spots, a short black tail tipped
white, and a long thin decurved black bill. K 0.88 of the sparrow's size."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "wallcreeper"
TITLE = "Wallcreeper"
GAME_CREATURE = "wallcreeper"
K = 0.88
FLOOR = 0.0630 / (base.SCALE * K)  # the voxel wallcreeper's lowest voxel, before SCALE
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array([0.0, 0.245 + FLOOR, -0.10]) * SCALE)
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY, RANGES, TAGS, JOINTS = base.CARRY, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
EYE = base.EYE
CRIMSON = rgb(200, 40, 60)
ACCENTS = [EYE, CRIMSON]

ASH = rgb(140, 146, 150)
ASH_LIGHT = rgb(166, 170, 172)
BLACK = rgb(30, 30, 34)
WHITE = rgb(236, 236, 232)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def tone(c, seed):
    return hash3(np.asarray(c) * seed) * 0.5 + 0.5


def ash(c, seed=23.0):
    return mix(ASH, ASH_LIGHT, 0.6 * tone(c, seed))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < -0.060 and y < base.spine_at(z)[1] + 0.005:  # the black throat and breast
        return mix(BLACK, ASH, 0.15 * tone(c, 23.0))
    return ash(c)


def neck_colour(c, i, j):
    return BLACK if c[1] < 0.228 else ash(c, 27.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    if c[1] < base.head_at(s)[1] - 0.010:
        return BLACK
    return ash(c, 29.0)


def flight(c, f, seed):
    """Crimson at the base of the flight feathers, black beyond with white spots."""
    if f < 0.45:
        return mix(CRIMSON, rgb(170, 30, 50), 0.5 * tone(c, seed))
    if tone(c, seed + 5.0) > 0.86:
        return WHITE
    return BLACK


def upper_colour(c, f):
    return flight(c, f if abs(c[0]) > base.HAND_X else f * 0.6, 13.0)


def lower_colour(c):
    return mix(BLACK, CRIMSON, 0.3 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return BLACK
    return flight(c, 0.2 if c[2] < 0.03 else 0.8, 11.0)


def tail_colour(c, *_):
    return WHITE if c[2] > 0.195 else BLACK


BILL_PATH = [  # long, thin and decurved
    (-0.131, 0.2390, 0.0080, 0.0090),
    (-0.152, 0.2365, 0.0052, 0.0060),
    (-0.172, 0.2315, 0.0034, 0.0040),
    (-0.190, 0.2245, 0.0020, 0.0024),
]
BILL_TIP = np.array([0.0, 0.2170, -0.204])

NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, SPOTS=[], BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP,
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, upper_colour=upper_colour,
    lower_colour=lower_colour, folded_colour=folded_colour, tail_colour=tail_colour, hood=ash,
    INK=BLACK, SLATE=ASH, BUFF=ASH, RUF_DARK=ASH, BILL=rgb(24, 24, 28), BILL_RIDGE=rgb(44, 44, 50),
    LEGS=rgb(30, 30, 34), CLAW=rgb(20, 20, 22), IRIS=rgb(30, 26, 26),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

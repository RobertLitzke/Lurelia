"""Rock ptarmigan in winter white: the Gambel's quail (gambels_quail.py) through
`_form.swapped`, after the library's `ptarmigan` (`like` gambels_quail at 1.9):
all white with no plume, a black line from the bill to the eye, a small red
comb over the eye, black outer tail feathers, and white feathered legs."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gambels_quail as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "ptarmigan"
TITLE = "Rock ptarmigan (winter)"
GAME_CREATURE = "ptarmigan"
K = 1.9
SCALE = base.SCALE * K
VOX_FLOOR = base.VOX_FLOOR * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
RANGES, TAGS, JOINTS, CARRY = base.RANGES, base.TAGS, base.JOINTS, base.CARRY
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
RED = rgb(200, 46, 40)
BLACK = rgb(26, 24, 26)
ACCENTS = [EYE, RED]
WHITE = rgb(244, 244, 240)
SHADE = rgb(222, 224, 226)


def white(c, seed=23.0):
    return mix(WHITE, SHADE, 0.5 * base.tone(c, seed))


def body_colour(c, i, j):
    return white(c, 23.0)


def neck_colour(c, i, j):
    return white(c, 27.0)


def head_colour(c, i, j):
    s, dy = base.head_s_dy(c)
    if 0.22 < s < 0.66 and 0.011 < dy < 0.026 and abs(c[0]) > 0.010:  # the red comb over the eye
        return RED
    if s > 0.50 and -0.006 < dy < 0.008 and abs(c[0]) > 0.008:  # the black lores
        return BLACK
    return white(c, 29.0)


def tail_colour(c, *_):
    zs = [t[0] for t in base.TAIL]
    w = float(np.interp(c[2], zs, [t[2] for t in base.TAIL]))
    if c[2] > 0.115 and abs(c[0]) > 0.35 * w:  # the black outer feathers
        return BLACK
    return white(c, 29.0)


NAMES = dict(
    SCALE=SCALE, VOX_FLOOR=VOX_FLOOR, PLUME=[], BUFF=WHITE, BACK=SHADE, LEGS=rgb(236, 236, 232),
    CLAW=rgb(60, 56, 54), WING_COL=rgb(248, 248, 246), WING_DARK=rgb(226, 228, 230), WING_EDGE=WHITE,
    UNDER=WHITE, BILL=rgb(30, 28, 28), BILL_RIDGE=rgb(60, 58, 58),
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, tail_colour=tail_colour,
)
BONES, WING_FOLD = swapped(base, NAMES, lambda: base._rig(base, base._shape(base)))
FEED = base.FEED


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

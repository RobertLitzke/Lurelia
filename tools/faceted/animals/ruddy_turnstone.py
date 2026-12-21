"""Ruddy turnstone: the snowy plover (snowy_plover.py) at the entry's 1.3, a
stocky shorebird on short orange legs, its back a harlequin of rufous and
black, the head white streaked black, a black bib running up the face to the
bill, and a short wedge of a bill. No sheet: built from the library entry's
notes and colours.

Built through `_form.swapped` (see killdeer.py). At 1.3 it is 0.24 m bill to
tail; a real turnstone is about 0.22 m.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

K = 1.3  # the entry's scale
NAME = "ruddy_turnstone"
TITLE = "Ruddy turnstone"
GAME_CREATURE = "ruddy_turnstone"
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
FEED = base.FEED
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

BLACK = rgb(26, 22, 22)
RUFOUS = rgb(160, 88, 46)
WHITE = base.WHITE
EYE = base.EYE
ACCENTS = [EYE]


def black(c):
    return mix(BLACK, rgb(50, 42, 38), 0.4 * (hash3(c * 13.0) * 0.5 + 0.5))


def harlequin(c):
    """Rufous and black in big patches over the back and folded wing: a black
    stripe along the wing's lower half, rufous above, black blotches by hash."""
    z, y, x = c[2], c[1], abs(c[0])
    low = base.wing_low(z)
    if y < low - 0.004 or (z < -0.040 and y < 0.100):
        return None  # the white underparts
    if z > 0.040 and x < 0.010:
        return mix(WHITE, rgb(220, 216, 206), 0.3)  # the white back stripe and rump
    k = (y - low) / max(0.001, 0.115 - low)
    if k < 0.35 or hash3(np.floor(c * 90.0) + 0.5) > 0.35:
        return black(c)
    return mix(RUFOUS, rgb(130, 70, 38), 0.5 * (hash3(c * 19.0) * 0.5 + 0.5))


HARNESS = base.blob((0.014, 0.101, -0.061), (0.010, 0.0060, 0.016))  # from the bill's base back under the eye


def head_colour(c, i, j):
    """White, the crown finely streaked black."""
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    ry = c[1] - head_at(s)[1]
    if HARNESS(c) < 0:
        return black(c)
    if ry > 0.010 and hash3(c * 211.0) > 0.1:
        return mix(WHITE, BLACK, 0.55 + 0.3 * (hash3(c * 37.0) * 0.5 + 0.5))
    return mix(WHITE, rgb(222, 220, 210), 0.2 * (hash3(c * 29.0) * 0.5 + 0.5))


# the black bib over the breast, and the harness from it up the face to the bill
BIB = base.blob((0.0, 0.083, -0.058), (0.032, 0.019, 0.016), mirror=False)
COLOURS = dict(
    SAND=RUFOUS, SAND_DARK=rgb(120, 66, 36), CROWN=WHITE,
    WING_COV=rgb(128, 74, 44), WING_EDGE=rgb(150, 92, 54), WING_MID=rgb(70, 54, 44),
    PRIMARY=rgb(40, 34, 30), TAIL_COL=rgb(52, 44, 40), LEGS=rgb(226, 122, 48), PATCH=BLACK,
)
SHAPES = dict(
    BODY_MARKS=[(BIB, black)],
    HEAD_MARKS=[],  # the harness is painted by face (head_colour): a cut costs more than this budget has
    HARLEQUIN=harlequin,
    head_colour=head_colour,
    LEG_LEN=0.85,  # short legs
    BODY=[(z, top, bot, w * 1.08) for z, top, bot, w in base.BODY],  # stocky
    BILL_PATH=[(-0.073, 0.1025, 0.0050, 0.0043), (-0.080, 0.1003, 0.0033, 0.0029), (-0.086, 0.0995, 0.0019, 0.0016)],
    BILL_TIP=np.array([0.0, 0.0997, -0.0908]),  # a short wedge, its tip a touch upturned
    BONES=BONES,
    SCALE=SCALE,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

"""Killdeer: the snowy plover (snowy_plover.py) at the entry's 1.35, browner,
with two black bands across a white breast, an orange-red rump and tail, and
longer pale legs. No sheet: built from the library entry's notes and colours.

Built through `_form.swapped`: the plover's part functions look their colours,
marks and shapes up as globals, so this sets them on the plover module for one
call. At 1.35 it is 0.25 m bill to tail, a real killdeer's length.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

K = 1.35  # the entry's scale
NAME = "killdeer"
TITLE = "Killdeer"
GAME_CREATURE = "killdeer"
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
# export.py reads a blend as game metres on the scaled model
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
FEED = base.FEED
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

BLACK = rgb(28, 24, 22)
RUMP = rgb(214, 110, 54)
EYE = base.EYE
ACCENTS = [EYE]


def black(c):
    return mix(BLACK, rgb(52, 44, 40), 0.4 * (hash3(c * 13.0) * 0.5 + 0.5))


def band(y_mid, half, z_back):
    """A black band round the breast's front, tilted up toward the throat,
    stopping at z_back on the sides."""
    n = np.array([0.0, 1.0, -0.35]) / np.hypot(1.0, 0.35)
    o = np.array([0.0, y_mid, -0.060])
    return lambda p: max(abs(float((np.asarray(p, float) - o) @ n)) - half, float(p[2]) - z_back)


def rump(c):
    """The orange-red rump between the folded wings and over the tail's base."""
    z, y = c[2], c[1]
    if z > 0.030 and y > base.wing_low(z) + 0.004 and abs(c[0]) < 0.012:
        return mix(RUMP, rgb(186, 90, 44), 0.4 * (hash3(c * 17.0) * 0.5 + 0.5))
    return None


COLOURS = dict(
    SAND=rgb(132, 104, 72), SAND_DARK=rgb(110, 86, 60), CROWN=rgb(128, 100, 70),
    WING_COV=rgb(124, 98, 68), WING_EDGE=rgb(156, 128, 94), WING_MID=rgb(100, 80, 58),
    PRIMARY=rgb(54, 44, 36), TAIL_COL=RUMP, LEGS=rgb(196, 186, 156), PATCH=BLACK,
)
SHAPES = dict(
    BODY_MARKS=[(band(0.095, 0.0045, -0.034), black), (band(0.074, 0.0042, -0.040), black)],
    HEAD_MARKS=base.HEAD_MARKS,
    HARLEQUIN=rump,
    LEG_LEN=1.3,  # longer legs than the snowy plover's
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

"""Alpine chough: the crow (crow.py) at the entry's 0.7, glossy black, with a
short curved yellow bill and red legs. No sheet: built from the library
entry's notes and colours through `_form.swapped` on the raven module, its
SCALE the raven's x 1.70068 / 2.1 x 0.7 so its voxel size matches.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import crow  # noqa: E402
import raven as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

K = crow.K * 0.7  # the chough's size over the raven's
NAME = "alpine_chough"
TITLE = "Alpine chough"
GAME_CREATURE = "alpine_chough"
SCALE = base.SCALE * K
FLOOR = 11 * 0.0075 * 1.70068 * 0.7 / SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.40 + FLOOR, -0.17]) * SCALE)
REFS = base.REFS
FEED = base.FEED
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
BILL = rgb(236, 206, 60)
LEGS = rgb(210, 56, 44)
ACCENTS = [EYE, BILL, LEGS]

# short, slim and curved down
BILL_PATH = [
    (-0.216, 0.386, 0.012, 0.022),
    (-0.232, 0.384, 0.0095, 0.016),
    (-0.247, 0.378, 0.0072, 0.011),
    (-0.259, 0.369, 0.0048, 0.007),
]
BILL_TIP = np.array([0.0, 0.356, -0.267])

COLOURS = dict(
    NIGHT=rgb(20, 20, 26), INK=rgb(28, 28, 36), BLUE=rgb(50, 58, 92), VIOLET=rgb(58, 48, 84),
    SLATE=rgb(82, 90, 120), FLIGHT=rgb(28, 30, 38), FLIGHT_EDGE=rgb(66, 72, 96), TAIL_COL=rgb(26, 27, 36),
    BILL=BILL, BILL_RIDGE=rgb(250, 228, 104), LEGS=LEGS, CLAW=rgb(40, 24, 22),
    GLOSS=1.1,
)
SHAPES = dict(
    BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP,
    TAIL_WEDGE=0.002, SHAG=0.003,
    BONES=BONES, SCALE=SCALE, FLOOR=FLOOR,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

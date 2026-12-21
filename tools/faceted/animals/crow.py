"""Carrion crow: the raven (raven.py) smaller, flatter black, a slimmer bill and
a square tail. No sheet of its own: the library crow is `like` starling at
1.70068, the raven at 2.1, so it is built through `_form.swapped` at
raven.SCALE x 1.70068 / 2.1 and its voxel size matches.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import raven as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

K = 1.70068 / 2.1  # the crow's entry scale over the raven's, both `like` starling
NAME = "crow"
TITLE = "Crow"
GAME_CREATURE = "crow"
SCALE = base.SCALE * K
FLOOR = 11 * 0.0075 * 1.70068 / SCALE  # the voxel crow's feet, before SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.40 + FLOOR, -0.17]) * SCALE)
REFS = base.REFS
FEED = base.FEED
# export.py reads a blend as game metres on the scaled model
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
ACCENTS = [EYE]

# a slimmer bill, less deep at the base and straighter to the tip
BILL_PATH = [(z, y, w * 0.78, d * 0.80) for z, y, w, d in base.BILL_PATH]
BILL_TIP = base.BILL_TIP + np.array([0.0, 0.004, 0.004])

COLOURS = dict(
    NIGHT=rgb(22, 22, 28), INK=rgb(30, 30, 36), BLUE=rgb(44, 46, 62), VIOLET=rgb(48, 44, 58),
    SLATE=rgb(66, 68, 80), FLIGHT=rgb(30, 30, 36), FLIGHT_EDGE=rgb(60, 62, 72), TAIL_COL=rgb(28, 28, 34),
    GLOSS=0.8,
)
SHAPES = dict(
    BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP,
    TAIL_WEDGE=0.002,  # square-ended
    SHAG=0.004,  # no raven's hackles
    BONES=BONES, SCALE=SCALE, FLOOR=FLOOR,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

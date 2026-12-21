"""Pale starling: the starling (starling.py) recoloured through `_form.swapped`
for the library's `pale_starling`, a leucistic starling: pale fawn and cream
where the others are black, the spangles a shade darker fawn, the flight
feathers a little greyer, its bill and legs still dark. Same size as the
starling (the entry has no scale)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import starling as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "pale_starling"
TITLE = "Pale starling (leucistic)"
GAME_CREATURE = "pale_starling"
K = 1.0
SCALE = base.SCALE * K
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES, RANGES, TAGS, JOINTS = base.BONES, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])
EYE = base.EYE
ACCENTS = [EYE]


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


NAMES = dict(
    NIGHT=rgb(226, 214, 190), PURPLE=rgb(214, 200, 176), GREEN=rgb(232, 222, 200), TEAL=rgb(220, 208, 184),
    BRONZE=rgb(204, 186, 156), SPOT=rgb(176, 156, 124), LORE=rgb(190, 172, 146),
    WING_BROWN=rgb(200, 186, 160), WING_DARK=rgb(180, 166, 142), EDGE=rgb(228, 216, 194),
    UNDERWING=rgb(214, 204, 186), TAIL_COL=rgb(196, 182, 156), BILL=rgb(60, 48, 38), BILL_BASE=rgb(50, 40, 32),
    LEGS=rgb(70, 56, 44), CLAW=rgb(40, 32, 26), IRIS=rgb(50, 34, 26),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

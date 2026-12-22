"""A town's cock: the hen (town_hen.py) with a tall comb, a golden hackle, a dark
green-black breast and a high sickle tail."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import town_hen as form  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

base = form.base
NAME = "town_cock"
TITLE = "Cock"
GAME_CREATURE = "town_cock"
K = 2.3
SCALE = base.SCALE * K
VOX_FLOOR = base.VOX_FLOOR * K
RANGES, TAGS, JOINTS, CARRY, FEED = form.RANGES, form.TAGS, form.JOINTS, form.CARRY, form.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at, EYE, ACCENTS = form.EYE_S, form.EYE_UP, form.HEAD_BACK, form.HEAD_NOSE, form.head_at, form.EYE, form.ACCENTS
HEAD_FOCUS = tuple(v * K / form.K for v in form.HEAD_FOCUS)
INK, SHEEN = rgb(34, 40, 40), rgb(42, 74, 66)
TAIL = [
    (0.072, 0.200, 0.030, 0.036),
    (0.104, 0.262, 0.030, 0.052),
    (0.142, 0.326, 0.028, 0.058),
    (0.186, 0.360, 0.022, 0.050),
    (0.232, 0.336, 0.009, 0.020),
]
COMB = [(z, y, h * 1.65) for z, y, h in form.COMB]


def body_colour(c, i, j):
    if c[1] > 0.20 and c[2] > -0.05:
        return form.feather(c, 23.0, rgb(178, 74, 36), rgb(128, 48, 30))
    return mix(INK, SHEEN, base.tone(c, 23.0))


NAMES = dict(form.NAMES, SCALE=SCALE, VOX_FLOOR=VOX_FLOOR, TAIL=TAIL, PLUME=COMB, body_colour=body_colour, BUFF=rgb(222, 160, 62), CHESTNUT=rgb(190, 104, 40),
             TAIL_COL=SHEEN, GREY_DARK=INK, WING_COL=rgb(150, 64, 36), WING_DARK=INK, WING_EDGE=rgb(196, 110, 48), BACK=INK)
WAT = [(y - 0.004, w * 1.3) for y, w in form.WATTLE]
BONES, WING_FOLD = swapped(base, NAMES, lambda: base._rig(base, base._shape(base)))


def build(*a, **k):
    return swapped(form, dict(WATTLE=WAT), swapped, base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(form, dict(WATTLE=WAT), swapped, base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

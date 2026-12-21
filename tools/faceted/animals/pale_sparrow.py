"""Pale sparrow: the sparrow (sparrow.py, the spotted towhee) recoloured through
`_form.swapped` for the library's `pale_sparrow`, a leucistic sparrow: cream-white
with a buff wash on the head and wings, the towhee's pattern kept as faint
buff tones (hood, flanks, wing spots), a horn bill, pale pink-buff legs and a
dark eye. Same size as the sparrow (the entry has no scale)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "pale_sparrow"
TITLE = "Pale sparrow (leucistic)"
GAME_CREATURE = "pale_sparrow"
K = 1.0
SCALE = base.SCALE * K
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES, CARRY, RANGES, TAGS, JOINTS = base.BONES, base.CARRY, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])
EYE = base.EYE
IRIS = rgb(60, 40, 34)
ACCENTS = [EYE, IRIS]
HOOD_A = rgb(226, 206, 176)  # the buff wash where the towhee is black
HOOD_B = rgb(214, 196, 168)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def hood(c, seed=23.0, bright=0.0):
    h = hash3(np.asarray(c) * seed) * 0.5 + 0.5
    return mix(HOOD_A, HOOD_B, h) if not bright else mix(HOOD_A, rgb(236, 222, 200), bright + 0.3 * h)


NAMES = dict(
    hood=hood, INK=rgb(200, 182, 156), SLATE=rgb(228, 216, 194), RUFOUS=rgb(232, 214, 186),
    RUF_LIGHT=rgb(242, 232, 214), RUF_DARK=rgb(214, 192, 160), WHITE=rgb(244, 240, 230),
    WHITE_SHADE=rgb(226, 220, 208), BUFF=rgb(230, 214, 188), WING_EDGE=rgb(206, 186, 156),
    SPOT=rgb(248, 246, 240), UNDERWING=rgb(224, 214, 196), TAIL_COL=rgb(220, 204, 180),
    BILL=rgb(150, 120, 96), BILL_RIDGE=rgb(184, 158, 130), LEGS=rgb(220, 196, 170), CLAW=rgb(150, 126, 106),
    IRIS=IRIS,
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

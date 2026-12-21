"""Wildebeest calf: wildebeest.py through `_form.swapped`, with no sheet.

library/creatures/wildebeest_juvenile.json is the cow's body without her horns,
drawn at a juvenile's 0.62, so the calf is built at the cow's size. A calf is
tawny, its face darker brown, with no horns or nubs, no bands on the neck, a
short dark brush of a mane and no beard yet, and larger eyes.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import wildebeest as base  # noqa: E402
import wildebeest_female as cow  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "wildebeest_juvenile"
TITLE = "Wildebeest calf"
GAME_CREATURE = "wildebeest_juvenile"
SCALE = cow.SCALE
REFS = {}
BONES = cow.BONES
FEED = dict(base.FEED)
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at
HEAD_FOCUS = tuple(base.head_at(0.3) * SCALE)

COLOURS = dict(
    COAT=rgb(180, 142, 100),
    COAT_TOP=rgb(190, 152, 108),
    COAT_LOW=rgb(162, 126, 88),
    FACE=rgb(104, 76, 56),
    MUZZLE=rgb(78, 58, 44),
    NOSE=rgb(34, 26, 22),
    MANE=rgb(86, 62, 44),
    MANE_DARK=rgb(66, 48, 34),
    LEG=rgb(168, 132, 94),
    HOOF=rgb(54, 44, 36),
    EAR=rgb(170, 134, 96),
    EAR_IN=rgb(118, 90, 66),
    TAIL=rgb(80, 58, 42),
)
ACCENTS = [COLOURS["NOSE"], base.EYE, COLOURS["HOOF"]]


def no_beard(m, level):
    pass


FORM = dict(
    COLOURS,
    SCALE=SCALE,
    HORNS=False,
    BANDS=False,
    EYE_K=1.3,
    beard=no_beard,
    MANE_ROWS=[(z, h * 0.55, t) for z, h, t in base.MANE_ROWS],
)


def build(level=0, head_turn=15.0, rest=False):
    return swapped(base, FORM, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

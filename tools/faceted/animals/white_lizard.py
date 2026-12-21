"""Bleached earless lizard: the lizard (lizard.py) through `_form.swapped`, no sheet of its own.

library/creatures/white_lizard.json is `like: lizard` with no scale of its
own: the dunes' lizard, gone nearly as white as the gypsum, with faint blue
on its flanks. So this is a recolour from the entry's colours at the
lizard's size, the markings faint (`MARKS` 0.35) and the flanks' turquoise
patches a pale blue-grey.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import lizard as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "white_lizard"
TITLE = "Bleached earless lizard"
GAME_CREATURE = "white_lizard"
SCALE = base.SCALE * 1.0  # like the lizard, no scale of its own
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) / base.SCALE * SCALE)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = base.FEED

# library/creatures/white_lizard.json: rabbit, dark, rabbit_light
WHITE = rgb(214, 208, 194)
LIGHT = rgb(236, 232, 222)
DARK = rgb(120, 128, 140)
COLOURS = dict(
    COAT=WHITE,
    TURQ=rgb(196, 208, 218),  # the faint blue on the flanks
    TAN=mix(WHITE, LIGHT, 0.4),
    DARK=DARK,
    COLLAR=DARK,
    BELLY=LIGHT,
    THROAT=LIGHT,
    HEAD_TOP=mix(WHITE, rgb(200, 190, 170), 0.4),
    LIP=LIGHT,
    LEG=mix(WHITE, DARK, 0.08),
    FOOT=mix(WHITE, rgb(190, 176, 150), 0.6),
    TAIL_LIGHT=WHITE,
    TAIL_BAND=DARK,
    SPINE=LIGHT,
    TYMP=mix(WHITE, DARK, 0.4),
    LID=LIGHT,
    EYE=base.EYE,
)
ACCENTS = [COLOURS["EYE"]]

SWAP = dict(SCALE=SCALE, MARKS=0.35, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """lizard.build in this module's paint, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


def head_at(s):
    return base.head_at(s)


EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

"""Alpine salamander: the lizard (lizard.py) through `_form.swapped`, no sheet of its own.

library/creatures/alpine_salamander.json is `like: lizard` at `scale` 0.8:
glossy jet black. A salamander has no spines and a smooth, rounded head, so
this turns off the lizard's spines (32 triangles fewer, 614 near against
the voxel 654 and the user's floor of 609) and rounds the head's brow corner
(`SMOOTH_HEAD`). The gloss is a few faces a shade lighter, where the lizard
has its turquoise patches. No markings.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import lizard as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "alpine_salamander"
TITLE = "Alpine salamander"
GAME_CREATURE = "alpine_salamander"
SCALE = base.SCALE * 0.8  # the entry's scale over the lizard's
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) / base.SCALE * SCALE)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = base.FEED

# library/creatures/alpine_salamander.json: rabbit, rabbit_light, dark
BLACK = rgb(18, 18, 20)
LIGHT = rgb(30, 30, 34)
DARK = rgb(10, 10, 12)
GLOSS = rgb(44, 44, 50)  # the sheen on a wet black skin
COLOURS = dict(
    COAT=BLACK,
    TURQ=GLOSS,
    TAN=LIGHT,
    DARK=DARK,
    COLLAR=BLACK,
    BELLY=LIGHT,
    THROAT=LIGHT,
    HEAD_TOP=LIGHT,
    LIP=BLACK,
    LEG=BLACK,
    FOOT=LIGHT,
    TAIL_LIGHT=BLACK,
    TAIL_BAND=BLACK,
    SPINE=BLACK,
    TYMP=BLACK,
    LID=LIGHT,
    EYE=rgb(4, 4, 4),
)
ACCENTS = [COLOURS["EYE"]]

SWAP = dict(SCALE=SCALE, SPINES=False, SMOOTH_HEAD=1.0, MARKS=0.0, COLLAR_ON=False, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """lizard.build in black, smooth and without spines at this size, put back afterwards."""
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

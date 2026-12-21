"""Bullfrog: the green frog (frog.py) through `_form.swapped`, at 1.9 of it, as
library/creatures/bullfrog.json is `like: frog` at `scale` 1.9.

The same mesh and rig. The entry's colours: coat 74,104,52, belly 214,206,170
and mark 52,74,40, so olive-dark with faint mottling; no dorsolateral ridge
(a bullfrog has none, its fold curls round the tympanum instead) and a
tympanum 1.6 times the frog's, as big as the eye.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import frog as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "bullfrog"
TITLE = "Bullfrog"
GAME_CREATURE = "bullfrog"
K = 1.9
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
# blends are game metres on the scaled model, so they scale with the form
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

COLOURS = dict(
    COAT=rgb(80, 106, 50),
    COAT_LIGHT=rgb(104, 124, 58),
    COAT_DARK=rgb(64, 86, 42),
    BLOTCH=rgb(52, 70, 38),
    BELLY=rgb(214, 206, 170),
    THROAT=rgb(222, 214, 180),
    LIP=rgb(150, 160, 84),
    LEG=rgb(86, 110, 52),
    TOE=rgb(120, 126, 72),
)
SHAPE = dict(RIDGE_ON=0.0, TYMP_R=base.TYMP_R * 1.6)
ACCENTS = base.ACCENTS


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(COLOURS, SCALE=SCALE, BONES=BONES, **SHAPE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

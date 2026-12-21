"""Desert toad: the common toad (toad.py) recoloured, at 1.1 of it, as
library/creatures/desert_toad.json is `like: toad` at `scale` 1.1.

Sand under dark blotches (coat 178,150,108, belly 226,214,186, mark 110,88,60):
the toad's warts and the frog's blotches take the mark's colour, a shade darker
so they read on the sand.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import frog as base  # noqa: E402
import toad  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "desert_toad"
TITLE = "Desert toad"
GAME_CREATURE = "desert_toad"
K = toad.K * 1.1
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

COLOURS = dict(
    COAT=rgb(178, 150, 108),
    COAT_LIGHT=rgb(192, 166, 124),
    COAT_DARK=rgb(162, 134, 94),
    BLOTCH=rgb(96, 76, 52),
    BELLY=rgb(226, 214, 186),
    THROAT=rgb(232, 222, 196),
    LIP=rgb(204, 184, 144),
    LEG=rgb(176, 148, 106),
    TOE=rgb(200, 180, 140),
    IRIS=rgb(196, 124, 46),
    LID=rgb(62, 46, 30),
)
ACCENTS = [COLOURS["IRIS"], base.PUPIL, COLOURS["LID"], base.TYMP]


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(toad.TABLES, **COLOURS, SCALE=SCALE, BONES=BONES), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

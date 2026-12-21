"""Giant dragonfly of the Grimwold: the blue darner (dragonfly.py) in bronze-green, at
the entry's 3.2 (a wingspan like a gull's, 0.64 m).

library/creatures/giant_dragonfly.json is the dragonfly at scale 3.2 with body
(92,120,52), thorax (120,100,46), eye (60,90,40), wing (214,222,206) and dark
(40,46,30). Same mesh and tables, recoloured.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import dragonfly as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402,F401
from kit import rgb  # noqa: E402

NAME = "giant_dragonfly"
TITLE = "Giant dragonfly"
GAME_CREATURE = "giant_dragonfly"
K = 3.2
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

COLOURS = dict(
    BODY_COL=rgb(92, 120, 52),
    THORAX=rgb(120, 100, 46),
    EYE=rgb(60, 90, 40),
    WING=rgb(214, 222, 206),
    WING_UNDER=rgb(194, 202, 186),
    DARK=rgb(40, 46, 30),
)
ACCENTS = []


def build(level=0, head_turn=0.0, rest=False):
    """dragonfly.build with this module's colours and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

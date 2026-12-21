"""Red meadowhawk: the blue darner (dragonfly.py) smaller and bright red, at the
entry's 0.75.

library/creatures/meadowhawk.json is the dragonfly at scale 0.75 with body
(200,50,40), thorax (150,70,50) and eye (150,60,50); wings and dark bands are the
darner's. Same mesh and tables, recoloured.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import dragonfly as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402,F401
from kit import rgb  # noqa: E402

NAME = "meadowhawk"
TITLE = "Red meadowhawk"
GAME_CREATURE = "meadowhawk"
K = 0.75
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

COLOURS = dict(
    BODY_COL=rgb(200, 50, 40),
    THORAX=rgb(150, 70, 50),
    EYE=rgb(150, 60, 50),
)
ACCENTS = []


def build(level=0, head_turn=0.0, rest=False):
    """dragonfly.build with this module's colours and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

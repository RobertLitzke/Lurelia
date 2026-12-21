"""Glass dragonfly of the faerie wood: the blue darner (dragonfly.py) with a glowing
violet body and pale glassy wings, at the entry's 1.2.

library/creatures/glass_dragonfly.json is the dragonfly at scale 1.2 with body
and thorax (170,120,255) glowing 1.8 and wing (210,220,255); eyes and dark bands
are the darner's and don't glow. The game has no see-through faces on a mesh,
so the wings read as glass by colour alone: the entry's pale blue-white on top
and a cooler, lighter lilac under, with no dark at the edges.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import dragonfly as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402,F401
from kit import rgb  # noqa: E402

NAME = "glass_dragonfly"
TITLE = "Glass dragonfly"
GAME_CREATURE = "glass_dragonfly"
K = 1.2
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

COLOURS = dict(
    BODY_COL=rgb(170, 120, 255),
    THORAX=rgb(170, 120, 255),
    WING=rgb(210, 220, 255),
    WING_UNDER=rgb(222, 226, 250),
)
ACCENTS = []
glow = nearest_glow(dict(BODY=(170 / 255, 120 / 255, 1.0), EYE=base.EYE, DARK=base.DARK,
                         WING=(210 / 255, 220 / 255, 1.0), UNDER=(222 / 255, 226 / 255, 250 / 255)),
                    {"BODY": 1.8})


def build(level=0, head_turn=0.0, rest=False):
    """dragonfly.build with this module's colours and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

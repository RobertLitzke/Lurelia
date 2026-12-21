"""Glow bee of the faerie wood: the honeybee (bee.py) in glowing gold, at the
entry's 1.3.

library/creatures/glow_bee.json is the bee at scale 1.3 with bee and fuzz both
(255,214,120) glowing 1.6; its dark bands, head, legs and wings keep the bee's
colours and don't glow. Same mesh and tables; `glow` gives every palette colour
the glow of the nearest named one (`_form.nearest_glow`).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bee as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "glow_bee"
TITLE = "Glow bee"
GAME_CREATURE = "glow_bee"
K = 1.3
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

GLOW_GOLD = rgb(255, 214, 120)
COLOURS = dict(GOLD=GLOW_GOLD, FUZZ=GLOW_GOLD)
ACCENTS = [base.EYE]
glow = nearest_glow(dict(GOLD=GLOW_GOLD, DARK=base.DARK, WING=base.WING, VEIN=base.VEIN, EYE=base.EYE),
                    {"GOLD": 1.6})


def build(level=0, head_turn=0.0, rest=False):
    """bee.build with this module's colours and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

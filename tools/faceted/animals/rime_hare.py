"""Rime hare: the mountain hare (mountain_hare.py) in the Gil's frost blue.

library/creatures/rime_hare.json is the mountain hare with rabbit 196,212,232,
rabbit_light 222,234,250 and white 234,242,255. Its ear tips keep a dark,
here a deep frost blue. The entry gives no glow.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mountain_hare as form  # noqa: E402
import rabbit as base  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "rime_hare"
TITLE = "Rime hare"
GAME_CREATURE = "rime_hare"
SCALE = form.SCALE
HEAD_FOCUS = form.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(196, 212, 232),
    COAT_TOP=rgb(184, 202, 226),
    COAT_DARK=rgb(164, 184, 214),
    CREAM=rgb(222, 234, 250),
    BELLY=rgb(216, 230, 250),
    FACE=rgb(192, 208, 230),
    CHEEK=rgb(212, 226, 246),
    EAR_IN=rgb(200, 202, 228),
    EAR_RIM=rgb(48, 64, 98),
    PAW=rgb(222, 234, 250),
    PUFF=rgb(234, 242, 255),
    NOSE=rgb(150, 140, 168),
    MOUTH=rgb(96, 96, 120),
)
ACCENTS = [base.LID, base.EYE, COLOURS["NOSE"], COLOURS["MOUTH"], COLOURS["EAR_RIM"]]


def build(level=0, head_turn=22.0, rest=False):
    return form.build(level, head_turn, rest, colours=COLOURS, scale=SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Rime fox: the arctic fox (arctic_fox.py) in the Gil's frost colours.

library/creatures/rime_fox.json is the arctic fox (so the red fox at 0.85)
with fox 188,206,226, white 226,238,252 and dark 70,92,126: blue-grey and
white with frost in the brush. The dark blue goes where the red fox is black
(socks, ear backs, the line from the eye). The entry gives no glow.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import arctic_fox as form  # noqa: E402
import fox as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "rime_fox"
TITLE = "Rime fox"
GAME_CREATURE = "rime_fox"
SCALE = form.SCALE
HEAD_FOCUS = form.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

DARK = rgb(70, 92, 126)
COLOURS = dict(
    COAT=rgb(188, 206, 226),
    COAT_TOP=rgb(176, 196, 220),
    SHADE=rgb(152, 172, 202),
    CREAM=rgb(226, 238, 252),
    THROAT=rgb(212, 226, 244),
    FACE=rgb(184, 202, 224),
    MUZZLE=rgb(208, 222, 240),
    EYE_LINE=DARK,
    EAR_BACK=DARK,
    EAR_IN=rgb(120, 140, 172),
    SOCK=DARK,
    PAW=rgb(84, 106, 140),
    TAIL_DARK=rgb(226, 238, 252),  # the brush frosted white along its top
    NOSE=rgb(30, 36, 50),
    LID=rgb(30, 36, 50),
)
ACCENTS = [COLOURS["NOSE"], base.EYE, DARK]


def build(level=0, head_turn=22.0, rest=False):
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

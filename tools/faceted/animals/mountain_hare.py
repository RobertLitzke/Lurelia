"""Mountain hare in its white coat: the rabbit (rabbit.py) recoloured, at 1.2 of it.

library/creatures/mountain_hare.json is the rabbit at 1.2 with rabbit
226,230,236, rabbit_light 242,244,248 and white 244,246,250: blue-white with
dark ear tips (its notes). The rabbit's ear rim colour is the tip here.
rime_hare.py takes this module's size.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import rabbit as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "mountain_hare"
TITLE = "Mountain hare"
GAME_CREATURE = "mountain_hare"
K = 1.2
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(226, 230, 236),
    COAT_TOP=rgb(216, 222, 232),
    COAT_DARK=rgb(196, 204, 216),
    CREAM=rgb(242, 244, 248),
    BELLY=rgb(238, 240, 246),
    FACE=rgb(222, 226, 234),
    CHEEK=rgb(234, 238, 244),
    EAR_IN=rgb(216, 196, 202),
    EAR_RIM=rgb(36, 28, 24),      # the dark ear tips
    PAW=rgb(236, 238, 244),
    PUFF=rgb(246, 248, 252),
    NOSE=rgb(176, 136, 136),
    MOUTH=rgb(120, 100, 100),
)
# solid dark over the ear's last fifth, all round (the rabbit fades its back halfway to its rim colour)
TIPS = dict(EAR_TIP_FROM=0.80)
ACCENTS = [base.LID, base.EYE, COLOURS["NOSE"], COLOURS["MOUTH"], COLOURS["EAR_RIM"]]


def build(level=0, head_turn=22.0, rest=False, colours=COLOURS, scale=SCALE, tips=None):
    """rabbit.build with these colours and this size, put back afterwards."""
    return swapped(base, dict(colours, SCALE=scale, **(TIPS if tips is None else tips)), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

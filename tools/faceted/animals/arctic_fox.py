"""Arctic fox in its winter coat: the red fox (fox.py) recoloured, at 0.85 of it.

The same mesh, rig and tables. library/creatures/arctic_fox.json is the fox at
0.85 with every coat colour near white (fox 238,238,234; white 250,250,248) and
dark 44,40,38. Its notes say white to the tail tip, so the fox's black socks
and ear backs go white here too; only the nose, lids and eyes stay dark.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import fox as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "arctic_fox"
TITLE = "Arctic fox"
GAME_CREATURE = "arctic_fox"
K = 0.85
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(236, 236, 232),
    COAT_TOP=rgb(242, 242, 238),
    SHADE=rgb(214, 214, 210),     # the cool shade low on the flanks
    CREAM=rgb(250, 250, 248),
    THROAT=rgb(240, 240, 236),
    FACE=rgb(234, 234, 230),
    MUZZLE=rgb(244, 244, 240),
    EYE_LINE=rgb(196, 194, 190),  # a faint grey line to the muzzle
    EAR_BACK=rgb(222, 220, 216),
    EAR_IN=rgb(204, 196, 192),
    SOCK=rgb(226, 226, 222),
    PAW=rgb(212, 210, 206),
    TAIL_DARK=rgb(226, 226, 222),
    NOSE=rgb(44, 40, 38),
    LID=rgb(44, 40, 38),
)
ACCENTS = [COLOURS["NOSE"], base.EYE]


def build(level=0, head_turn=22.0, rest=False):
    """fox.build with this module's colours and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

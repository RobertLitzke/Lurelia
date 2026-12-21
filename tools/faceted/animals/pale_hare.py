"""Pale hare: the rabbit (rabbit.py) bleached like the bloom's trees, at 8/7 of it.

library/creatures/pale_hare.json is the rabbit at 1.14286 with rabbit
214,206,226 (a pale lilac grey) and rabbit_light 240,236,228. Its other
colours are the rabbit's, which would leave a brown nose and mouth on a
bleached face; here they are lilac-pink and ash.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mountain_hare as form  # noqa: E402
import rabbit as base  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "pale_hare"
TITLE = "Pale hare"
GAME_CREATURE = "pale_hare"
K = 1.14286
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(214, 206, 226),
    COAT_TOP=rgb(204, 196, 218),
    COAT_DARK=rgb(184, 176, 202),
    CREAM=rgb(240, 236, 228),
    BELLY=rgb(236, 232, 226),
    FACE=rgb(210, 202, 222),
    CHEEK=rgb(226, 220, 232),
    EAR_IN=rgb(222, 186, 196),
    EAR_RIM=rgb(186, 176, 204),
    PAW=rgb(230, 224, 232),
    PUFF=rgb(246, 242, 236),
    NOSE=rgb(196, 150, 166),
    MOUTH=rgb(140, 120, 136),
)
ACCENTS = [base.LID, base.EYE, COLOURS["NOSE"], COLOURS["MOUTH"]]


def build(level=0, head_turn=22.0, rest=False):
    return form.build(level, head_turn, rest, colours=COLOURS, scale=SCALE, tips={})  # no dark tips


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

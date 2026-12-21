"""White raven: the raven (raven.py) leucistic, with no sheet of its own.

library/creatures/white_raven.json is `like: raven` with no scale, in white
body (238,236,230), head (240,238,232), wing (232,230,224) and tail
(236,234,228), with a pinkish bill and legs (214,182,170). Leucistic, not
albino, so the eyes stay dark. The same mesh, wings, folded twins, rig and
flight numbers as the raven, through `_form.swapped`: the raven's gloss
palette (night, ink, blue, violet, slate by hash) becomes faint creams and
cool greys, so the coat still breaks into facets, and a pink-grey lid rings
the dark eye so it reads on the white head.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import raven as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "white_raven"
TITLE = "White raven"
GAME_CREATURE = "white_raven"
SCALE = base.SCALE
FLOOR = base.FLOOR
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
FEED = base.FEED
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE

COLOURS = dict(
    NIGHT=rgb(224, 222, 216),       # the facets the raven paints near black: a soft shade
    INK=rgb(238, 236, 230),         # the entry's body
    BLUE=rgb(226, 228, 230),        # the sheen's facets: a cool grey
    VIOLET=rgb(232, 228, 226),
    SLATE=rgb(248, 247, 242),       # the lit facets
    FLIGHT=rgb(232, 230, 224),      # the entry's wing
    FLIGHT_EDGE=rgb(246, 245, 240),
    UNDERWING=rgb(220, 218, 212),
    TAIL_COL=rgb(236, 234, 228),    # the entry's tail
    BILL=rgb(214, 182, 170),        # the entry's beak
    BILL_RIDGE=rgb(226, 198, 186),
    LEGS=rgb(214, 182, 170),        # the entry's legs
    CLAW=rgb(178, 150, 140),
    LID=rgb(150, 120, 116),
)
ACCENTS = [EYE, COLOURS["LID"], COLOURS["BILL"]]
NAMES = dict(COLOURS)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

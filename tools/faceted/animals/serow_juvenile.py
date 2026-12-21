"""Serow (kid), traced from refs/serow_juvenile_sheet.jpg (the user's four-view sheet).

The serow's juvenile form (library serow_juvenile, `like` serow_female with
no `scale`), so its game model is the female's size and the game draws it at
0.62 of that. Its sheet is drawn at the adults' pixel scale and place, and
its side outline matches the male's within a few pixels everywhere but the
horns and ears (IoU 0.92 between the two masks), so the kid is the female's
build (serow_female.py over serow.py) at her SCALE, with what differs: horn
nubs in place of horns, bigger ears standing higher and wider (front panel
tips at +-0.28), bigger and rounder eyes, and a paler ruff.

Its side mask is the male's two-part cut, with the gap between the hind legs
cut again at a higher threshold (refs/serow_juvenile_side_mask.png).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import serow as base  # noqa: E402
import serow_female as doe  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "serow_juvenile"
TITLE = "Serow (kid)"
GAME_CREATURE = "serow_juvenile"
SCALE = doe.SCALE  # no `scale` on the library form: the female's model, drawn at 0.62 in game
HEAD_FOCUS = doe.HEAD_FOCUS
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(base.REFS["side"], image="refs/serow_juvenile_sheet.jpg",
                 mask="refs/serow_juvenile_side_mask.png"),
    "top": dict(base.REFS["top"], image="refs/serow_juvenile_sheet.jpg",
                mask="refs/serow_juvenile_top_mask.png"),
}

EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(
    RUFF=rgb(204, 190, 164),
    BROW=rgb(118, 98, 84),
    HORN=rgb(62, 54, 48),
    HORN_RIDGE=rgb(56, 48, 42),
    HORN_TIP=rgb(48, 42, 38),
)

# horn nubs: short dark cones off the forehead, tips at y 1.12 (side and front panels)
HORN_PATH = [
    (0.030, 0.99, -0.745, 0.024),
    (0.038, 1.05, -0.740, 0.026),
    (0.046, 1.095, -0.728, 0.018),
    (0.052, 1.118, -0.714, 0.005),
]
EAR_BASE = np.array([0.058, 1.005, -0.64])
EAR_TIP = np.array([0.27, 1.14, -0.52])
EAR_W = 1.7
EYE_SIZE = (0.031, 0.025)  # bigger, rounder eyes than the adults'

BONES = doe.BONES
FEED = dict(doe.FEED)

# its top panel is as wide as the male's: his widths, her heights
BODY = doe.body_rows(0.97)
FORE = doe.legs_in(base.FORE, 0.99)
HIND = doe.legs_in(base.HIND, 0.99)

SWAP = dict(doe.SWAP, BODY=BODY, FORE=FORE, HIND=HIND, HORN_PATH=HORN_PATH, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP, EAR_W=EAR_W, EYE_SIZE=EYE_SIZE,
            **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=18.0, rest=False):
    V, T, C = swapped(base, SWAP, base.build, level, head_turn=head_turn, rest=rest, scale=SCALE)
    RANGES.clear()
    RANGES.update(base.RANGES)
    TAGS[:] = base.TAGS
    JOINTS.clear()
    JOINTS.update(base.JOINTS)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

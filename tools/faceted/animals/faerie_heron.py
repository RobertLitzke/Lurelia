"""Faerie heron: the grey heron (heron.py) in the faerie wood's colours.

The same mesh, rig, folded twins and tables, recoloured to the library
entry's (library/creatures/faerie_heron.json): pale lavender-white where the
heron is grey, violet-grey where it is black (the eye stripe, the bend of the
wing, the legs), and a crest that trails further back and glows pale violet,
as does the tail, where the voxel faerie heron carries its two glowing
plumes. The voxel entry is the heron at its own size, so this one is too.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import heron as base  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "faerie_heron"
TITLE = "Faerie heron"
GAME_CREATURE = "faerie_heron"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD

GLOW = rgb(170, 120, 255)  # the entry's `glow`, at 1.8
VIOLET = rgb(110, 100, 140)  # its `dark`

# the heron's names, recoloured (entry colours: heron 230,226,236; white
# 240,236,228; dark 110,100,140; glow 170,120,255)
COLOURS = dict(
    WHITE=rgb(242, 238, 244),
    WHITE_SHADE=rgb(222, 216, 232),
    NECK=rgb(234, 228, 240),
    NECK_SHADE=rgb(212, 204, 226),
    STREAK=rgb(150, 138, 184),     # the throat's dashes, soft lilac
    BLACK=VIOLET,                  # eye stripe, the wing's bend, the flank stripe
    BACK=rgb(236, 232, 242),
    WING_GREY=rgb(230, 226, 236),
    WING_DARK=rgb(206, 198, 222),
    PRIMARY=rgb(176, 164, 206),    # the flight feathers a shade of violet
    UNDERWING=rgb(220, 214, 232),
    BELLY=rgb(238, 234, 242),
    TIBIA=rgb(150, 138, 170),
    TARSUS=VIOLET,
    CLAW=rgb(52, 46, 66),
    CREST_COL=GLOW,
    TAIL_COL=GLOW,
    # the crest trails a plume twice the heron's length down the nape
    CREST=[(-0.165, 0.930, 0.008, 0.011), (-0.110, 0.902, 0.007, 0.009), (-0.055, 0.872, 0.006, 0.007),
           (0.000, 0.846, 0.005, 0.005)],
    CREST_TIP=(0.050, 0.826),
)
ACCENTS = [base.EYE, base.LID, COLOURS["CLAW"], COLOURS["STREAK"], GLOW]


def glow(c):
    """The entry's 1.8 on the plumes' violet, nothing elsewhere."""
    return 1.8 if np.abs(np.asarray(c) - GLOW).max() < 0.03 else 0.0


def _swapped(fn, *a, **k):
    keep = {n: getattr(base, n) for n in COLOURS}
    try:
        for n, v in COLOURS.items():
            setattr(base, n, v)
        return fn(*a, **k)
    finally:
        for n, v in keep.items():
            setattr(base, n, v)


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    """heron.build with this module's colours, put back afterwards so the
    heron in the same process keeps its own."""
    return _swapped(base.build, level, head_turn, rest, wings)


def build_folded(level=0):
    return _swapped(base.build_folded, level)


def pose_wings(V, how, fold=None):
    return base.pose_wings(V, how, fold)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

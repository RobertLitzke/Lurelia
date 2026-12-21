"""Ewe: the sheep (sheep.py) at 0.92, as the voxel `sheep_female` is the sheep at 0.92.

The sheet's sheep is polled, and so are both voxel forms, so the ewe is the
same mesh. The sheep's `forms` draw its females and lambs with this entry.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sheep as base  # noqa: E402

NAME = "sheep_female"
TITLE = "Ewe"
GAME_CREATURE = "sheep_female"
SCALE = base.SCALE * 0.92
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * 0.92)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
ACCENTS = base.ACCENTS
FEED = base.FEED


def build(level=0, head_turn=18.0, shape=None, rest=False):
    return base.build(level, head_turn, shape, rest, scale=SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Pronghorn fawn: the doe's model (pronghorn_female.py), as the user asked.

The game draws a juvenile at 0.62 of its model (docs/CREATURES.md, the
ages table), so this is the doe at her own size, as the elk calf was
traced at the cow's. It keeps her horn nubs and eyes.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import pronghorn_female as base  # noqa: E402

NAME = "pronghorn_juvenile"
TITLE = "Pronghorn fawn"
GAME_CREATURE = "pronghorn_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS


def build(level=0, head_turn=0.0, antlers=True, shape=None, rest=False):
    return base.build(level, head_turn, antlers, shape, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Spectacled bear: the black bear (bear.py) as the Andean bear.

The same mesh, rig and tables, in the library entry's colours: a shaggy
black coat, a cream muzzle, cream arcs round the eyes running down the
cheeks and throat to a bib on the chest (bear.py paints them when `SPECS`
is set). The voxel spectacled bear is the bear at 0.02886 m a voxel where
the bear is at 0.0333, so this one is built that much smaller.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bear as base  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "spectacled_bear"
TITLE = "Spectacled bear"
GAME_CREATURE = "spectacled_bear"
SIZE = 0.02886 / 0.0333
SCALE = base.SCALE * SIZE
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * SIZE)
REFS = base.REFS
BONES = base.BONES
FEED = base.FEED
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# library/creatures/spectacled_bear.json: bear 30,24,22; dark 24,20,18;
# muzzle 222,198,150; cream 226,204,160
COLOURS = dict(
    COAT=rgb(48, 39, 35),
    COAT_LIGHT=rgb(80, 66, 58),
    HUMP=rgb(34, 27, 24),
    DARK=rgb(26, 21, 19),
    BELLY=rgb(30, 24, 22),
    FACE=rgb(50, 40, 36),
    MUZZLE=rgb(222, 198, 150),
    SPECS=rgb(226, 204, 160),
)
ACCENTS = base.ACCENTS


def build(level=0, head_turn=20.0, rest=False):
    """bear.build with this module's colours and size, put back afterwards."""
    keep = {k: getattr(base, k) for k in list(COLOURS) + ["SCALE"]}
    try:
        for k, v in COLOURS.items():
            setattr(base, k, v)
        base.SCALE = SCALE
        return base.build(level, head_turn, rest)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

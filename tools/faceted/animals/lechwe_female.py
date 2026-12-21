"""Red lechwe ewe: the whitetail doe (deer_female.py) with the lechwe ram's swaps
(lechwe.swaps): hindquarters higher than the shoulders, chestnut coat, white belly
and throat, black fronts on the forelegs, a slim dark-tipped tail. Hornless, no sheet.

library/creatures/lechwe_female.json is `like: lechwe` at `scale` 0.9, so the voxel
ewe is 0.855 of the voxel deer, about the voxel whitetail doe's 0.9; she is built at
the faceted doe's size (1.0 of deer_female.SCALE), which stands at her voxel
height.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer_female as base  # noqa: E402
import lechwe  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "lechwe_female"
TITLE = "Red lechwe ewe"
GAME_CREATURE = "lechwe_female"
K = 1.0
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE
BONES = lechwe.bones(base, K)
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = dict(base.FEED)
ACCENTS = lechwe.ACCENTS
# her elbow is higher than the ram's in the traced metres; smaller ears than the whitetail doe's
SWAP = dict(lechwe.swaps(base, lechwe.COLOURS, False, tail_root=(0.0, 1.78, 0.98), black_top=1.0), EAR_K=0.8)


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, dict(SWAP, BONES=BONES), base.build, level, head_turn, False, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

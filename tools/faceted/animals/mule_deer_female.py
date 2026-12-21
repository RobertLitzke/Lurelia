"""Mule deer doe: the whitetail doe (deer_female.py) with the mule deer buck's swaps
(mule_deer.swaps): grey-brown coat, very large ears, white rump patch and a thin
black-tipped tail, dark forehead and pale face. No antlers, no sheet.

library/creatures/mule_deer_female.json is `like: mule_deer` at `scale` 0.9; its voxel
model has the mule ears, so it stands 1.71 m to the ear tips against the voxel
whitetail doe's 1.63. She is built at 1.08 of the faceted whitetail doe (which has no
sizes.json entry) to reach about the voxel doe's height.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer_female as base  # noqa: E402
import mule_deer  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "mule_deer_female"
TITLE = "Mule deer doe"
GAME_CREATURE = "mule_deer_female"
K = 1.08
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
# for views.py's eye.png
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = dict(base.FEED)
ACCENTS = mule_deer.ACCENTS

TAIL_PATH = [(0, 1.80, 0.98), (0, 1.76, 1.10), (0, 1.64, 1.15), (0, 1.52, 1.155)]
SWAP = mule_deer.swaps(base, mule_deer.COLOURS, ear_base=(-0.02, 0.14, 0.14), ear_len=0.58, ear_w=0.17,
                       rump=(0.86, 1.88, 1.42), tail_path=TAIL_PATH, with_antlers=False)


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False, extra=None):
    """deer_female.build with the mule deer's swaps (and `extra`, for the fawn)."""
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, dict(SWAP, **(extra or {})), base.build, level, head_turn, False, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

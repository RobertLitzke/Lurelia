"""Mossback deer doe: the whitetail doe (deer_female.py) with the mossback stag's swaps
(mossback_deer.swaps): olive-brown coat, tan belly, a moss band down the back and up
the neck's crest with flat moss tufts lying on it. No antlers, no sheet.

library/creatures/mossback_deer_female.json is `like: mossback_deer` at `scale` 0.9,
so the voxel doe is 1.05 of the voxel whitetail doe: she is built at 1.05 of the
faceted doe.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer_female as base  # noqa: E402
import mossback_deer  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "mossback_deer_female"
TITLE = "Mossback deer doe"
GAME_CREATURE = "mossback_deer_female"
K = 1.05
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = dict(base.FEED)
ACCENTS = mossback_deer.ACCENTS[:2]
SWAP = mossback_deer.swaps(base, mossback_deer.COLOURS, False, mossback_deer.TUFTS_BODY, [(0.0, -0.92)])


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, SWAP, base.build, level, head_turn, False, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

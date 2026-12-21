"""Ice elk cow: the cow elk (cow_elk.py, the library's elk_female) in the ice
elk's colours (ice_elk.ICE), as library/creatures/ice_elk_female.json is the
elk_female with the ice elk's coat. No antlers. Five-sided leg rings
(`cow_elk.LEG_SIDES`) and the neck at the far level's rows bring her from the
cow's 1,236 triangles near to under the voxel form's 1,164.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cow_elk as base  # noqa: E402
import ice_elk  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "ice_elk_female"
TITLE = "Ice elk cow"
GAME_CREATURE = "ice_elk_female"
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = getattr(base, "FEED", {})
ACCENTS = ice_elk.ACCENTS
glow = ice_elk.glow


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
    return swapped(base, dict(ice_elk.ICE, LEG_SIDES=5, neck=far_neck), base.build, level, head_turn, antlers, shape, rest)


def far_neck(m, level, _plain=base.neck):
    _plain(m, 1)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

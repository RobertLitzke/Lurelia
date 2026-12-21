"""Giraffe cow: the bull (giraffe.py) through `_form.swapped`, as
library/creatures/giraffe_female.json is the giraffe's own ops at `scale`
0.86 with `tuft` on the ossicones. Her ossicones still carry their hair:
a thinner shaft and a broader dark tuft on top than the bull's thick,
worn ones. No sheet of her own, so the bull's tables,
coat, joints and graze numbers carry over; SCALE is his times 0.86 and
every blend is scaled with it (export.py reads blends in game metres).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import giraffe as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "giraffe_female"
TITLE = "Giraffe cow"
GAME_CREATURE = "giraffe_female"
FORM_SCALE = 0.86  # library/creatures/giraffe_female.json `scale`
SCALE = base.SCALE * FORM_SCALE
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * FORM_SCALE)
REFS = base.REFS  # the bull's sheet, in the traced size: overlay.py divides SCALE out
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = [(b, p, j, blend * FORM_SCALE) for b, p, j, blend in base.BONES]
FEED = base.FEED
ACCENTS = [base.NOSE, base.TUFT, base.HOOF, rgb(52, 36, 26), base.EYE]
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, EYE_UP = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.EYE_UP

SWAP = dict(
    SCALE=SCALE,
    BONES=BONES,
    OSSI=rgb(52, 36, 26),  # the entry's `tuft`
    OSSI_SHAFT=0.062,
    OSSI_KNOB=0.105,
)


def build(level=0, head_turn=12.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

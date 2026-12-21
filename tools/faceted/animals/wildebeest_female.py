"""Blue wildebeest cow: wildebeest.py through `_form.swapped`, with no sheet.

library/creatures/wildebeest_female.json: a little smaller than the bull (its
`scale` 0.92 against his), with thinner horns and a slighter boss. Here the horns
are about seven tenths as thick and span less, set a little apart on the crown
rather than meeting in a boss; the rest is the bull's mesh, rig and graze numbers.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import wildebeest as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "wildebeest_female"
TITLE = "Blue wildebeest (cow)"
GAME_CREATURE = "wildebeest_female"
K = 0.92
SCALE = round(base.SCALE * K, 4)
REFS = {}
ACCENTS = base.ACCENTS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
FEED = dict(base.FEED)
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at
HEAD_FOCUS = tuple(base.head_at(0.3) * SCALE)

FORM = dict(
    SCALE=SCALE,
    HORN_K=0.70,
    HORN_PATH=[(0.045, 1.345, -1.10), (0.11, 1.36, -1.11), (0.19, 1.345, -1.105), (0.25, 1.33, -1.09),
               (0.29, 1.355, -1.075), (0.29, 1.41, -1.085), (0.26, 1.46, -1.11)],
)


def build(level=0, head_turn=15.0, rest=False):
    return swapped(base, FORM, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

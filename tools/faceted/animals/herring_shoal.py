"""Herring shoal: the winter herring of the fjord, balled up a hundred and
more at a time. library/creatures/herring_shoal.json is `like` herring with no
colours or scale of its own, so this is the herring's mesh (herring.py) under
its own name: the game uses a form's own library/meshes file and never its
parent's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import herring as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "herring_shoal"
TITLE = "Herring shoal"
GAME_CREATURE = "herring_shoal"
K = 1.0                          # the entry has no scale: the herring's size
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
# export.py reads blends as game metres on the scaled model, so they follow SCALE
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
ACCENTS = base.ACCENTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(SCALE=SCALE, BONES=BONES), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

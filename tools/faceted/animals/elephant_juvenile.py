"""African elephant calf (the game's elephant_juvenile): the elephant (elephant.py)
with no tusks showing and a bigger head, ears and eyes.

The library form is `like` elephant with no `scale` of its own and the voxel
calf is its mother's size, so the model is the adult's size (SCALE as
elephant.py) and the game draws it at its juvenile scale (0.62), as the
mammoth calf and lion cub are: 1.7 m at the crown in game. Its rig is the
elephant's, so the joints and graze numbers carry over. No sheet: the head rows and
ears are the adult's at 1.08 and 1.12, which a calf's proportions want
cheaply, the trunk is a little slimmer, and the tail loses its tuft blades to stay under the voxel calf's
942 triangles near.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import elephant as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "elephant_juvenile"
TITLE = "African elephant calf"
GAME_CREATURE = "elephant_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
ACCENTS = base.ACCENTS
CARRY = base.CARRY

HEAD_K = 1.08
EAR_K = 1.12
EAR_MID = 2.30


def _head():
    return [(s, (w * HEAD_K, a * HEAD_K, b * HEAD_K, brow, jaw)) for s, (w, a, b, brow, jaw) in base.HEAD]


def _ears():
    return [(s, EAR_MID + (t - EAR_MID) * EAR_K, EAR_MID + (b - EAR_MID) * EAR_K, th) for s, t, b, th in base.EAR_ROWS]


def _trunk():
    """The adult's trunk a little slimmer. Shortened (tip 0.6 m up) it could not reach the
    grass: the head turns about a joint high at the back of the skull, so pitching it further
    down swings the trunk back under the chest rather than lower (0.15 m off at best)."""
    return [(f, b, w * 0.92) for f, b, w in base.TRUNK_RINGS]


SWAP = dict(
    TUSKS=False,
    TUFT=False,
    EYE_K=base.EYE_K * 1.3,
    HEAD=_head(),
    EAR_ROWS=_ears(),
    EAR_LEN=base.EAR_LEN * EAR_K,
    EAR_END=(base.EAR_END[0], EAR_MID + (base.EAR_END[1] - EAR_MID) * EAR_K),
    TRUNK_RINGS=_trunk(),
)
FEED = dict(base.FEED)


def build(level=0, head_turn=0.0, rest=False):
    """elephant.build with the calf's head, ears and trunk and no tusks, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

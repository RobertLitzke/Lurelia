"""Black-and-gold howler, the female: the male (howler_monkey.py) in golden buff at 0.9, no sheet.

library/creatures/howler_monkey_female.json is `like: howler_monkey` at scale 0.9,
golden-buff with a slighter beard, so this is the male's mesh and rig with the
entry's colours, a sunlit back paler than the coat, and the beard hanging 0.6
as far below the jaw.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import howler_monkey as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "howler_monkey_female"
TITLE = "Black-and-gold howler monkey (female)"
GAME_CREATURE = "howler_monkey_female"
K = 0.9  # the entry's scale
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
BONES = [(b, p, j, blend * K) for b, p, j, blend in base.BONES]
RANGES, TAGS, JOINTS, FEED, REFS = base.RANGES, base.TAGS, base.JOINTS, base.FEED, base.REFS
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

SWAP = dict(
    COAT_RGB=(196, 156, 92),
    BELLY_RGB=(210, 174, 112),
    BEARD_RGB=(182, 140, 78),
    FACE_RGB=(80, 64, 54),
    SHEEN=rgb(224, 190, 126),
    BEARD_K=0.6,
    HAND_K=0.85,
    SCALE=SCALE,
    BONES=BONES,
)


def _palette():
    return swapped(base, SWAP, base.palette)


COLOURS = _palette()
ACCENTS = [COLOURS["LID"], COLOURS["EYE"]]


def build(level=0, head_turn=20.0, rest=False):
    """howler_monkey.build with this form's colours, beard and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

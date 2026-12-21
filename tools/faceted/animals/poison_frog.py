"""Poison dart frog: the green frog (frog.py) through `_form.swapped`, at 0.3 of
it, as library/creatures/poison_frog.json is `like: frog` at `scale` 0.3.

Bright blue with black spots (coat 24,84,240, belly 40,70,170, mark and spot
3,3,6), no dorsolateral ridge. Its extra_ops recolour the legs from coat to
`limb` (the same blue in the entry), so the legs here are LEG alone, plain
blue, with no bands. The eye is black, as a dart frog's is: the entry has no
eye colour of its own and would take the frog's gold.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import frog as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "poison_frog"
TITLE = "Poison dart frog"
GAME_CREATURE = "poison_frog"
K = 0.3
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

LIMB = rgb(24, 84, 240)
COLOURS = dict(
    COAT=rgb(24, 84, 240),
    COAT_LIGHT=rgb(40, 104, 236),
    COAT_DARK=rgb(20, 70, 212),
    BLOTCH=rgb(3, 3, 6),
    BELLY=rgb(40, 70, 170),
    THROAT=rgb(44, 78, 182),
    LIP=rgb(36, 92, 228),
    LEG=LIMB,
    TOE=rgb(30, 80, 210),
    IRIS=rgb(14, 14, 18),
    LID=rgb(8, 10, 24),
    TYMP=rgb(16, 48, 150),
    TYMP_RIM=rgb(30, 70, 200),
)
SHAPE = dict(RIDGE_ON=0.0, LEG_BANDS=False, FORE_MIX=0.0)
ACCENTS = [COLOURS["IRIS"], base.PUPIL, COLOURS["LID"], COLOURS["TYMP"]]


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(COLOURS, SCALE=SCALE, BONES=BONES, **SHAPE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

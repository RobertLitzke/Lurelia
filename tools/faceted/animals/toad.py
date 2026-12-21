"""Common toad: the green frog (frog.py) through `_form.swapped`, at 1.25 of it,
as library/creatures/toad.json is `like: frog` at `scale` 1.25.

Its notes ask for squatter, warty and dry brown. The voxel toad is the voxel
frog's shape plus five raised `mark` boxes on the back (its extra_ops), so this
keeps the frog's tables but for a body 7% lower and 6% wider behind the
shoulders, drops the dorsolateral ridge, and seats raised warts (five-sided
lenses cast down onto the back, `frog.WARTS`) at the five boxes' places and
a few more between. Colours from the entry: coat 122,98,62, belly 196,180,148,
mark 84,66,44; a copper iris.
desert_toad.py and fae_toad.py build on TABLES here.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import frog as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "toad"
TITLE = "Common toad"
GAME_CREATURE = "toad"
K = 1.25
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at


def squat(row):
    z, top, bot, w, keel = row
    k = min(max((z + 0.010) / 0.025, 0.0), 1.0)  # from behind the shoulders back
    return (z, top - k * 0.07 * (top - bot), bot, w * (1 + 0.06 * k), keel)


# (x, z, radius) in traced metres: the voxel toad's five boxes first
# (voxel x 10.5, 24, 17, 13, 21.5 and z 22, 26.5, 29, 33, 18 on the frog's grid), then more
WARTS = [(-0.0275, 0.020, 0.0034), (0.0300, 0.040, 0.0032), (0.0050, 0.052, 0.0034), (-0.0150, 0.064, 0.0030),
         (0.0275, 0.002, 0.0034), (-0.0080, -0.004, 0.0028), (0.0120, 0.024, 0.0030), (-0.0200, 0.044, 0.0030),
         (0.0220, 0.058, 0.0028), (-0.0300, 0.002, 0.0028), (0.0010, 0.034, 0.0026), (0.0340, 0.020, 0.0028)]
WARTS = [(x, z, r * 1.35) for x, z, r in WARTS]  # 4-4.6 mm: smaller ones vanished at 3/4
TABLES = dict(BODY=[squat(r) for r in base.BODY], RIDGE_ON=0.0, WARTS=WARTS, BULGE=0.92)

COLOURS = dict(
    COAT=rgb(122, 98, 62),
    COAT_LIGHT=rgb(146, 120, 80),
    COAT_DARK=rgb(104, 82, 52),
    BLOTCH=rgb(84, 66, 44),
    BELLY=rgb(196, 180, 148),
    THROAT=rgb(206, 190, 158),
    LIP=rgb(168, 142, 100),
    LEG=rgb(128, 104, 66),
    TOE=rgb(160, 136, 100),
    IRIS=rgb(196, 124, 46),
    LID=rgb(62, 46, 30),
)
ACCENTS = [COLOURS["IRIS"], base.PUPIL, COLOURS["LID"], base.TYMP]


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(TABLES, **COLOURS, SCALE=SCALE, BONES=BONES), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

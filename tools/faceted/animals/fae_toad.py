"""Fae toad: the common toad (toad.py) in the faerie wood's colours, at 1.3 of it,
as library/creatures/fae_toad.json is `like: toad` at `scale` 1.3.

Moss-backed (coat 84,112,66, belly 180,200,150) with pale spots that glow at
dusk: the warts and the blotches take the entry's mark, 200,240,180, glowing
1.4 as the entry's fourth value says (`nearest_glow`, as fae_badger.py does).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import frog as base  # noqa: E402
import toad  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "fae_toad"
TITLE = "Fae toad"
GAME_CREATURE = "fae_toad"
K = toad.K * 1.3
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

SPOT = rgb(200, 240, 180)
COLOURS = dict(
    COAT=rgb(84, 112, 66),
    COAT_LIGHT=rgb(104, 130, 78),
    COAT_DARK=rgb(70, 96, 56),
    BLOTCH=SPOT,
    BELLY=rgb(180, 200, 150),
    THROAT=rgb(180, 198, 150),  # kept clear of the glowing spot, or k-means blends between them glowed
    LIP=rgb(140, 162, 108),
    LEG=rgb(90, 118, 70),
    TOE=rgb(126, 146, 98),
    IRIS=rgb(196, 124, 46),
    LID=rgb(40, 54, 30),
)
ACCENTS = [COLOURS["IRIS"], base.PUPIL, COLOURS["LID"], base.TYMP, SPOT]
# the leg bands would glow too: plain moss legs
TABLES = dict(toad.TABLES, LEG_BANDS=False)

_named = dict(COLOURS)
_named.update(PUPIL=base.PUPIL, TYMP=base.TYMP, TYMP_RIM=base.TYMP_RIM)
glow = nearest_glow(_named, {"BLOTCH": 1.4})


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, dict(TABLES, **COLOURS, SCALE=SCALE, BONES=BONES), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

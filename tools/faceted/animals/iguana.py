"""Green iguana: the lizard (lizard.py) through `_form.swapped`, no sheet of its own.

library/creatures/iguana.json is `like: lizard` at `scale` 3.4: the lizard's
model scaled up with a crest down the back, a dewlap under the chin and dark
bands on the tail, bright green going to grey-green. So this module changes
only those: the entry's colours (no collar, faint crossbands on the body,
the tail's bands kept dark), the spines 2.2 times as tall as the lizard's,
and the lizard's `dewlap`, a thin fold from the chin to the throat (about 40
triangles). The rig is the lizard's; blends scale with the size.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import lizard as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "iguana"
TITLE = "Green iguana"
GAME_CREATURE = "iguana"
SCALE = base.SCALE * 3.4  # the entry's scale over the lizard's (which has none)
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) / base.SCALE * SCALE)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = base.FEED

# library/creatures/iguana.json: rabbit, rabbit_light, dark, spine
GREEN = rgb(104, 146, 72)
LIGHT = rgb(156, 184, 112)
DARK = rgb(52, 72, 40)
SPINE = rgb(176, 172, 120)
COLOURS = dict(
    COAT=GREEN,
    TURQ=mix(GREEN, rgb(128, 150, 120), 0.45),  # the grey-green of an older animal, in patches
    TAN=mix(GREEN, LIGHT, 0.35),
    DARK=DARK,
    COLLAR=DARK,
    BELLY=LIGHT,
    THROAT=mix(LIGHT, rgb(230, 230, 200), 0.3),
    HEAD_TOP=mix(GREEN, LIGHT, 0.2),
    LIP=LIGHT,
    LEG=mix(GREEN, DARK, 0.15),
    FOOT=mix(GREEN, DARK, 0.35),
    TAIL_LIGHT=GREEN,
    TAIL_BAND=DARK,
    SPINE=SPINE,
    TYMP=mix(DARK, GREEN, 0.3),
    LID=LIGHT,
    EYE=base.EYE,
)
ACCENTS = [COLOURS["EYE"], DARK]

SWAP = dict(SCALE=SCALE, CREST_H=2.2, DEWLAP=True, COLLAR_ON=False, BODY_MARKS=0.45, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """lizard.build with this module's paint, crest, dewlap and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


def head_at(s):
    return base.head_at(s)


EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

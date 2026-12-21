"""Rime wolf: the grey wolf (wolf.py) in the Gil's colours.

The same mesh, rig and tables; only the colours change, to the library entry's
glacier blue with white-cyan undersides and dark blue markings, and each colour
glows as the voxel rime wolf's do (`glow`, which export.py writes as each
colour's fourth value). The voxel rime wolf is the coyote at 1.4 where the wolf
is at 1.3, so this one is built that much bigger.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import wolf as base  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "rime_wolf"
TITLE = "Rime wolf"
GAME_CREATURE = "rime_wolf"
SCALE = base.SCALE * 1.4 / 1.3
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * 1.4 / 1.3)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# the wolf's colour names, recoloured (library/creatures/rime_wolf.json:
# coyote 120,176,226; rabbit_light 200,236,255; dark 44,80,140)
COLOURS = dict(
    COAT=rgb(120, 176, 226),      # glacier-blue sides
    COAT_TOP=rgb(102, 154, 208),  # the back a shade deeper
    SADDLE=rgb(58, 96, 154),      # dark blue patches over the back and the top of the tail
    CREAM=rgb(200, 236, 255),     # white-cyan throat, chest, belly, cheeks, inside the ears
    FACE=rgb(126, 176, 222),
    MASK=rgb(68, 106, 164),       # the band from the eye back
    MUZZLE=rgb(168, 212, 244),
    LIP=rgb(214, 240, 255),
    EYE_LINE=rgb(44, 80, 140),
    EAR_BACK=rgb(92, 142, 204),
    LEG=rgb(176, 218, 248),
    PAW=rgb(200, 236, 255),
    NOSE=rgb(30, 40, 62),
    TAIL_TIP=rgb(44, 80, 140),
    LID=rgb(30, 40, 62),
    EYE=rgb(14, 16, 24),
)


def glow(c):
    """Glow for an sRGB colour (0 to 1) by its lightness: none on the nose, lids
    and eyes, the library's 0.2 on the dark blue, 0.35 on the coat and 0.6 on
    the white-cyan undersides."""
    return float(np.interp(np.mean(c), [0.25, 0.34, 0.68, 0.91], [0.0, 0.2, 0.35, 0.6]))


def build(level=0, head_turn=22.0, rest=False):
    """wolf.build with this module's colours and size, put back afterwards so
    the wolf in the same process keeps its own."""
    keep = {k: getattr(base, k) for k in list(COLOURS) + ["SCALE"]}
    try:
        for k, v in COLOURS.items():
            setattr(base, k, v)
        base.SCALE = SCALE
        return base.build(level, head_turn, rest)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

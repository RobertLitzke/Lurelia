"""Crystal bat: the bat (bat.py) at the entry's 1.2, recoloured after its library
entry ("wings like lit glass"): blue-grey fur, pale cyan membranes and bones
that glow (1.3, as the entry's membrane), ears glowing a little less (0.8) and
the body only faintly. The eyes stay black and unlit.

Built through `_form.swapped`, with `glow` through `_form.nearest_glow`, so a
palette colour k-means made between two shades takes the nearer one's glow.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bat as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "crystal_bat"
TITLE = "Crystal bat"
GAME_CREATURE = "crystal_bat"
K = 1.2  # the entry's scale
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

EYE = base.EYE
ACCENTS = [EYE]
COLOURS = dict(
    FUR=rgb(120, 150, 170), FUR_LIGHT=rgb(150, 180, 198), FUR_DARK=rgb(92, 118, 138), CHEST=rgb(162, 190, 206),
    FACE=rgb(70, 92, 110), MUZZLE=rgb(60, 80, 96), NOSE=rgb(96, 124, 142),
    EAR_OUT=rgb(150, 200, 220), EAR_IN=rgb(196, 234, 246),
    MEMB=rgb(180, 240, 255), MEMB_DARK=rgb(150, 214, 236), MEMB_LIGHT=rgb(210, 250, 255), MEMB_UNDER=rgb(162, 226, 246),
    BONE=rgb(222, 248, 255), FOOT=rgb(110, 140, 160),
)
NAMES = {**COLOURS, "SCALE": SCALE, "BONES": BONES}
glow = nearest_glow({**COLOURS, "EYE": EYE},
                    dict(MEMB=1.3, MEMB_DARK=1.3, MEMB_LIGHT=1.3, MEMB_UNDER=1.3, BONE=1.0, EAR_OUT=0.8, EAR_IN=0.8,
                         FUR=0.3, FUR_LIGHT=0.3, FUR_DARK=0.3, CHEST=0.3, FOOT=0.3, FACE=0.2, MUZZLE=0.2, NOSE=0.2))


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)

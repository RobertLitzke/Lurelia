"""Canyon bat: the bat (bat.py) at the entry's 0.8, recoloured after its library
entry: pale sandy fur over a black face, black ears and dark membranes.

Built through `_form.swapped`: bat.py's part functions look their colours up
as globals, so this sets them on the bat module for one call.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bat as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "canyon_bat"
TITLE = "Canyon bat"
GAME_CREATURE = "canyon_bat"
K = 0.8  # the entry's scale
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
# export.py reads blends as game metres on the scaled model
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

EYE = base.EYE
ACCENTS = [EYE]
COLOURS = dict(
    FUR=rgb(196, 170, 128), FUR_LIGHT=rgb(216, 194, 152), FUR_DARK=rgb(168, 140, 100), CHEST=rgb(224, 206, 170),
    FACE=rgb(36, 28, 24), MUZZLE=rgb(30, 24, 22), NOSE=rgb(48, 38, 34),
    EAR_OUT=rgb(36, 28, 24), EAR_IN=rgb(78, 62, 56),
    MEMB=rgb(60, 48, 44), MEMB_DARK=rgb(46, 37, 34), MEMB_LIGHT=rgb(76, 62, 56), MEMB_UNDER=rgb(52, 42, 38),
    BONE=rgb(122, 98, 82), FOOT=rgb(90, 72, 62),
)
# one point fewer inside each hand membrane keeps it at the voxel canyon bat's 870 near
NAMES = {**COLOURS, "SCALE": SCALE, "BONES": BONES, "HAND_INNER": base.HAND_INNER[:1]}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)

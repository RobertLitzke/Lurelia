"""Grey partridge: the Gambel's quail (gambels_quail.py) through `_form.swapped`,
after the library's `grey_partridge` (`like` gambels_quail at 1.25): no plume, an
orange-brown face, a grey breast and neck, rufous bars down grey flanks, a dark
chestnut horseshoe on the belly, a brown back and a short rufous tail. At the
entry's 1.25 of the quail."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gambels_quail as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "grey_partridge"
TITLE = "Grey partridge"
GAME_CREATURE = "grey_partridge"
K = 1.25
SCALE = base.SCALE * K
VOX_FLOOR = base.VOX_FLOOR * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
RANGES, TAGS, JOINTS, CARRY = base.RANGES, base.TAGS, base.JOINTS, base.CARRY
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
ACCENTS = base.ACCENTS
GREY = rgb(134, 132, 124)
RUFOUS = rgb(150, 92, 58)


def flank(c):
    """Grey, barred rufous across the feathers."""
    if ((c[2] * 0.4 - c[1]) * 30.0) % 1.0 < 0.38:
        return mix(RUFOUS, rgb(120, 70, 44), 0.4 * base.tone(c, 31.0))
    return mix(GREY, rgb(150, 148, 140), 0.4 * base.tone(c, 31.0))


def chest(c, seed):
    """Grey, finely barred: a darker facet here and there."""
    t = base.tone(c, seed)
    if c[1] > 0.205 and c[2] < -0.085:  # the orange throat under the face
        return mix(rgb(196, 122, 72), rgb(176, 104, 62), 0.4 * t)
    return mix(GREY, rgb(108, 106, 100), 0.6) if t > 0.72 else mix(GREY, rgb(156, 154, 146), 0.3 * t)


def neck_colour(c, i, j):
    if base.neck_front(c) or c[1] > 0.235:  # the orange face runs down the throat
        return mix(rgb(196, 122, 72), rgb(176, 104, 62), 0.4 * base.tone(c, 27.0))
    return mix(GREY, rgb(110, 108, 100), 0.4 * base.tone(c, 27.0))


NAMES = dict(neck_colour=neck_colour, 
    SCALE=SCALE, VOX_FLOOR=VOX_FLOOR, PLUME=[], THROAT=rgb(196, 122, 72), PATCH_Y=0.145, FACE="plain", FACE_COL=rgb(196, 122, 72),
    CROWN=rgb(118, 100, 80), GREY=GREY, GREY_DARK=rgb(110, 108, 100), GREY_LIGHT=rgb(156, 154, 146),
    BACK=rgb(122, 100, 76), BUFF=rgb(176, 170, 156), BUFF_DARK=rgb(156, 150, 136),
    PATCH=rgb(104, 50, 32), WING_COL=rgb(122, 104, 84), WING_DARK=rgb(96, 80, 64), WING_EDGE=rgb(178, 160, 120),
    TAIL_COL=rgb(150, 98, 64), LEGS=rgb(150, 138, 120), flank=flank, chest=chest,
)
BONES, WING_FOLD = swapped(base, NAMES, lambda: base._rig(base, base._shape(base)))
FEED = base.FEED


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

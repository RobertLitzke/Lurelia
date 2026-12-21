"""Sanderling in winter grey: the snowy plover (snowy_plover.py) at K, a pale grey
sandpiper, white below, with a black patch at the bend of the folded wing, a
white wing bar, a straight black bill longer than the plover's stub and short
black legs. No sheet: built from the library entry's notes and colours.

Built through `_form.swapped` (see killdeer.py). The library sanderling has its
own rig with the plover's bones (no neck), `fly_tip` 0.2 as the plover's, so the
plover's flight numbers carry over. Its voxel floor is 3 voxels of 6 mm up, so
FLOOR lifts the mesh 1.8 cm in game metres.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

K = 1.12  # the voxel sanderling is 0.22 m bill to tail, the plover 0.186
NAME = "sanderling"
TITLE = "Sanderling"
GAME_CREATURE = "sanderling"
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = {}
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
FEED = base.FEED
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

BLACK = rgb(46, 46, 50)
EYE = base.EYE
ACCENTS = [EYE]


def shoulder(c):
    """The black lesser coverts at the bend of the folded wing."""
    z, y = c[2], c[1]
    if -0.037 < z < -0.022 and base.wing_low(z) + 0.016 < y < 0.101 and abs(c[0]) > 0.016:
        return mix(BLACK, rgb(70, 70, 74), 0.4 * (hash3(c * 13.0) * 0.5 + 0.5))
    return None


def _mids(rows, after):
    """rows with a midpoint ring after each index in `after` (the near level only
    reads BODY; FAR_BODY picks by index, so it is remapped below)."""
    out = []
    for i, r in enumerate(rows):
        out.append(r)
        if i in after:
            out.append(tuple((a + b) / 2 for a, b in zip(r, rows[i + 1])))
    return out


# More rings than the plover's along the body: the plover's 532 near triangles at
# this size fall under the 609 floor.
BODY = _mids([(z, top, bot, w * 1.05) for z, top, bot, w in base.BODY], (2, 3, 4, 5))
FAR_BODY = (0, 2, 5, 9, 11)
# a grey smudge back from the eye, the winter sanderling's one face mark
EYE_SMUDGE = base.blob((0.019, 0.1085, -0.046), (0.008, 0.0045, 0.0105))


def smudge(c):
    return mix(rgb(150, 150, 146), rgb(128, 128, 124), 0.5 * (hash3(c * 13.0) * 0.5 + 0.5))


COLOURS = dict(
    SAND=rgb(182, 182, 176), SAND_DARK=rgb(156, 156, 150), CROWN=rgb(176, 176, 170),
    WING_COV=rgb(170, 170, 164), WING_EDGE=rgb(214, 214, 208), WING_MID=rgb(122, 122, 120),
    PRIMARY=rgb(52, 52, 56), TAIL_COL=rgb(98, 98, 98), BILL=rgb(26, 26, 28), LEGS=rgb(30, 30, 32),
    PATCH=BLACK, BAR=rgb(240, 240, 236),
)
SHAPES = dict(
    HEAD_MARKS=[(EYE_SMUDGE, smudge)],
    FAR_BODY=FAR_BODY,
    BODY_MARKS=[],
    HARLEQUIN=shoulder,
    LEG_LEN=0.95,
    # a straight bill, longer than the plover's stub
    BILL_PATH=[(-0.073, 0.1025, 0.0040, 0.0036), (-0.085, 0.1005, 0.0026, 0.0024), (-0.095, 0.0990, 0.0016, 0.0015)],
    BILL_TIP=np.array([0.0, 0.0982, -0.1005]),
    BODY=BODY,
    FLOOR=0.018 / SCALE,
    BONES=BONES,
    SCALE=SCALE,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

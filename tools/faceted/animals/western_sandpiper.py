"""Western sandpiper: the snowy plover (snowy_plover.py) at K, a little peep a
shade smaller than the sanderling, grey-brown above with rufous on the
scapulars and crown, a fine-streaked breast, black legs and a black bill that
droops a little at the tip. No sheet: built from the library entry's notes and
colours.

Built through `_form.swapped` (see killdeer.py), with the sanderling's extra body
rings (sanderling.py) so it stays over the 609-triangle floor. The library entry is
`like: sanderling` at 0.85 and takes its rig, the plover's bones. Its voxel floor is
3 voxels of 5.1 mm up.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
import sanderling as sand  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

K = 0.97  # the voxel sandpiper is 0.19 m bill to tail
NAME = "western_sandpiper"
TITLE = "Western sandpiper"
GAME_CREATURE = "western_sandpiper"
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

RUFOUS = rgb(168, 98, 58)
STREAK = rgb(120, 108, 96)
EYE = base.EYE
ACCENTS = [EYE]


def back(c):
    """Rufous scapulars along the top of the folded wing and the back; fine
    grey-brown streaks across the upper breast."""
    z, y, x = c[2], c[1], abs(c[0])
    if z < -0.030 and base.wing_low(z) - 0.012 < y < 0.100 and hash3(np.floor(c * 260.0) + 0.5) > 0.15:
        return mix(STREAK, rgb(150, 140, 128), 0.4 * (hash3(c * 17.0) * 0.5 + 0.5))
    if -0.030 < z < 0.030 and y > 0.090 and x < 0.024:
        return mix(RUFOUS, rgb(140, 80, 48), 0.5 * (hash3(c * 19.0) * 0.5 + 0.5))
    return None


# the rufous ear coverts and crown wash
CROWN_WASH = base.blob((0.0, 0.124, -0.040), (0.016, 0.007, 0.018), mirror=False)


def rufous(c):
    return mix(RUFOUS, rgb(150, 120, 96), 0.5 * (hash3(c * 13.0) * 0.5 + 0.5))


COLOURS = dict(
    SAND=rgb(150, 136, 118), SAND_DARK=rgb(124, 112, 98), CROWN=rgb(160, 146, 128),
    WING_COV=rgb(140, 126, 110), WING_EDGE=rgb(186, 172, 150), WING_MID=rgb(112, 102, 92),
    PRIMARY=rgb(62, 56, 52), TAIL_COL=rgb(86, 80, 74), BILL=rgb(24, 22, 22), LEGS=rgb(30, 28, 28),
    PATCH=STREAK,
)
SHAPES = dict(
    HEAD_MARKS=[(CROWN_WASH, rufous), (sand.EYE_SMUDGE, lambda c: mix(STREAK, rgb(96, 86, 78), 0.4))],
    BODY_MARKS=[],
    HARLEQUIN=back,
    LEG_LEN=1.05,
    # longer than the plover's, drooping a little at the tip
    BILL_PATH=[(-0.073, 0.1025, 0.0038, 0.0034), (-0.086, 0.1000, 0.0024, 0.0022), (-0.097, 0.0975, 0.0015, 0.0014)],
    BILL_TIP=np.array([0.0, 0.0935, -0.1040]),
    BODY=sand.BODY,
    FAR_BODY=sand.FAR_BODY,
    FLOOR=0.0153 / SCALE,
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

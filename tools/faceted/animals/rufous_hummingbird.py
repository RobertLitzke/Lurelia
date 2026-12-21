"""Rufous hummingbird: Anna's hummingbird (annas_hummingbird.py) recoloured at the entry's
scale of 0.92, through `_form.swapped`. A male: orange-rufous back, flanks, crown and tail, a white breast, an
orange-red gorget with a paler flare, the crown plain (no iridescence).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import annas_hummingbird as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "rufous_hummingbird"
TITLE = "Rufous hummingbird"
GAME_CREATURE = "rufous_hummingbird"
K = 0.92  # the library entry's scale
SCALE = base.SCALE * K
# The voxel form's grid shrinks with it, so its floor in voxels (13) gives the
# same FLOOR before SCALE, and the base's FLOOR stands.
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = [(b, p, j, blend * K) for b, p, j, blend in base.BONES]
CARRY = base.CARRY
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at
EYE = base.EYE
BILL = base.BILL
ACCENTS = base.ACCENTS

NAMES = dict(
    GORGET_KIND="throat",
    GORGET=rgb(222, 62, 26), FLARE=rgb(246, 132, 40), CROWN=rgb(198, 98, 44),
    BACK=rgb(190, 92, 42), BACK_LIGHT=rgb(208, 120, 60), FLANK=rgb(204, 116, 58),
    COVERT=rgb(176, 104, 56), CHEEK=rgb(176, 120, 80), BREAST=rgb(236, 226, 210),
    BELLY=rgb(222, 196, 168), TAIL_COL=rgb(176, 84, 38), PRIMARY=rgb(76, 64, 56),
    PRIMARY_DARK=rgb(58, 48, 44), UNDERWING=rgb(96, 82, 72),
    SCALE=SCALE,
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

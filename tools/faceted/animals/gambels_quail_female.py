"""Gambel's quail hen: the cock (gambels_quail.py) recoloured through
`_form.swapped`, after the library's `gambels_quail_female`: a plain grey-brown
head with no black face or chestnut crown, a buff belly without the black
patch, duller chestnut flanks, and a shorter brownish plume. Same size as the
cock (the entry has no scale)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gambels_quail as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "gambels_quail_female"
TITLE = "Gambel's quail (hen)"
GAME_CREATURE = "gambels_quail_female"
K = 1.0
SCALE = base.SCALE * K
HEAD_FOCUS = base.HEAD_FOCUS
BONES, WING_FOLD, FEED, CARRY = base.BONES, base.WING_FOLD, base.FEED, base.CARRY
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
ACCENTS = base.ACCENTS

# a short plume, a little back from the cock's
PLUME = [
    (-0.104, 0.286, 0.0040),
    (-0.110, 0.302, 0.0050),
    (-0.120, 0.314, 0.0085),
    (-0.133, 0.318, 0.0095),
    (-0.144, 0.313, 0.0070),
]
NAMES = dict(
    FACE="plain", FACE_COL=rgb(150, 142, 132), PATCH=None,
    CROWN=rgb(128, 112, 96), CHESTNUT=rgb(132, 96, 72), CHESTNUT_DARK=rgb(110, 80, 60),
    GREY=rgb(132, 130, 130), BACK=rgb(124, 118, 110), BUFF=rgb(214, 198, 160),
    PLUME=PLUME, PLUME_TIP=(-0.150, 0.304), PLUME_COL=rgb(84, 70, 58),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

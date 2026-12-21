"""California quail, a cock: the Gambel's (gambels_quail.py) recoloured through
`_form.swapped`, after the library's `california_quail`: browner above, a brown
crown in place of the chestnut one, olive-brown flanks streaked white, a scaled
buff belly with a chestnut patch where the Gambel's has black, and the same
black face edged white and black teardrop plume. Same size (scale 1.0)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gambels_quail as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "california_quail"
TITLE = "California quail"
GAME_CREATURE = "california_quail"
K = 1.0
SCALE = base.SCALE * K
HEAD_FOCUS = base.HEAD_FOCUS
BONES, WING_FOLD, FEED, CARRY = base.BONES, base.WING_FOLD, base.FEED, base.CARRY
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at
EYE = base.EYE
ACCENTS = base.ACCENTS

NAMES = dict(
    GREY=rgb(112, 122, 140), GREY_DARK=rgb(90, 98, 112), GREY_LIGHT=rgb(140, 148, 162),
    BACK=rgb(112, 100, 84), CROWN=rgb(104, 80, 58), CHESTNUT=rgb(112, 92, 68), CHESTNUT_DARK=rgb(84, 68, 50),
    PATCH=rgb(150, 70, 40), SCALED=True, WING_COL=rgb(116, 100, 82), WING_DARK=rgb(88, 76, 62),
    TAIL_COL=rgb(100, 102, 108),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

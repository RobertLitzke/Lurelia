"""Black-chinned hummingbird: Anna's hummingbird (annas_hummingbird.py) recoloured at the entry's
scale of 0.92, through `_form.swapped`. A male: a dull green back and crown, a black chin over a thin violet
band, a grey-white breast and grey-green flanks.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import annas_hummingbird as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "black_chinned_hummingbird"
TITLE = "Black-chinned hummingbird"
GAME_CREATURE = "black_chinned_hummingbird"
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
    DARK_CHIN=rgb(28, 22, 34), GORGET=rgb(104, 56, 168), FLARE=rgb(104, 56, 168), CROWN=rgb(94, 116, 76),
    BACK=rgb(90, 114, 76), BACK_LIGHT=rgb(112, 134, 88), FLANK=rgb(120, 130, 100),
    COVERT=rgb(112, 136, 84), CHEEK=rgb(70, 72, 62), BREAST=rgb(214, 216, 208),
    BELLY=rgb(176, 178, 168), TAIL_COL=rgb(56, 62, 50),
    SCALE=SCALE,
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

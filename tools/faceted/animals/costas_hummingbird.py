"""Costa's hummingbird: Anna's hummingbird (annas_hummingbird.py) recoloured at the entry's
scale of 0.88, through `_form.swapped`. A male: a violet crown and gorget whose flares run long down the sides
of the neck (GORGET_KIND costa), a green back, a white breast and grey-green flanks.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import annas_hummingbird as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "costas_hummingbird"
TITLE = "Costa's hummingbird"
GAME_CREATURE = "costas_hummingbird"
K = 0.88  # the library entry's scale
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
    GORGET_KIND="costa",
    GORGET=rgb(116, 44, 168), FLARE=rgb(146, 76, 196), CROWN=rgb(124, 50, 176),
    BACK=rgb(100, 128, 86), BACK_LIGHT=rgb(124, 148, 96), FLANK=rgb(132, 146, 100),
    COVERT=rgb(126, 150, 86), CHEEK=rgb(120, 116, 104), BREAST=rgb(226, 226, 218),
    BELLY=rgb(190, 190, 180), TAIL_COL=rgb(66, 72, 58),
    SCALE=SCALE,
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

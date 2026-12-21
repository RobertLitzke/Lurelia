"""Fruit bat: the bat (bat.py) at the entry's 3.0, as a flying fox: a long,
dog-like muzzle, big eyes, smaller rounded ears, dark brown fur with a rust
collar over the shoulders, dark membranes (colours from its library entry).

Built through `_form.swapped`: bat.py's part functions look their colours and
head tables up as globals, so this sets them on the bat module for one call.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bat as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "fruit_bat"
TITLE = "Fruit bat"
GAME_CREATURE = "fruit_bat"
K = 3.0  # the entry's scale
SCALE = base.SCALE * K
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD

# A fox's face: the skull as the bat's, the muzzle drawn out to the nose and
# narrowing, the eyes bigger and further back on the face.
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = np.array([0.0, 0.0952, -0.0790])
HEAD = [
    (0.00, (0.0100, 0.0090, 0.0088, 0.92)),
    (0.22, (0.0116, 0.0106, 0.0094, 0.94)),
    (0.42, (0.0100, 0.0090, 0.0084, 0.98)),
    (0.66, (0.0064, 0.0058, 0.0062, 1.00)),
    (1.00, (0.0040, 0.0036, 0.0040, 0.96)),
]
EYE_S = 0.42
HEAD_FOCUS = tuple(v * K for v in (0.0, 0.110, -0.070))


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


EYE = base.EYE
ACCENTS = [EYE]
COLOURS = dict(
    FUR=rgb(112, 78, 48), FUR_LIGHT=rgb(140, 100, 62), FUR_DARK=rgb(82, 58, 38), CHEST=rgb(128, 90, 56),
    COLLAR=rgb(180, 108, 52), FACE=rgb(62, 44, 36), MUZZLE=rgb(54, 38, 32), NOSE=rgb(40, 30, 28),
    EAR_OUT=rgb(58, 44, 38), EAR_IN=rgb(98, 74, 64),
    MEMB=rgb(78, 60, 52), MEMB_DARK=rgb(62, 48, 42), MEMB_LIGHT=rgb(96, 76, 66), MEMB_UNDER=rgb(68, 54, 48),
    BONE=rgb(112, 82, 66), FOOT=rgb(80, 60, 50),
)
SHAPES = dict(
    HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EYE_S=EYE_S, EYE_R=0.0027, EYE_UP=0.0040, EYE_YAW=0.45, MUZZLE_S=0.58,
    EAR_W=0.0056, EAR_TIP=(0.0132, 0.1165, -0.0520),
    SCALE=SCALE, BONES=BONES,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)

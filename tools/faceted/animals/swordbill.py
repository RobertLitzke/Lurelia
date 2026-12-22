"""Sword-billed hummingbird: Anna's hummingbird (annas_hummingbird.py) through
`_form.swapped`, with no sheet (2026-12-18: proceed without studies), after the
library's `swordbill`: dark bronze-green, a coppery-dark crown, a bronze-green
throat, a grey-buff belly, and a bill longer than its body (0.085 m traced
against 0.074 m from the bill's base to the tail tip), straight and turned a
little up. The bill is tagged `head`: the library rig's `bill` bone is a head
role under the head, which would peck and look twice (pteranodon rule).

Scaled to about the voxel swordbill's length (0.23 m with the bill).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import annas_hummingbird as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "swordbill"
TITLE = "Sword-billed hummingbird"
GAME_CREATURE = "swordbill"
MERGED = ["bill"]
SCALE = 1.36
K = SCALE / base.SCALE
FLOOR = 0.0597 / SCALE  # the voxel swordbill's lowest voxel
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY, RANGES, TAGS, JOINTS = base.CARRY, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
HEAD_FOCUS = tuple(np.array([0.0, 0.046 + FLOOR, -0.040]) * SCALE)
EYE = base.EYE
BILL = rgb(26, 24, 24)
ACCENTS = [EYE, BILL]

BILL_PATH = [  # z, y, half-width, half-depth
    (-0.0245, 0.0497, 0.0018, 0.0021),
    (-0.0450, 0.0499, 0.0012, 0.0014),
    (-0.0750, 0.0506, 0.0009, 0.0010),
    (-0.0980, 0.0516, 0.0006, 0.0007),
]
BILL_TIP = np.array([0.0, 0.0530, -0.1100])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, BONES=BONES, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, BILL=BILL,
    GORGET_KIND="throat",
    GORGET=rgb(40, 92, 96), FLARE=rgb(60, 120, 110), CROWN=rgb(60, 56, 40),
    BACK=rgb(70, 118, 62), BACK_LIGHT=rgb(100, 140, 70), FLANK=rgb(96, 120, 70),
    COVERT=rgb(84, 126, 64), CHEEK=rgb(70, 84, 60), BREAST=rgb(150, 144, 118),
    BELLY=rgb(140, 134, 108), TAIL_COL=rgb(40, 52, 44), PRIMARY=rgb(74, 70, 66),
    PRIMARY_DARK=rgb(56, 52, 50), UNDERWING=rgb(90, 84, 78), LEGS=rgb(30, 28, 28),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

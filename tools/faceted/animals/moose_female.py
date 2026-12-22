"""Cow moose: the bull (moose.py) without antlers, by proportion (no sheet).

A lighter animal than the bull: a lower shoulder hump, a slimmer neck and barrel, a shallower
muzzle, a small bell, and a warmer brown coat with a paler face. Nine tenths of his size.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import moose as base  # noqa: E402
from _form import ears_by, swapped, warped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "moose_female"
TITLE = "Cow moose"
GAME_CREATURE = "moose_female"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = {}
BONES = base.BONES
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = dict(base.FEED)

BELL_ROOT = np.array([0.0, 1.36, -1.47])


def slim(rows, w, top=lambda z: 0.0, bot=lambda z: 0.0):
    return [(z, t + top(z), b + bot(z), h * w, *r) for z, t, b, h, *r in rows]


def hump(z):  # the bull's hump, 3 cm lower
    return -0.03 * max(0.0, 1.0 - abs(z + 0.55) / 0.5)


SWAP = dict(
    BODY=slim(base.BODY, 0.95, hump),
    NECK=[(z, t - 0.03 * (z > -1.2), b + 0.07 * (z > -1.3), w * 0.84) for z, t, b, w in base.NECK],
    HEAD=[(s, (w * 0.92, a * (0.95 if s < 0.6 else 1.08), b * (0.92 if s < 0.6 else 1.0), br, j)) for s, (w, a, b, br, j) in base.HEAD],
    ear=ears_by(base.ear, 1.0, lift=0.30),
    # half the bull's bell
    bell=warped(base.bell, lambda V: BELL_ROOT + (V - BELL_ROOT) * np.array([0.8, 0.6, 0.65])),
    COAT=rgb(104, 78, 58), COAT_TOP=rgb(128, 100, 78), COAT_DARK=rgb(62, 46, 36), MANE=rgb(82, 61, 46),
    FACE=rgb(116, 90, 68), MUZZLE=rgb(134, 108, 84), RUMP=rgb(142, 120, 96), LEG=rgb(174, 158, 134),
)


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, antlers=False, rest=rest)

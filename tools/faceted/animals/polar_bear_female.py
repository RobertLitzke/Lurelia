"""Polar bear sow: the boar (polar_bear.py) by proportion (no sheet), at 0.82 of his size.

Boars are half as heavy again and thick in the neck: she has a slimmer neck and shoulders, a
lower hump, a slightly narrower skull and lighter fore legs, in the same coat and hair cards.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import polar_bear as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "polar_bear_female"
TITLE = "Polar bear sow"
GAME_CREATURE = "polar_bear_female"
SCALE = 0.82
HEAD_FOCUS = (0.0, 1.12 * SCALE, -1.28 * SCALE)
REFS = {}
BONES = base.BONES
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = dict(base.FEED)
ACCENTS = base.ACCENTS


def slim(z):  # 1 at the haunch to 0.86 at the shoulders
    return float(np.interp(z, (-0.55, 0.36), (0.86, 0.97)))


SWAP = dict(
    BODY=[(z, t - 0.05 * max(0.0, 1.0 - abs(z + 0.42) / 0.35), b, w * slim(z), k) for z, t, b, w, k in base.BODY],
    NECK=[(z, t - 0.045, b + 0.04, w * 0.86) for z, t, b, w in base.NECK],
    HEAD=[(s, (w * 0.95, *r)) for s, (w, *r) in base.HEAD],
    FORE=[(x * 0.94, z, y - (0.05 if y > 0.9 else 0.0), w * 0.90, f * 0.90, b * 0.90) for x, z, y, w, f, b in base.FORE],
    HIND=[(x * 0.97, z, y, w * 0.95, f * 0.95, b * 0.95) for x, z, y, w, f, b in base.HIND],
    SCALE=SCALE,
)


def build(level=0, head_turn=20.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, rest=rest)


FEATHERS, _SIDES = swapped(base, SWAP, base.bear_hair, 23)


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

"""Irish elk hind: the stag (irish_elk.py) without antlers, by proportion (no sheet).

Antlers four metres across need the stag's neck and shoulders; the hind has neither. Her neck
is a third slimmer with no throat mane, her withers lower, her barrel and head lighter, and
her coat one even fawn-brown with a pale throat and belly. 0.88 of his size.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import irish_elk as base  # noqa: E402
from _form import ears_by, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "irish_elk_female"
TITLE = "Irish elk hind"
GAME_CREATURE = "irish_elk_female"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = {}
BONES = base.BONES
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
FEED = dict(base.FEED)


def withers(z):  # the stag's shoulder hump, 8 cm lower
    return -0.08 * max(0.0, 1.0 - abs(z + 0.60) / 0.5)


SWAP = dict(
    BODY=[(z, t + withers(z), b, w * 0.93, k) for z, t, b, w, k in base.BODY],
    NECK=[(f, a * (0.88 - 0.12 * f), w * (0.84 - 0.06 * f)) for f, a, w in base.NECK],
    HEAD=[(s, (w * 0.90, a * 0.90, b * 0.92, br, j)) for s, (w, a, b, br, j) in base.HEAD],
    ear=ears_by(base.ear, 1.12), SHAG=0.0,
    COAT=rgb(150, 110, 76), COAT_TOP=rgb(164, 122, 86), COAT_DARK=rgb(116, 84, 60), MANE=rgb(158, 122, 90),
    CREST=rgb(140, 102, 72), FACE=rgb(142, 106, 76), MUZZLE=rgb(156, 124, 94), RUMP=rgb(196, 168, 132),
)


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, antlers=False, rest=rest)

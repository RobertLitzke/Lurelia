"""Moose calf: the cow (moose_female.py) by proportion (no sheet), at her size, which the
game draws at its 0.62 juvenile scale.

Legs nearly the adult's length under a short, shallow body, a big head with a short muzzle
and no bell, big ears and eyes, and a plain rust-brown coat with no spots, as in life.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import moose as base  # noqa: E402
import moose_female as cow  # noqa: E402
from _form import ears_by, eyes_by, swapped, warped, warped_bones  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "moose_juvenile"
TITLE = "Moose calf"
GAME_CREATURE = "moose_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = (0.0, 1.62, -1.45)
REFS = {}
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS

LONG = 0.80  # the trunk's length against the cow's


def young(V):
    """The cow's trunk shortened and made shallow, the belly and elbows lifted on long legs."""
    V = np.array(V, float)
    y = V[:, 1]
    V[:, 0] *= np.interp(y, (0.0, 0.6, 1.2), (0.92, 0.90, 0.80))
    V[:, 1] = np.interp(y, (0.0, 0.48, 0.87, 1.90, 2.3), (0.0, 0.60, 1.10, 1.82, 2.2))
    V[:, 2] *= LONG
    return V


# the head: its back where the neck ends now, the muzzle a quarter shorter, the skull deep and wide
BACK = young(np.array([base.HEAD_BACK]))[0] + np.array([0.0, 0.03, 0.0])
NOSE = BACK + (base.HEAD_NOSE - base.HEAD_BACK) * 0.80
HEAD = [(s, (w * (1.04 if s < 0.45 else 0.92), a * (1.06 if s < 0.5 else 0.92), b * (0.96 if s < 0.5 else 0.80), br, j))
        for s, (w, a, b, br, j) in base.HEAD]
EAR_FROM = np.array([0.0, 1.78, -1.37])  # the bull's ear base, on the skull
EAR_TO = np.array([0.0, BACK[1] + 0.17, BACK[2] - 0.005])

SWAP = dict(
    cow.SWAP, HEAD=HEAD, HEAD_BACK=BACK, HEAD_NOSE=NOSE,
    body=warped(base.body, young), neck=warped(base.neck, young), leg=warped(base.leg, young),
    tail=warped(base.tail, young), bell=lambda m, level: None,
    ear=ears_by(base.ear, 1.12, lambda V: V - EAR_FROM + EAR_TO, lift=0.35),
    seat_eye=eyes_by(base.seat_eye, 1.35),
    COAT=rgb(146, 96, 62), COAT_TOP=rgb(164, 114, 76), COAT_DARK=rgb(108, 72, 50), MANE=rgb(128, 84, 56),
    FACE=rgb(140, 94, 62), MUZZLE=rgb(112, 80, 60), RUMP=rgb(160, 112, 76), LEG=rgb(150, 116, 86),
    LEG_UP=rgb(136, 92, 62), BONES=warped_bones(base.BONES, young),
)
BONES = SWAP["BONES"]
FEED = {"feed_head": -0.25, "feed_crouch": 0.12, "feed_neck": 1.5}


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, antlers=False, rest=rest)

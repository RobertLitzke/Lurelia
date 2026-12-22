"""Polar bear cub: polar_bear.py by proportion (no sheet), at 0.92 of the boar's model size,
which the game draws at its 0.62 juvenile scale.

A short round body on stout legs, a big round skull with a short muzzle
and a short neck, bigger eyes and round ears, a cleaner white coat with short wool.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import polar_bear as base  # noqa: E402
from _form import ears_by, eyes_by, swapped, warped, warped_bones  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "polar_bear_juvenile"
TITLE = "Polar bear cub"
GAME_CREATURE = "polar_bear_juvenile"
SCALE = 0.92
HEAD_FOCUS = (0.0, 0.98 * SCALE, -1.0 * SCALE)
REFS = {}
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
ACCENTS = base.ACCENTS


def young(V):
    """Shorter behind the shoulder and shorter still in the neck, the hump gone."""
    V = np.array(V, float)
    y, z = V[:, 1].copy(), V[:, 2].copy()
    V[:, 0] *= np.interp(y, (0.0, 0.5, 1.0), (0.86, 0.88, 0.92))
    V[:, 1] = np.interp(y, (0.0, 0.16, 0.50, 1.10, 1.38, 1.46), (0.0, 0.16, 0.44, 0.92, 1.13, 1.15))
    V[:, 2] = np.interp(z, (-1.10, -0.55, 0.0, 0.95), (-0.86, -0.50, 0.0, 0.74))
    return V


BACK = young(np.array([base.HEAD_BACK]))[0] + np.array([0.0, 0.06, 0.02])
NOSE = BACK + np.array([0.0, -0.11, -0.45])
HEAD = [  # the boar's rows: a round skull with a brow, then a short deep muzzle
    (0.02, (0.200, 0.215, 0.225, 0.92, 1.00, 0.70)),
    (0.18, (0.222, 0.232, 0.205, 0.94, 1.02, 0.70)),
    (0.33, (0.222, 0.228, 0.185, 0.96, 0.98, 0.70)),
    (0.45, (0.198, 0.205, 0.170, 0.98, 0.94, 0.66)),
    (0.56, (0.160, 0.160, 0.160, 0.95, 0.92, 0.55)),
    (0.66, (0.132, 0.118, 0.148, 0.93, 0.92, 0.46)),
    (0.78, (0.108, 0.088, 0.132, 0.92, 0.92, 0.42)),
    (0.90, (0.088, 0.062, 0.098, 0.92, 0.90, 0.45)),
    (0.97, (0.066, 0.042, 0.056, 0.92, 0.90, 0.50)),
]
EAR = np.array([0.178, BACK[1] + 0.165, BACK[2] - 0.05])

SWAP = dict(
    HEAD=HEAD, HEAD_BACK=BACK, HEAD_NOSE=NOSE,
    body=warped(base.body, young), neck=warped(base.neck, young), leg=warped(base.leg, young),
    tail=warped(base.tail, young),
    EAR_BASE=EAR, EAR_TIP=EAR + np.array([0.085, 0.105, -0.01]),
    ear=ears_by(base.ear, 1.12), seat_eye=eyes_by(base.seat_eye, 1.5),
    COAT=rgb(228, 220, 200), DARK=rgb(212, 203, 182), BELLY=rgb(200, 200, 196), MUZZLE=rgb(214, 208, 194),
    BONES=[(b, p, tuple(EAR * np.array([-1.0 if b == "ear_l" else 1.0, 1.0, 1.0])) if b.startswith("ear") else j, w)
           for b, p, j, w in warped_bones(base.BONES, young)],
    SCALE=SCALE,
)
BONES = SWAP["BONES"]
FEED = {"feed_head": -0.1, "feed_crouch": 0.05, "feed_neck": 1.4}


def build(level=0, head_turn=20.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, rest=rest)

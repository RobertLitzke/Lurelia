"""Irish elk calf: the hind (irish_elk_female.py) by proportion (no sheet), at her size,
which the game draws at its 0.62 juvenile scale.

Long legs under a short, shallow body, a short thin neck, a big head with a short muzzle,
big ears and eyes. Rows of white spots down the back and flanks, after its nearest living
relative, the fallow deer: thin diamonds seated on the skin as the whitetail fawn's are.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import irish_elk as base  # noqa: E402
import irish_elk_female as hind  # noqa: E402
from _form import ears_by, eyes_by, swapped, warped, warped_bones  # noqa: E402
from kit import UP, rgb, skin, surface_hit, unit  # noqa: E402

NAME = "irish_elk_juvenile"
TITLE = "Irish elk calf"
GAME_CREATURE = "irish_elk_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = (0.0, 2.2, -1.4)
REFS = {}
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
SPOT = rgb(236, 222, 196)

LONG = 0.80  # the trunk's length against the hind's


def young(V):
    V = np.array(V, float)
    y = V[:, 1]
    V[:, 0] *= np.interp(y, (0.0, 0.7, 1.4), (0.92, 0.88, 0.80))
    V[:, 1] = np.interp(y, (0.0, 0.52, 1.02, 2.15, 2.70), (0.0, 0.64, 1.27, 2.06, 2.42))
    V[:, 2] *= LONG
    return V


BACK = young(np.array([base.HEAD_BACK]))[0] + np.array([0.0, 0.02, 0.0])
NOSE = BACK + (base.HEAD_NOSE - base.HEAD_BACK) * 0.74
HEAD = [(s, (w * (1.0 if s < 0.5 else 0.88), a * (1.02 if s < 0.5 else 0.92), b * (0.94 if s < 0.5 else 0.80), br, j))
        for s, (w, a, b, br, j) in base.HEAD]


def spotted(m, level):
    warped(base_body, young)(m, level)
    BV, BT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    rng = np.random.default_rng(5)
    at = [("top", 0.10, z) for z in np.arange(-0.52, 0.95, 0.20 if level == 0 else 0.36)]
    at += [("side", y, z + (0.10 if y < 1.8 else 0.0)) for y in (1.90, 1.68)
           for z in np.arange(-0.40, 0.85, 0.22 if level == 0 else 0.40)]
    for kind, a, z in at:
        a, z = a + rng.uniform(-0.02, 0.02), z + rng.uniform(-0.03, 0.03)
        for side in (-1, 1):
            hit = (surface_hit(BV, BT, np.array([side * a, 4.0, z]), -UP) if kind == "top"
                   else surface_hit(BV, BT, np.array([side * 2.0, a, z]), np.array([-1.0 * side, 0.0, 0.0])))
            if hit[0] is None:
                continue
            c, n = hit
            t1 = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])
            t2 = unit(np.cross(n, t1))
            ring = np.array([c + n * 0.008 + t1 * 0.055 * math.cos(q) + t2 * 0.038 * math.sin(q)
                             for q in np.arange(4) * math.pi / 2])
            skin(m, [ring], lambda *_: SPOT, start=c - n * 0.025, end="flat")


base_body = base.body
SWAP = dict(
    hind.SWAP, HEAD=HEAD, HEAD_BACK=BACK, HEAD_NOSE=NOSE,
    body=spotted, neck=warped(base.neck, young), leg=warped(base.leg, young), tail=warped(base.tail, young),
    ear=ears_by(base.ear, 1.15), seat_eye=eyes_by(base.seat_eye, 1.35),
    COAT=rgb(164, 112, 72), COAT_TOP=rgb(176, 122, 80), COAT_DARK=rgb(134, 92, 62), MANE=rgb(176, 136, 98),
    CREST=rgb(158, 108, 72), FACE=rgb(152, 106, 72),
    BONES=warped_bones(base.BONES, young),
)
BONES = SWAP["BONES"]
FEED = {"feed_head": -0.3, "feed_crouch": 0.24, "feed_neck": 1.7}


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, antlers=False, rest=rest)

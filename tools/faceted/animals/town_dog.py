"""A town's dog: the coyote (coyote.py) as a farm collie, black with a white
blaze, bib, feet and tail tip, tan cheeks. There is no sheet. The coyote's body and
legs carry over; the muzzle is shorter and deeper, the ears stand and fold
over forward, and the tail is carried up in a curve."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import coyote as base  # noqa: E402
import kit  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, poly, rgb, skin, smooth, unit  # noqa: E402,F401

NAME = "town_dog"
TITLE = "Town dog (collie)"
GAME_CREATURE = "town_dog"
SCALE = 0.86  # 0.53 m at the shoulder
HEAD_FOCUS = (0.0, 0.72 * SCALE, -0.52 * SCALE)
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS

BLACK = rgb(44, 40, 40)
BLACK_TOP = rgb(58, 52, 50)
WHITE = rgb(232, 228, 218)
TAN = rgb(176, 116, 68)

# the coyote's slices with a fuller forehead, a stop and a blunter muzzle, 2 cm shorter
FACE_ROWS = [
    (-0.385, 0.752, 0.600, (0.050, 0.748), (0.080, 0.715), (0.088, 0.675), (0.080, 0.635), (0.045, 0.606)),
    (-0.450, 0.788, 0.574, (0.056, 0.784), (0.094, 0.726), (0.102, 0.682), (0.100, 0.632), (0.060, 0.578)),
    (-0.505, 0.780, 0.574, (0.052, 0.774), (0.084, 0.722), (0.092, 0.680), (0.088, 0.630), (0.054, 0.578)),
    (-0.545, 0.738, 0.572, (0.034, 0.732), (0.060, 0.700), (0.070, 0.668), (0.068, 0.626), (0.044, 0.577)),
    (-0.578, 0.700, 0.572, (0.027, 0.695), (0.044, 0.676), (0.050, 0.650), (0.051, 0.615), (0.036, 0.577)),
    (-0.622, 0.680, 0.578, (0.025, 0.676), (0.037, 0.662), (0.041, 0.638), (0.040, 0.610), (0.028, 0.582)),
    (-0.645, 0.668, 0.590, (0.019, 0.665), (0.027, 0.655), (0.028, 0.636), (0.024, 0.610), (0.015, 0.594)),
]

TAIL = [
    ((0.0, 0.55, 0.29), 0.034),
    ((0.0, 0.565, 0.345), 0.040),
    ((0.0, 0.60, 0.40), 0.050),
    ((0.0, 0.66, 0.445), 0.056),
    ((0.0, 0.735, 0.46), 0.050),
    ((0.0, 0.795, 0.44), 0.034),
]
TAIL_TIP = (0.0, 0.835, 0.405)


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(BLACK, BLACK_TOP, 0.5 + 0.5 * hash3(np.asarray(c) * 9.0))
    if y < 0.37 + 0.02 * hash3(np.asarray(c) * 31.0):  # the belly
        col = mix(WHITE, TAN, 0.10)
    return mix(col, WHITE, smooth(-0.27, -0.31, z) * smooth(0.60, 0.54, y))  # the white bib


def ear(m, level, side):
    """A drop ear: up and out from the crown's corner, folded, and hanging beside the head."""
    s3 = np.array([side, 1.0, 1.0])
    path = [np.array(p) for p in ((0.050, 0.748, -0.425), (0.076, 0.790, -0.432), (0.106, 0.796, -0.446), (0.126, 0.758, -0.460))]
    half = (0.040, 0.046, 0.044, 0.032)
    if level:
        path, half = [path[i] for i in (0, 2, 3)], (0.040, 0.044, 0.030)
    rings = []
    for k, (p, w) in enumerate(zip(path, half)):
        t = unit(path[min(k + 1, len(path) - 1)] - path[max(k - 1, 0)])
        across = unit(np.array([0.22, 0.0, -0.97]))
        across = unit(across - t * (across @ t))
        n = unit(np.cross(t, across))
        rings.append(np.array([(p + across * a * w + n * b * 0.010) * s3 for a, b in ((1, 0), (0, 1), (-1, 0), (0, -1))]))
    fit, kit.RING_FIT = kit.RING_FIT, False
    skin(m, rings, lambda c, i, j: mix(base.EAR_BACK, base.COAT_TOP, 0.4 + 0.4 * hash3(np.asarray(c) * 17.0)), start="flat",
         end=np.array([0.134, 0.700, -0.478]) * s3)
    kit.RING_FIT = fit


def tail(m, level):
    rows = [TAIL[i] for i in (range(6) if level == 0 else (0, 2, 3, 5))]
    path = [np.array(p) for p, _ in rows]
    sides = 6 if level == 0 else 4
    rings = [place(p, u, v, poly(sides, w, w * 1.1, 0.5)) for p, (t, u, v), (_, w) in zip(path, path_frames(path, flip_up=False), rows)]
    skin(m, rings, lambda c, *_: WHITE if c[1] > 0.765 else mix(base.COAT, base.COAT_TOP, 0.4), start="flat", end=TAIL_TIP,
         jitter=0.004 if level == 0 else 0.0, seed=7)


COLOURS = dict(COAT=BLACK, COAT_TOP=BLACK_TOP, SADDLE=BLACK, CREAM=WHITE, COAT_DARK=BLACK, LEG=mix(BLACK, WHITE, 0.0), PAW=WHITE,
               CROWN=mix(BLACK, BLACK_TOP, 0.5), MUZZLE=WHITE, BAND=BLACK_TOP, EAR_BACK=BLACK, TAIL_TIP=WHITE)
ACCENTS = [base.NOSE, base.LID, base.EYE]
TAILBONE = ("tail", "body", (0.0, 0.555, 0.30), 0.04)
SWAP = dict(COLOURS, SCALE=SCALE, FACE_ROWS=FACE_ROWS, body_colour=body_colour, ear=ear, tail=tail,
            patch=lambda c, scale, seed=0.0: 0.15 * hash3(np.asarray(c) * scale + seed),
            BONES=[TAILBONE if b[0] == "tail" else b for b in base.BONES])
BONES = SWAP["BONES"]


def build(level=0, head_turn=22.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, rest)

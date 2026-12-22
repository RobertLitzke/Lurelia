"""A town's hen: the Gambel's quail (gambels_quail.py) as a russet farmyard hen,
twice the size, with a longer neck, a tail carried up in a fan, a red comb where the
quail has its plume, a red face and wattles. No sheet."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gambels_quail as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, mix, path_frames, place, rgb, skin  # noqa: E402

NAME = "town_hen"
TITLE = "Hen"
GAME_CREATURE = "town_hen"
K = 2.0
SCALE = base.SCALE * K
VOX_FLOOR = base.VOX_FLOOR * K
RANGES, TAGS, JOINTS, CARRY = base.RANGES, base.TAGS, base.JOINTS, base.CARRY
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
EYE = base.EYE
RED = rgb(196, 44, 36)
RED_DARK = rgb(158, 32, 30)
RUSSET, RUSSET_DARK, GOLD = rgb(166, 92, 48), rgb(120, 60, 34), rgb(204, 138, 74)
TAIL_DARK = rgb(70, 46, 38)
ACCENTS = [EYE, RED, RED_DARK]

UP_BY = 0.062  # the head above the quail's
LIFT = np.array([0.0, UP_BY, -0.004])
NECK = [  # y, middle z, front, back, half-width: full at the breast, narrowing up to the head
    (0.150, -0.070, 0.044, 0.030, 0.040),
    (0.205, -0.090, 0.046, 0.040, 0.052),
    (0.255, -0.102, 0.036, 0.036, 0.040),
    (0.322, -0.104, 0.027, 0.034, 0.030),
]
HEAD = [(s, (w * 0.90, a * 0.86, b * 0.90, br)) for s, (w, a, b, br) in base.HEAD]
BILL_PATH = [(z - 0.004, y + UP_BY, w, h) for z, y, w, h in base.BILL_PATH]
TAIL = [  # up and back from the rump, deep and narrow
    (0.074, 0.196, 0.030, 0.034),
    (0.106, 0.236, 0.027, 0.044),
    (0.134, 0.284, 0.022, 0.046),
    (0.156, 0.332, 0.010, 0.022),
]
BODY = [(z, top + 0.004 + 0.016 * max(0.0, min(1.0, (z + 0.02) / 0.09)), bot, w) for z, top, bot, w in base.BODY]
LEG = [(0.100, 0.028, 0.012, 0.020), (0.064, 0.032, 0.014, 0.0085), (0.034, 0.034, 0.004, 0.0062), (0.012, 0.036, -0.006, 0.0060)]
COMB = [  # (z, y, half-depth) back to front along the crown
    (-0.078, 0.346, 0.006),
    (-0.092, 0.362, 0.015),
    (-0.106, 0.366, 0.011),
    (-0.118, 0.367, 0.017),
    (-0.130, 0.359, 0.011),
    (-0.142, 0.346, 0.010),
]
WATTLE = [(0.306, 0.004), (0.294, 0.0085), (0.282, 0.0095)]  # y, half-width, below the bill


def feather(c, seed, a=RUSSET, b=RUSSET_DARK):
    return mix(a, b, 0.75 * base.tone(c, seed))


def body_colour(c, i, j):
    if c[1] < 0.115:
        return feather(c, 17.0, GOLD, RUSSET)
    return feather(c, 23.0)


def neck_colour(c, i, j):  # the hackle, golden and streaked
    return feather(c, 27.0, base.BUFF, base.CHESTNUT)


def head_colour(c, i, j):
    s, dy = base.head_s_dy(c)
    if s > 0.22 and dy < 0.018:
        return RED if base.tone(c, 9.0) > 0.3 else RED_DARK
    return feather(c, 29.0, base.BUFF, base.CHESTNUT)


def tail_colour(c, *_):
    return mix(base.TAIL_COL, base.GREY_DARK, base.tone(c, 29.0))


def comb(m, level):
    """The comb over the crown, saw-edged, and a wattle each side under the bill."""
    c = base.PLUME if level == 0 else [base.PLUME[i] for i in (0, 1, 3, 5)]
    path = [np.array([0.0, y, z]) for z, y, _ in c]
    rings = [np.array([p + np.array([0.0, h, 0.0]), p + np.array([0.0065, -0.012, 0.0]), p + np.array([-0.0065, -0.012, 0.0])])
             for p, (_, _, h) in zip(path, c)]
    skin(m, rings, lambda q, *_: RED if q[1] < 0.372 else RED_DARK, start="flat", end="flat")
    for side in (-1, 1):
        rows = WATTLE if level == 0 else WATTLE[::2]
        rings = [np.array([(side * 0.010 + x * 0.6, y, -0.140 + z) for x, z in ((0.006, 0.0), (0.0, w), (-0.006, 0.0), (0.0, -w))]) for y, w in rows]
        skin(m, rings, lambda *_: RED, start="flat", end=np.array([side * 0.010, 0.270, -0.139]))


NAMES = dict(
    SCALE=SCALE, VOX_FLOOR=VOX_FLOOR, BODY=BODY, NECK=NECK, HEAD=HEAD, HEAD_BACK=base.HEAD_BACK + LIFT, HEAD_NOSE=base.HEAD_NOSE + LIFT,
    BILL_PATH=BILL_PATH, BILL_TIP=base.BILL_TIP + LIFT, TAIL=TAIL, TAIL_ROUND=0.004, LEG=LEG, LEG_FEATHER=0.070,
    TOES=[(a, ln * 1.05) for a, ln in base.TOES], PLUME=COMB, plume=comb, HEAD_JOINT=(0.0, 0.180, -0.078),
    BUFF=GOLD, CHESTNUT=RUSSET, BACK=RUSSET_DARK, GREY_DARK=TAIL_DARK, TAIL_COL=RUSSET_DARK, LEGS=rgb(206, 160, 74), CLAW=rgb(150, 116, 70),
    WING_COL=rgb(156, 84, 44), WING_DARK=rgb(104, 54, 34), WING_EDGE=GOLD, UNDER=rgb(176, 122, 80), BILL=rgb(204, 162, 92), BILL_RIDGE=rgb(176, 130, 70),
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, tail_colour=tail_colour,
)
HEAD_BACK, HEAD_NOSE = NAMES["HEAD_BACK"], NAMES["HEAD_NOSE"]
HEAD_FOCUS = tuple((HEAD_BACK + np.array([0.0, base.FLOOR, -0.034])) * SCALE)
BONES, WING_FOLD = swapped(base, NAMES, lambda: base._rig(base, base._shape(base)))
FEED = dict(base.FEED, feed_head=1.75)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s + np.array([0.0, base.FLOOR, 0.0])


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

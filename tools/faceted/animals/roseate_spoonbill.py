"""Roseate spoonbill: the sandhill crane (sandhill_crane.py) as a form, after the
library entry's notes and colours (no sheet): a pink wader, the neck and
upper breast white flushed pink, a crimson shoulder on the folded wing and the
leading edge of the spread one, a tawny-pink tail, a long flat bill widening
to a spoon at the tip, a bare greenish-buff face, red eyes, dark red legs.

Built through `_form.swapped` on the crane, with its colour functions, bill
and rear body swapped. A spoonbill stands lower than a crane on a shorter
neck, so the built mesh is warped by tag (`warp`): the legs are shortened by
LEG_K, everything on them comes down by the hip's drop, and the neck between
its base in the chest and the head is shortened by NECK_K, the head coming
down with it. The joints go through the same warp. The library spoonbill has
its own rig with the crane's bones (body, neck, head, two-bone wings, tail,
legs); the crane's flight numbers (FEED) lay its neck straight out ahead.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sandhill_crane as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

NAME = "roseate_spoonbill"
TITLE = "Roseate spoonbill"
GAME_CREATURE = "roseate_spoonbill"
K = 0.86  # the voxel spoonbill (at its entry's 0.8) is 0.95 m long and 0.82 m tall
SCALE = base.SCALE * K
FEED = base.FEED
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD

# ---------------------------------------------------------------- the warp
HIP_Y = float(base.HIP[1])
LEG_K = 0.80           # legs this share of the crane's
DROP = HIP_Y * (1 - LEG_K)
NECK_LO, NECK_HI = 0.69, 1.05  # the stretch of neck that shortens
NECK_K = 0.72


def neck_y(y):
    """The neck and head's height after the warp, continuous along the neck."""
    if y <= NECK_LO:
        return y - DROP
    if y <= NECK_HI:
        return NECK_LO - DROP + (y - NECK_LO) * NECK_K
    return y - DROP - (NECK_HI - NECK_LO) * (1 - NECK_K)


def warp_point(p, tag):
    p = np.array(p, float)
    t = tag.split(":")[0]
    if t.startswith("leg"):
        p[1] = p[1] * LEG_K
    elif t.startswith("neck") or t.startswith("head"):
        p[1] = neck_y(p[1])
    else:
        p[1] = p[1] - DROP
    return p


def warp(V, tags):
    return np.array([warp_point(v, t) for v, t in zip(V, tags)])


HEAD_BACK = warp_point(base.HEAD_BACK, "head")
HEAD_NOSE = warp_point(base.HEAD_NOSE, "head")
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_FOCUS = tuple(warp_point((0.0, 1.05, -0.36), "head") * SCALE)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


BONES = [(b, p, tuple(warp_point(j, b)), bl * K) for b, p, j, bl in base.BONES]

# ---------------------------------------------------------------- colours
PINK = rgb(226, 132, 150)
PINK_DARK = rgb(204, 108, 128)
PINK_PALE = rgb(244, 196, 204)
WHITE = rgb(246, 238, 236)
CRIMSON = rgb(196, 48, 76)
CRIMSON_DARK = rgb(160, 36, 60)
TAWNY = rgb(224, 150, 110)
FACE = rgb(196, 192, 140)
BILL = rgb(196, 180, 140)
BILL_DARK = rgb(160, 146, 112)
LEGS = rgb(150, 62, 70)
LEGS_LIGHT = rgb(178, 84, 90)
EYE = rgb(12, 10, 10)
IRIS = rgb(200, 40, 36)
ACCENTS = [EYE, IRIS, CRIMSON]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def shoulder(c):
    """The crimson lesser coverts at the front of the folded wing (rest frame, before the warp)."""
    return -0.17 < c[2] < -0.08 and 0.64 < c[1] < 0.80 and abs(c[0]) > 0.08


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < base.wing_front(y):  # the breast: pale, pinker lower down
        return mix(PINK_PALE, PINK, 0.25 + 0.35 * tone(c, 21.0))
    if shoulder(c):
        return mix(CRIMSON, CRIMSON_DARK, 0.4 * tone(c, 21.0))
    if z > 0.26 and y > 0.56:  # the tawny-pink upper tail coverts
        return mix(TAWNY, PINK, 0.4 * tone(c, 19.0))
    return mix(PINK, PINK_DARK, 0.5 * tone(c, 17.0))


def neck_colour(c):
    return mix(WHITE, PINK_PALE, 0.3 + 0.4 * tone(c, 19.0))


def head_colour(c):
    s = base.head_s(c)
    if s > 0.40:  # the bare face
        return mix(FACE, rgb(176, 170, 120), 0.4 * tone(c, 23.0))
    return mix(WHITE, PINK_PALE, 0.3 * tone(c, 23.0))


def wing_colour(c, top, f=0.0):
    if not top:
        return mix(PINK, PINK_PALE, 0.4 * tone(c, 11.0))
    x = abs(c[0])
    if f < 0.2 and x < base.WRIST_X * 0.9:  # the crimson leading edge of the arm
        return mix(CRIMSON, CRIMSON_DARK, 0.4 * tone(c, 11.0))
    if x > base.WRIST_X * 1.02:  # the paler primaries
        return mix(PINK_PALE, PINK, 0.4 * tone(c, 11.0))
    return mix(PINK, PINK_DARK, 0.5 * tone(c, 11.0))


# the rear of the body: a spoonbill has no crane's bustle
BODY = [r for r in base.BODY[:8]] + [
    (0.305, 0.568, 0.100, 0.110, 0.118),
    (0.365, 0.545, 0.070, 0.075, 0.084),
    (0.412, 0.530, 0.032, 0.032, 0.042),
]

# the spoon: a long flat bill, a thin lens in section, widening at the end
# into a round spatula about three times the middle's width, seen from above
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.392, 1.098, 0.022, 0.022),
    (-0.440, 1.085, 0.016, 0.009),
    (-0.500, 1.068, 0.015, 0.006),
    (-0.548, 1.058, 0.024, 0.0055),
    (-0.585, 1.051, 0.040, 0.0055),
    (-0.615, 1.046, 0.046, 0.0055),
    (-0.640, 1.042, 0.040, 0.005),
    (-0.656, 1.040, 0.026, 0.0045),
]
BILL_TIP = np.array([0.0, 1.039, -0.663])
BILL_FAR = (0, 2, 5, 7)
TAIL_COL = TAWNY

SWAPS = dict(
    SCALE=SCALE, GREY=PINK_PALE, GREY_LIGHT=PINK_PALE, GREY_SHADE=PINK_DARK, BROWN=PINK_DARK, COVERT=PINK,
    FEATHER=PINK_DARK, FEATHER_DARK=rgb(176, 90, 108), UNDERWING=PINK, WHITE=WHITE, RED=FACE, RED_DARK=FACE,
    BILL=BILL, BILL_RIDGE=rgb(214, 202, 170), LEG_COL=LEGS, LEG_LIGHT=LEGS_LIGHT, CLAW=rgb(60, 30, 30),
    EYE=EYE, IRIS=IRIS, ACCENTS=ACCENTS, TAIL_COL=TAIL_COL,
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, wing_colour=wing_colour,
    bustle=lambda c: False, feather_tone=lambda c, step=0.06: 0.5 * tone(c, 13.0),
    BODY=BODY, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, BILL_FAR=BILL_FAR,
)


def build(level=0, head_turn=0.0, rest=False, wings="spread", stance=False):
    V, T, C = swapped(base, SWAPS, base.build, level, head_turn=head_turn, rest=rest, wings=wings, stance=stance)
    V = warp(V / SCALE, base.TAGS) * SCALE
    for b in list(base.JOINTS):
        base.JOINTS[b] = warp_point(base.JOINTS[b] / SCALE, b) * SCALE
    return V, T, C


def build_folded(level=0):
    V, T, C, tags = swapped(base, SWAPS, base.build_folded, level)
    return warp(V / SCALE, tags) * SCALE, T, C, tags


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)

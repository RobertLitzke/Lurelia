"""Kingfisher: the sparrow (sparrow.py, the spotted towhee) made over as a
kingfisher, after the library entry's notes and colours ("a flash of electric
blue with an orange breast ... big head, long dagger bill, short neck, stubby
tail, short wings, white throat and neck spot, orange cheek stripe"). No sheet.

Built through `_form.swapped`: the sparrow's part functions look their tables,
colours and shapes up as globals. The changes:

- a head a quarter larger in every row, on the same axis, and a long black
  dagger of a bill (`BILL_PATH`), about a quarter of the bird's length;
- a short stubby tail, short rounded wings (`SPAN_K` 1.0);
- tiny red legs: the feet end FOOT_Y up the sparrow's frame, and `leg` here
  puts the toes there. FLOOR (the voxel kingfisher's 14 voxels of 5.4 mm, its
  perch height) is less FOOT_Y, so the feet still land on the rig's floor;
- painted by position: an azure back stripe down the spine, blue crown with
  paler speckles, blue wings and tail, an orange breast and belly, an orange
  stripe from the bill's base back under the eye, a white throat and a white
  spot on the side of the neck behind the cheek.

The library kingfisher is `like: sparrow` with its own rig: the sparrow's bones
(no neck), `fly_tip` 0.3. The sparrow's FEED (fly_tip 0.52, feed_head 1.48)
carries over: the head joint is low in the chest, so the bill reaches down.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, path_frames, place, poly, skin, UP  # noqa: E402

NAME = "kingfisher"
TITLE = "Kingfisher"
GAME_CREATURE = "kingfisher"
K = 0.80
SCALE = base.SCALE * K
ORGANIC = base.ORGANIC
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
CARRY = base.CARRY
FEED = dict(base.FEED)
FOOT_Y = 0.045  # the feet's height in the sparrow's frame: short legs
FLOOR = 14 * 0.0054 / SCALE - FOOT_Y
HEAD_FOCUS = tuple(np.array([0.0, 0.245 + FLOOR, -0.11]) * SCALE)
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


BLUE = rgb(40, 122, 182)
BLUE_DARK = rgb(30, 92, 150)
AZURE = rgb(70, 186, 220)
ORANGE = rgb(222, 120, 52)
ORANGE_DARK = rgb(190, 96, 40)
WHITE = rgb(240, 236, 228)
WHITE_SHADE = rgb(214, 210, 202)
BILL = rgb(24, 22, 24)
LEGS = rgb(225, 90, 50)
EYE = base.EYE
IRIS = rgb(30, 24, 22)
ACCENTS = [EYE, IRIS]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def blue(c, seed=23.0):
    return mix(BLUE, BLUE_DARK, 0.6 * tone(c, seed))


def neck_mid_z(y):
    return float(np.interp(y, [r[0] for r in base.NECK], [r[1] for r in base.NECK]))


def body_colour(c, i, j):
    z, y, x = c[2], c[1], abs(c[0])
    if y > base.spine_at(z)[1] + 0.008 and c[2] > neck_mid_z(c[1]):
        if x < 0.012 and z > -0.06:  # the azure stripe down the back to the rump
            return mix(AZURE, rgb(110, 210, 236), 0.4 * tone(c, 19.0))
        return blue(c)
    if z < -0.105 and y > 0.150:  # the white throat running down into the breast
        return mix(WHITE, WHITE_SHADE, 0.4 * tone(c, 37.0))
    return mix(ORANGE, ORANGE_DARK, 0.5 * tone(c, 37.0))


def neck_colour(c, i, j):
    if c[2] < neck_mid_z(c[1]):
        return mix(WHITE, WHITE_SHADE, 0.4 * tone(c, 27.0)) if c[1] > 0.200 else mix(ORANGE, ORANGE_DARK, 0.4 * tone(c, 27.0))
    if c[1] > 0.205 and abs(c[0]) > 0.030:  # the white spot on the side of the neck
        return mix(WHITE, WHITE_SHADE, 0.3)
    return blue(c, 27.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    dy = c[1] - base.head_at(s)[1]
    x = abs(c[0])
    if dy < -0.020 and s > 0.15:  # the white chin and throat
        return mix(WHITE, WHITE_SHADE, 0.4 * tone(c, 29.0))
    if -0.012 < dy < 0.006 and s > 0.30 and x > 0.020:  # the orange stripe from the bill back under the eye
        return mix(ORANGE, ORANGE_DARK, 0.4 * tone(c, 29.0))
    if s < 0.22 and -0.020 < dy < 0.004 and x > 0.030:  # the white neck spot behind the cheek
        return mix(WHITE, WHITE_SHADE, 0.3 * tone(c, 29.0))
    if dy > 0.016 and tone(c, 61.0) > 0.70:  # pale blue speckles on the crown
        return mix(AZURE, BLUE, 0.3)
    return blue(c, 29.0)


def tail_colour(c, *_):
    return mix(BLUE_DARK, BLUE, 0.4 * tone(c, 29.0))


def upper_colour(c, f):
    x = abs(c[0])
    if x < base.HAND_X and f < 0.5 and tone(c, 13.0) > 0.72:  # pale blue spots on the coverts
        return mix(AZURE, BLUE, 0.4)
    if x > base.HAND_X:  # the darker flight feathers
        return mix(BLUE_DARK, rgb(26, 54, 80), 0.5 * tone(c, 13.0))
    return blue(c, 13.0)


def lower_colour(c):
    return mix(rgb(226, 168, 124), ORANGE, 0.4 * tone(c, 13.0))  # the pale orange-buff underwing


def folded_colour(c, outer, j, n):
    if not outer:
        return BLUE_DARK
    if c[2] > 0.040:  # the primaries over the tail
        return mix(BLUE_DARK, rgb(26, 54, 80), 0.5 * tone(c, 11.0))
    if tone(c, 11.0) > 0.75:
        return mix(AZURE, BLUE, 0.4)
    return blue(c, 11.0)


# The head a quarter larger in every row; the bill a long dagger.
HEAD = [(s, (w * 1.25, a * 1.25, b * 1.2, br)) for s, (w, a, b, br) in base.HEAD]
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.131, 0.2390, 0.0130, 0.0175),
    (-0.155, 0.2370, 0.0100, 0.0135),
    (-0.180, 0.2345, 0.0070, 0.0095),
    (-0.205, 0.2320, 0.0042, 0.0058),
]
BILL_TIP = np.array([0.0, 0.2300, -0.226])
TAIL = [  # z, y, half-width, half-thickness: a short stub
    (0.085, 0.112, 0.018, 0.010),
    (0.100, 0.107, 0.019, 0.0065),
    (0.115, 0.102, 0.020, 0.0045),
    (0.130, 0.097, 0.021, 0.0035),
]  # four rows: the sparrow's far level picks 0, 2, 3
TAIL_ROUND = 0.004
FOLD_TIP = np.array([0.014, 0.112, 0.118])
LEG = [  # y, x, z, radius: a stub of a leg below the feathered thigh
    (0.088, 0.018, 0.010, 0.012),
    (0.064, 0.020, 0.006, 0.0050),
    (FOOT_Y, 0.022, -0.002, 0.0044),
]
LEG_FEATHER = 0.070
TOES = [(-0.40, 0.022), (0.0, 0.028), (0.38, 0.020), (math.pi, 0.014)]


def leg(m, level, side):
    """The sparrow's leg with the toes at the foot's height (it puts them at
    5 mm), and orange-red throughout below the orange thigh."""
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    foot = path[-1]
    skin(m, rings, lambda c, i, j: mix(ORANGE, ORANGE_DARK, 0.4) if c[1] > LEG_FEATHER else LEGS,
         start=path[0] + UP * 0.012, end=foot - UP * 0.004)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        b0 = np.array([foot[0], FOOT_Y - 0.002, foot[2]])
        p0 = b0 + d * 0.003
        tipp = b0 + d * ln - UP * 0.003
        t, u, v = path_frames([p0, tipp], lateral=UP)[0]
        ring = place(p0, u, v, poly(3, 0.0032, 0.0032, math.pi / 2))
        skin(m, [ring], lambda *_: LEGS, start="flat", end=tipp)


SWAPS = dict(
    INK=BLUE_DARK, SLATE=BLUE, BUFF=ORANGE, RUF_DARK=ORANGE_DARK, BILL=BILL, BILL_RIDGE=rgb(60, 58, 62),
    LEGS=LEGS, CLAW=rgb(120, 50, 30), IRIS=IRIS, SPOTS=[], SCALE=SCALE, FLOOR=FLOOR,
    HEAD=HEAD, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, TAIL=TAIL, TAIL_ROUND=TAIL_ROUND, FOLD_TIP=FOLD_TIP,
    LEG=LEG, LEG_FEATHER=LEG_FEATHER, TOES=TOES, leg=leg, SPAN_K=1.0,
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, tail_colour=tail_colour,
    upper_colour=upper_colour, lower_colour=lower_colour, folded_colour=folded_colour,
)
# the wrist (and so the tip bones) at this span; blends at this scale
BONES = swapped(base, SWAPS, lambda: [(b, p, (tuple(base.wrist(-1 if b[5] == "l" else 1)) if b.endswith("_tip") else j),
                                       L * K) for b, p, j, L in base.BONES])
SWAPS["BONES"] = BONES
WING_FOLD = swapped(base, SWAPS, base.fold_angles)
SWAPS["WING_FOLD"] = WING_FOLD


def build(*a, **k):
    return swapped(base, SWAPS, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAPS, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)

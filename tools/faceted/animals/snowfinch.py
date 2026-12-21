"""Snowfinch: the sparrow (sparrow.py, the spotted towhee) recoloured for the
library's `snowfinch` ("a sparrow-sized bird of the scree with a grey head and
wings flashing white"; head 130,132,138, body 150,130,110, breast 228,224,216,
wing 238,238,236, tail 236,236,234).

Painted by position, as a real white-winged snowfinch: grey head and nape, a
black chin and throat, a warm brown back, white underparts, wings white from
the shoulder to the wrist with black primaries (the flash when it flies, a
white panel on the folded wing), a white tail with black middle feathers, black
bill and legs. The towhee's white wing spots are left off. The entry has no
scale, so it is the sparrow's size.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "snowfinch"
TITLE = "Snowfinch"
GAME_CREATURE = "snowfinch"
K = 1.0  # the entry's scale against the sparrow
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY = base.CARRY
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
# for views.py's eye.png: the eye as built, the floor lift included
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s

GREY = rgb(130, 132, 138)
GREY_DARK = rgb(108, 110, 118)
BROWN = rgb(150, 130, 110)
BROWN_DARK = rgb(112, 94, 76)
WHITE = rgb(236, 234, 228)
WHITE_SHADE = rgb(212, 210, 204)
BLACK = rgb(30, 30, 34)
EYE = base.EYE
IRIS = rgb(52, 38, 30)
ACCENTS = [EYE, IRIS]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def white(c, seed=37.0):
    return mix(WHITE, WHITE_SHADE, 0.6 * tone(c, seed))


def neck_front(c):
    ys = [r[0] for r in base.NECK]
    return c[2] < float(np.interp(c[1], ys, [r[1] for r in base.NECK]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = y > base.spine_at(z)[1] + 0.008
    if back and z > -0.080:  # the brown back
        return mix(BROWN, BROWN_DARK, 0.5 * tone(c, 23.0))
    if back or y > base.hood_y(z) + 0.02 and z < -0.10:  # the grey nape over the shoulders
        return mix(GREY, GREY_DARK, 0.5 * tone(c, 23.0))
    return white(c)


def neck_colour(c, i, j):
    if neck_front(c):
        return mix(BLACK, GREY_DARK, 0.25 * tone(c, 27.0)) if c[1] > 0.205 else white(c)  # the black chin
    return mix(GREY, GREY_DARK, 0.5 * tone(c, 27.0))


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    dy = c[1] - base.head_at(s)[1]
    if dy < -0.018 and abs(c[0]) < 0.026:  # the black chin and throat
        return mix(BLACK, GREY_DARK, 0.2 * tone(c, 29.0))
    if s > 0.80 and -0.008 < dy < 0.006:  # the dark lores
        return GREY_DARK
    return mix(GREY, GREY_DARK, 0.45 * tone(c, 29.0))


def tail_colour(c, *_):
    zs = [t[0] for t in base.TAIL]
    w = float(np.interp(c[2], zs, [t[2] for t in base.TAIL]))
    if abs(c[0]) / w < 0.32 or c[2] < 0.100:  # the black middle feathers and the root
        return mix(BLACK, GREY_DARK, 0.3 * tone(c, 29.0))
    return white(c, 29.0)


def upper_colour(c, f):
    x = abs(c[0])
    if x < 0.055 and f < 0.5:  # the brown scapulars by the body
        return mix(BROWN, BROWN_DARK, 0.4 * tone(c, 13.0))
    if x < base.HAND_X + 0.012 or f < 0.22 and x < base.HAND_X + 0.04:  # white to the wrist and the primaries' bases
        return white(c, 13.0)
    return mix(BLACK, GREY_DARK, 0.3 * tone(c, 13.0))


def lower_colour(c):
    return white(c, 13.0)


def folded_colour(c, outer, j, n):
    if not outer:
        return BLACK
    if c[2] > 0.065:  # the black primaries over the tail
        return mix(BLACK, GREY_DARK, 0.3 * tone(c, 11.0))
    if j == 0 and c[2] < 0.03:  # the brown scapulars along the top
        return mix(BROWN, BROWN_DARK, 0.4 * tone(c, 11.0))
    return white(c, 11.0)  # the white panel of coverts and secondaries


COLOURS = dict(
    INK=BLACK, SLATE=GREY_DARK, BUFF=WHITE, RUF_DARK=WHITE_SHADE, BILL=rgb(36, 36, 40), BILL_RIDGE=rgb(80, 82, 90),
    LEGS=rgb(40, 38, 40), CLAW=rgb(30, 28, 28), IRIS=IRIS, SPOTS=[],
)
SWAPS = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour,
             tail_colour=tail_colour, upper_colour=upper_colour, lower_colour=lower_colour,
             folded_colour=folded_colour)


def build(*a, **k):
    return swapped(base, SWAPS, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAPS, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

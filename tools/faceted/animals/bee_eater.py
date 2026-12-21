"""European bee-eater: the sparrow (sparrow.py, the spotted towhee) reshaped
and recoloured through `_form.swapped`, with no sheet (2026-12-18), for the
library's `bee_eater` (`like` sparrow at 1.1): a chestnut crown and mantle,
golden scapulars, a black mask through the eye, a yellow throat over a thin
black collar, a turquoise breast and belly, green-blue wings with chestnut
coverts, a green tail with its two middle feathers drawn out into pins (a
thin strip tagged `tail`), and a long, slender, slightly decurved black bill.
K 1.0 of the sparrow's size; the bill and pins bring its length to the voxel's."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, rgb, skin  # noqa: E402

NAME = "bee_eater"
TITLE = "European bee-eater"
GAME_CREATURE = "bee_eater"
K = 0.98
FLOOR = 0.0770 / (base.SCALE * K)  # the voxel bee-eater's lowest voxel, before SCALE
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array([0.0, 0.245 + FLOOR, -0.10]) * SCALE)
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY, RANGES, TAGS, JOINTS = base.CARRY, base.RANGES, base.TAGS, base.JOINTS
FEED, WING_FOLD = base.FEED, base.WING_FOLD
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
EYE = base.EYE
YELLOW = rgb(244, 214, 40)
TURQ = rgb(40, 170, 190)
ACCENTS = [EYE, YELLOW]

CHESTNUT = rgb(150, 66, 34)
GOLD = rgb(220, 172, 60)
BLACK = rgb(24, 22, 24)
GREEN = rgb(70, 150, 90)
WING_BLUE = rgb(50, 140, 150)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def tone(c, seed):
    return hash3(np.asarray(c) * seed) * 0.5 + 0.5


def body_colour(c, i, j):
    z, y = c[2], c[1]
    mid = base.spine_at(z)[1]
    if y > mid + 0.012:
        if z > 0.02:  # the rump, gold toward the tail
            return mix(GOLD, CHESTNUT, 0.3 * tone(c, 23.0))
        return mix(CHESTNUT, GOLD, 0.25 * tone(c, 23.0))
    if z < -0.095 and y > mid - 0.010:  # the yellow throat's lower edge and the collar
        return BLACK if z > -0.115 else YELLOW
    if z < -0.115:
        return YELLOW
    return mix(TURQ, rgb(80, 190, 200), 0.4 * tone(c, 23.0))


def neck_colour(c, i, j):
    if c[1] > 0.235:
        return CHESTNUT
    return YELLOW if c[2] < -0.112 else BLACK


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    dy = c[1] - base.head_at(s)[1]
    if abs(c[0]) > 0.012 and -0.012 < dy < 0.008 and s > 0.15:  # the black mask
        return BLACK
    if dy > 0.008:
        return CHESTNUT if s < 0.75 else mix(rgb(240, 236, 200), TURQ, 0.3)  # the pale forehead
    return YELLOW


def upper_colour(c, f):
    x = abs(c[0])
    if x < base.HAND_X and f < 0.55:
        return mix(CHESTNUT, GOLD, 0.3 * tone(c, 13.0))
    if f > 0.8:
        return BLACK
    return mix(WING_BLUE, GREEN, 0.5 * tone(c, 13.0))


def lower_colour(c):
    return mix(rgb(200, 170, 110), WING_BLUE, 0.3 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_BLUE
    if c[2] < 0.00 and j < n - 1:
        return mix(CHESTNUT, GOLD, 0.4 * tone(c, 11.0))
    if j == 0:  # the golden scapulars along the top
        return GOLD
    return mix(WING_BLUE, GREEN, 0.5 * tone(c, 11.0))


def tail_colour(c, *_):
    return mix(GREEN, rgb(100, 140, 80), 0.4 * tone(c, 29.0))


BILL_PATH = [
    (-0.131, 0.2390, 0.0085, 0.0100),
    (-0.155, 0.2370, 0.0058, 0.0068),
    (-0.178, 0.2330, 0.0038, 0.0045),
    (-0.198, 0.2270, 0.0022, 0.0026),
]
BILL_TIP = np.array([0.0, 0.2210, -0.214])

PINS = [  # z, y, half-width, half-thickness: the middle tail feathers past the others
    (0.150, 0.090, 0.008, 0.002),
    (0.230, 0.066, 0.006, 0.0015),
    (0.270, 0.055, 0.003, 0.0012),
]
PIN_TIP = (0.292, 0.049)


def pins(m, level):
    path = [np.array([0.0, y, z]) for z, y, *_ in PINS]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring([(0, h), (w, 0.0), (0, -h)])) for p, (t, u, v), (_, _, w, h) in zip(path, fr, PINS)]
    skin(m, rings, lambda c, *_: GREEN, start="flat", end=np.array([0.0, PIN_TIP[1], PIN_TIP[0]]))


_BASE_MARKS = base.marks


def marks():
    return _BASE_MARKS() + [("pins", "tail", pins, ())]


NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, SPOTS=[], BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, marks=marks,
    body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour, upper_colour=upper_colour,
    lower_colour=lower_colour, folded_colour=folded_colour, tail_colour=tail_colour,
    INK=BLACK, BILL=rgb(24, 24, 28), BILL_RIDGE=rgb(44, 44, 50),
    LEGS=rgb(60, 50, 46), CLAW=rgb(30, 26, 24), IRIS=rgb(150, 30, 30),
)


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

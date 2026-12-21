"""Common eider drake: the mallard drake (mallard.py) recoloured for the
library's `eider` ("the drakes white-backed and black-bellied with a green
nape"; body and head 236,234,226, neck 176,206,164, breast 232,214,204, wing
28,28,34, tail 24,24,30, beak 130,150,108, legs 96,112,90; its extra ops turn
the lower body black and the upper wing white).

Painted by position: a white back, upper flanks and a white patch on the rear
flank, black from the lower flank down over the belly to the rump and tail, a
rosy-white breast, a white neck and head with a black cap from the forehead
over the crown and pale green on the nape and the back of the cheeks, an
olive bill. The spread wing is white with black primaries, the speculum band
black along the secondaries; folded, white tertials over the black flank with
black primaries over the rump. The drake mallard's curled tail feathers are
left off. The eider's long sloping wedge of a bill and forehead is a shape
change this form doesn't make. The duck is eider_female.py.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day). The entry has no scale: the mallard's size.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mallard as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, full_ring, hash3, mix, path_frames, place, rgb, skin, split_at  # noqa: E402

NAME = "eider"
TITLE = "Common eider (drake)"
GAME_CREATURE = "eider"
K = 1.0  # the entry's scale against the mallard
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at


# ---------------------------------------------------------------- shape
# Heavier than the mallard: 12% wider, the back 1 cm fuller over the middle,
# the keel deeper.
def _bulk(z, top, bot, w):
    lift = float(np.interp(z, [-0.20, -0.10, 0.10, 0.24], [0.004, 0.010, 0.010, 0.002]))
    drop = float(np.interp(z, [-0.20, -0.10, 0.10, 0.24], [0.004, 0.008, 0.008, 0.0]))
    return (z, top + lift, bot - drop, w * 1.12)


BODY = [_bulk(*r) for r in base.BODY]
NECK_ROWS = [(z, y, w * 1.15, f * 1.12, b * 1.12) for z, y, w, f, b in base.NECK_ROWS]

# The forehead line: from the crown straight down to the bill's tip, which
# the head rows' tops and the bill's ridge both follow.
CROWN = (-0.128, 0.352)  # z, y of the crown's top
FOREHEAD = 0.523  # how far the line drops per metre forward
BILL_END = -0.305


def ridge_y(z):
    return CROWN[1] - (CROWN[0] - z) * FOREHEAD


def _above(s):
    p = base.head_at(s)
    return max(ridge_y(p[2]) - p[1], 0.0) if s > 0.38 else None


HEAD = [  # s, (half-width, above the axis, below it, brow): broad, the crown at the back, no stop
    (0.00, (0.024, 0.040, 0.032, 0.90)),
    (0.16, (0.033, 0.054, 0.046, 0.92)),
    (0.38, (0.037, 0.056, 0.049, 0.96)),
    (0.62, (0.036, _above(0.62), 0.047, 1.00)),
    (0.84, (0.031, _above(0.84), 0.041, 1.00)),
    (1.00, (0.027, _above(1.00), 0.035, 0.98)),
]
EYE_UP = 0.018  # under the sloping forehead, lower than the mallard's 0.030


def gape_y(z):
    return float(np.interp(z, [BILL_END, -0.196], [0.246, 0.262]))


BILL_Z = [-0.196, -0.222, -0.248, -0.272, -0.290]
BILL_W = [0.025, 0.023, 0.020, 0.017, 0.014]
# z, y, half-width, half-depth: the ridge on the forehead line, the gape straight below
BILL_PATH = [(z, (ridge_y(z) + gape_y(z)) / 2, w, (ridge_y(z) - gape_y(z)) / 2) for z, w in zip(BILL_Z, BILL_W)]
BILL_TIP = np.array([0.0, 0.250, BILL_END])
LOBE_TIP = -0.243  # how far forward the feathering's point reaches along the bill's side


def lobe(c):
    """> 0 on the bill where the head's feathering runs forward along its side:
    a point at mid-depth, the culmen and the gape left bare."""
    z, y = c[2], c[1]
    mid = (ridge_y(z) + gape_y(z)) / 2
    d = max((ridge_y(z) - gape_y(z)) / 2, 1e-4)
    v = abs((y - mid) / d - 0.05)
    return (z - (LOBE_TIP + 0.055 * v)) * 20.0  # near-linear across the edge


def lobe_side(c):
    w = float(np.interp(-c[2], [-z for z in BILL_Z[::-1]], BILL_W[::-1]))
    return abs(c[0]) > 0.45 * w


def wedge_bill(feather):
    """The eider's bill as a part function; `feather(c)` colours the lobes."""

    def bill(m, level):
        rows = base.BILL_PATH if level == 0 else [base.BILL_PATH[i] for i in (0, 2, 4)]
        path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
        fr = path_frames(path)
        rings = [place(p, u, v, full_ring(base.bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in
                 zip(path, fr, rows)]
        tmp = Model()
        skin(tmp, rings, lambda *_: base.BILL, start="flat", end=base.BILL_TIP)
        V, T, _ = tmp.arrays()
        if level == 0:
            V, T = split_at(V, T, lobe, 0.0, lobe_side)
        V, T = np.asarray(V, float), np.asarray(T, int)
        nail_z = rows[-1][0] + 0.004
        C = []
        for t in T:
            c = V[t].mean(0)
            if c[2] < nail_z:
                C.append(base.NAIL)
            elif lobe(c) > 0 and lobe_side(c):
                C.append(feather(c))
            else:
                C.append(mix(base.BILL, base.BILL_DARK, 0.15 + 0.3 * hash3(c * 31.0)))
        m.add(V, T, C)

    return bill


SHAPE = dict(BODY=BODY, NECK_ROWS=NECK_ROWS, HEAD=HEAD, EYE_UP=EYE_UP, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP)

WHITE = rgb(236, 234, 226)
WHITE_SHADE = rgb(214, 212, 204)
BLACK = rgb(28, 28, 34)
ROSE = rgb(232, 214, 204)
GREEN = rgb(176, 206, 164)
EYE = base.EYE
LID = rgb(44, 44, 48)
ACCENTS = [EYE, BLACK]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def white(c, seed=23.0):
    return mix(WHITE, WHITE_SHADE, 0.5 * tone(c, seed))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < base.breast_z(y):  # the rosy breast
        return mix(ROSE, WHITE_SHADE, 0.4 * tone(c, 23.0))
    if z > 0.198 or (z > 0.180 and y > 0.16):  # the black rump
        return BLACK
    if y > 0.170:  # the white back and upper flank
        return white(c)
    if z > 0.125 and y > 0.125:  # the white patch on the rear flank
        return white(c)
    return mix(BLACK, rgb(44, 44, 50), 0.5 * tone(c, 23.0))  # the black flank and belly


def neck_colour(c, i, j):
    y = c[1] + (c[2] + 0.128) * 0.35
    if y < 0.214:
        return mix(ROSE, WHITE_SHADE, 0.3 * tone(c, 19.0))
    if c[1] > 0.262 and c[2] > -0.118:  # the green running down the back of the neck
        return mix(GREEN, WHITE_SHADE, 0.3 * tone(c, 19.0))
    return white(c, 19.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    dy = c[1] - base.head_at(s)[1]
    if s > 0.15 and c[1] > ridge_y(c[2]) - 0.019 and dy > 0.0:  # the black cap, along the forehead line to the crown
        return BLACK
    if s < 0.42 and dy < 0.040 and abs(c[0]) > 0.012:  # the pale green nape and back of the cheek
        return mix(GREEN, WHITE_SHADE, 0.25 * tone(c, 29.0))
    return white(c, 29.0)


def no_curl(m, level):
    pass


COLOURS = dict(
    WING_BROWN=WHITE, WING_DARK=rgb(218, 216, 210), PRIMARY=BLACK, UNDERWING=rgb(226, 224, 218), SPECULUM=BLACK,
    BACK=WHITE, RUMP=BLACK, TAIL_WHITE=rgb(24, 24, 30), FLANK_SHADE=rgb(40, 40, 46), BILL=rgb(130, 150, 108),
    BILL_DARK=rgb(110, 128, 90), NAIL=rgb(196, 196, 176), LEGS=rgb(96, 112, 90), LID=LID,
)
SWAPS = dict(COLOURS, **SHAPE, SCALE=SCALE, body_colour=body_colour, neck_colour=neck_colour,
             head_colour=head_colour, curl=no_curl, bill=wedge_bill(lambda c: white(c, 29.0)))


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    return swapped(base, SWAPS, base.build, level, head_turn, rest, wings, afloat)


def build_folded(level=0):
    return swapped(base, SWAPS, base.build_folded, level)


def pose_wings(V, how, fold=None):
    return swapped(base, SWAPS, base.pose_wings, V, how, fold)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

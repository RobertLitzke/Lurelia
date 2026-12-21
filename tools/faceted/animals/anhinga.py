"""Anhinga, the snakebird: the Canada goose (goose.py) as a form, after the
library entry's notes and colours (no sheet): near-black, silver streaks on
the upper wing and back, a very long thin S neck, a small head with a
straight dagger bill and red eye, a long fan tail, black legs.

Built through `_form.swapped` on goose.py with colours, head, bill and tail
swapped, then warped by tag (`warp`): the body thinned to SLIM, the neck
thinned to NECK_THIN about its own axis, stretched by NECK_K, leaned forward
by LEAN and bent into an S, the head riding rigidly on its top, tipped nose
up by HEAD_UP.

The library anhinga's rig has no neck bone: its head bone's joint is the
neck's base, so the neck skin and the head are both tagged `head` and turn
as one. In flight the body tips forward by fly_tip (FEED: 0.15, not the rig's 0.4) and the head turns
by fly_tip * fly_head on it; FEED's fly_head is negative so the leaning neck
comes down nearly level ahead (see FLY_DROP). The bill then points down a
little, which a neck bone in the rig would fix.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import goose as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

NAME = "anhinga"
TITLE = "Anhinga"
GAME_CREATURE = "anhinga"
K = 1.02
SCALE = base.SCALE * K
FLOOR_M = 0.2016  # the voxel anhinga's lowest voxel, metres up its grid: the mesh is lifted by it
FLY_TIP = 0.15  # the rig's 0.4 dived the body nose-down; level, as the goose
FLY_DROP = 0.6   # how far (radians) the neck and head turn down against the body in flight
FEED = {"fly_tip": FLY_TIP, "fly_head": 1.0 - FLY_DROP / FLY_TIP}
WATERLINE = base.WATERLINE
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD

# ---------------------------------------------------------------- the warp
NECK_LO, NECK_HI = 0.30, 0.50
NECK_K = 2.0
SHIFT = (NECK_HI - NECK_LO) * (NECK_K - 1)
LEAN = 0.30       # the neck's top this far forward of the goose's
S_BEND = 0.035
NECK_THIN = 0.55
SLIM = 0.72
FLAT = 0.82      # and its depth
HEAD_UP = 0.35    # the head tipped nose up at rest, radians
ROWS = base.NECK_ROWS


def neck_t(y):
    return min(max((y - NECK_LO) / (NECK_HI - NECK_LO), 0.0), 1.0)


def neck_axis(y):
    ys = [r[1] for r in ROWS]
    zs = [r[0] for r in ROWS]
    return float(np.interp(y, ys, zs))


HEAD_C = (base.HEAD_BACK + base.HEAD_NOSE) / 2


def head_point(p):
    """The head's rest frame: tipped nose up about its middle, then up the neck's top."""
    d = p - HEAD_C
    a = HEAD_UP
    q = HEAD_C + np.array([d[0], d[1] * math.cos(a) - d[2] * math.sin(a), d[1] * math.sin(a) + d[2] * math.cos(a)])
    return q + np.array([0.0, SHIFT, -LEAN])


def warp_point(p, tag):
    p = np.array(p, float)
    t = tag.split(":")[0]
    if t.startswith("head"):
        return head_point(p)
    if t.startswith("neck"):
        ax = neck_axis(p[1])
        p[0] *= NECK_THIN
        p[2] = ax + (p[2] - ax) * NECK_THIN
        s = neck_t(p[1])
        p[1] += s * SHIFT
        p[2] -= s * LEAN + S_BEND * math.sin(2 * math.pi * s)
        return p
    if t.startswith("body") or t.startswith("tail"):
        p[0] *= SLIM
        p[1] = 0.21 + (p[1] - 0.21) * FLAT
    return p


def warp(V, tags):
    return np.array([warp_point(v, t) for v, t in zip(V, tags)])


HEAD_BACK = head_point(base.HEAD_BACK)
HEAD_NOSE = head_point(base.HEAD_NOSE)
EYE_S, EYE_UP = base.EYE_S, 0.018  # on the slim head
HEAD_FOCUS = tuple(head_point(np.array(base.HEAD_FOCUS) / base.SCALE) * SCALE + np.array([0.0, FLOOR_M, 0.0]))


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


LIFT = np.array([0.0, FLOOR_M, 0.0])
# no neck bone: the head bone's joint is the goose's neck joint, at the neck's base
BONES = []
for b, p, j, bl in base.BONES:
    if b == "neck":
        continue
    if b == "head":
        p, j, bl = "body", base.NECK_JOINT, 0.10
    BONES.append((b, p, tuple(warp_point(j, "neck" if b == "head" else b) + LIFT / SCALE), bl * K))

# ---------------------------------------------------------------- colours
BLACK = rgb(12, 12, 15)
SHEEN = rgb(30, 34, 36)
HEADC = rgb(26, 20, 16)
SILVER = rgb(140, 144, 148)
GREY = rgb(84, 88, 92)
BILL = rgb(150, 122, 72)
EYE_RED = rgb(160, 52, 40)
BUFF = rgb(150, 126, 92)


def streak(c):
    return int(math.floor((c[2] * 1.6 + abs(c[0]) * 0.8) / 0.022)) % 2 == 0


def body_colour(c, i, j):
    tone = hash3(c * 23.0)
    if c[1] > 0.28 and abs(c[0]) > 0.025 and -0.20 < c[2] < 0.22 and streak(c):
        return mix(SILVER, GREY, 0.4 * tone)  # the silver streaks of the scapulars
    return mix(BLACK, SHEEN, 0.5 * tone)


def face_colour(c):
    return mix(HEADC, BLACK, 0.5 * hash3(c * 29.0))


def neck_colour(c, i, j):
    return mix(HEADC, BLACK, 0.4 + 0.4 * hash3(c * 19.0))


HEAD = [(s, (w * 0.50, a * 0.46, b * 0.46, brow)) for s, (w, a, b, brow) in base.HEAD]
BILL_PATH = [  # z, y, half-width, half-depth: a long straight dagger
    (-0.335, 0.516, 0.010, 0.012),
    (-0.385, 0.512, 0.0075, 0.0085),
    (-0.435, 0.507, 0.0052, 0.0060),
    (-0.475, 0.503, 0.0032, 0.0036),
]
BILL_TIP = np.array([0.0, 0.501, -0.505])
TAIL = [  # a long fan
    (0.330, 0.262, 0.050, 0.020),
    (0.420, 0.254, 0.085, 0.010),
    (0.520, 0.244, 0.100, 0.006),
]

SWAPS = dict(
    SCALE=SCALE, BLACK=BLACK, BLACK_SHEEN=SHEEN, STRAP=HEADC, STRAP_SHADE=BLACK, CREAM=BLACK, CREAM_SHADE=SHEEN,
    FLANK=BLACK, FLANK_DARK=SHEEN, BAR=GREY, BACK=BLACK, WING_BROWN=SILVER, WING_DARK=GREY, PRIMARY=BLACK,
    UNDERWING=rgb(30, 30, 32), WHITE=BUFF, BELLY=BLACK, BILL=BILL, BILL_DARK=rgb(120, 98, 58),
    NAIL=rgb(110, 90, 54), LEGS=rgb(18, 18, 20), LID=rgb(40, 30, 28), EYE=EYE_RED,
    ACCENTS=[EYE_RED], body_colour=body_colour, face_colour=face_colour, neck_colour=neck_colour,
    HEAD=HEAD, EYE_UP=EYE_UP, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, TAIL=TAIL, STRAP_EDGES=[],
)
ACCENTS = SWAPS["ACCENTS"]


def retag(tags):
    return [t.replace("neck+head", "head").replace("neck", "head") for t in tags]


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    V, T, C = swapped(base, SWAPS, base.build, level, head_turn=head_turn, rest=rest, wings=wings, afloat=afloat)
    lift = np.array([0.0, base.WATERLINE if afloat else 0.0, 0.0])
    V = (warp(V / SCALE + lift, base.TAGS) - lift) * SCALE + LIFT
    base.TAGS[:] = retag(base.TAGS)
    base.JOINTS.clear()
    base.JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V, T, C


def build_folded(level=0):
    V, T, C, tags = swapped(base, SWAPS, base.build_folded, level)
    return warp(V / SCALE, tags) * SCALE + LIFT, T, C, retag(tags)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)

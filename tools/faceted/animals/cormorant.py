"""Pelagic cormorant: the Canada goose (goose.py) as a form, after the library
entry's notes and colours (no sheet): glossy black-brown all over with
bronze-brown streaks on the wing coverts, a slim neck, a small head with a
green eye, a short thin hooked bill with a bare orange throat patch at its
base, a long stiff tail, black legs. Sits low on the water as the goose does.

Built through `_form.swapped` on goose.py with colours, tail and its own neck,
head and bill tables swapped in. The neck (`NECK_ROWS`) is slim and snaky: the
lower neck reaches forward out of the breast, then kinks up under a small long
head whose hooked bill tilts a little up. The rest is the goose's, warped by tag
(`warp`) to a long, low body: SLIM of its width and LOW of its height. The
library cormorant has its own rig with a neck bone; the mesh's FEED lays the
neck straight out in flight.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import goose as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3, path_frames, place, full_ring, skin, seat_eye  # noqa: E402

NAME = "cormorant"
TITLE = "Pelagic cormorant"
GAME_CREATURE = "cormorant"
# The voxel cormorant (`like: anhinga` at 1.45, as the game bakes it) is 0.91 m
# bill to tail and 0.42 m to the crown, its lowest voxel 0.12 m up its grid.
K = 0.68
SCALE = base.SCALE * K
FEED = dict(base.FEED, fly_neck=0.8)  # the neck already leans forward at rest
CARRY = base.CARRY
WATERLINE = base.WATERLINE
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD
FLOOR_M = 0.1196  # the voxel cormorant's lowest voxel, metres up its grid: the mesh is lifted by it

# ---------------------------------------------------------------- the warp
# Everything but the neck and head (built in this frame below) is the goose's,
# slimmed to SLIM of its width and lowered to LOW of its height: a long, low body.
SLIM = 0.82
LOW = 0.85


def warp_point(p, tag):
    p = np.array(p, float)
    t = tag.split(":")[0]
    if not (t.startswith("neck") or t.startswith("head")):
        p[0] *= SLIM if (t.startswith("body") or t.startswith("tail")) else 1.0
        p[1] *= LOW
    return p


def warp(V, tags):
    return np.array([warp_point(v, t) for v, t in zip(V, tags)])


# ---------------------------------------------------------------- neck
# Slim and snaky: the lower neck reaches forward out of the breast, then kinks
# up to a more upright upper neck under the head. More slices round the kink.
NECK_ROWS = [  # z, y, half-width, front, back, in the lowered frame
    (-0.282, 0.192, 0.052, 0.056, 0.048),  # inside the breast
    (-0.322, 0.230, 0.041, 0.043, 0.039),  # the front runs down into the breast's front
    (-0.360, 0.266, 0.032, 0.033, 0.030),
    (-0.392, 0.298, 0.027, 0.027, 0.025),
    (-0.413, 0.328, 0.024, 0.024, 0.023),  # the kink
    (-0.425, 0.356, 0.022, 0.022, 0.021),
    (-0.430, 0.393, 0.018, 0.018, 0.017),  # up inside the head
]
FAR_NECK = (0, 2, 4, 6)


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(base.neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    skin(m, rings, lambda c, *_: mix(BLACK, SHEEN, 0.45 * hash3(c * 19.0)), start=path[0] - fr[0][0] * 0.02,
         end=path[-1] + fr[-1][0] * 0.008, jitter=0.0012 if level == 0 else 0.0, seed=7, organic=base.ORGANIC)


# ---------------------------------------------------------------- head
# small and long, the axis rising a little to the bill
HEAD_BACK = np.array([0.0, 0.404, -0.418])
HEAD_NOSE = np.array([0.0, 0.410, -0.508])
HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.020, 0.019, 0.024, 0.90)),
    (0.25, (0.025, 0.027, 0.025, 0.93)),
    (0.55, (0.024, 0.024, 0.021, 0.96)),
    (0.82, (0.018, 0.017, 0.015, 0.99)),
    (1.00, (0.013, 0.012, 0.011, 1.00)),
]
FAR_HEAD = (0, 2, 4)
EYE_S, EYE_UP = 0.70, 0.007
# the bill: short, thin, tilted a little up, the tip hooked down
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.502, 0.410, 0.011, 0.012),
    (-0.530, 0.413, 0.008, 0.008),
    (-0.558, 0.416, 0.006, 0.006),
    (-0.578, 0.417, 0.005, 0.0055),
]
BILL_TIP = np.array([0.0, 0.407, -0.590])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD_FOCUS = tuple(head_at(0.6) * SCALE + np.array([0.0, FLOOR_M, 0.0]))


def small_eye(V, T, c, o, tt, vv, ring, **k):
    """goose.head's lid at 0.6 of the goose's, for the small head."""
    return seat_eye(V, T, c, o, tt, vv, [(x * 0.6, y * 0.6) for x, y in ring], **k)


NECK_JOINT = (0.0, 0.232, -0.318)  # where the neck leaves the breast
HEAD_JOINT = (0.0, 0.378, -0.428)  # under the head, at the neck's top
BONES = [(b, p, {"neck": NECK_JOINT, "head": HEAD_JOINT}.get(b) or tuple(warp_point(j, b)), bl * K)
         for b, p, j, bl in base.BONES]

# ---------------------------------------------------------------- colours
BLACK = rgb(26, 22, 21)
SHEEN = rgb(40, 44, 36)     # the green-bronze gloss
BRONZE = rgb(70, 58, 44)
THROAT = rgb(226, 150, 40)
BILL = rgb(70, 62, 52)
EYE_GREEN = rgb(52, 150, 96)


def body_colour(c, i, j):
    tone = hash3(c * 23.0)
    if c[1] > 0.24 and abs(c[0]) > 0.05 and int((c[2] + 0.6 * c[1]) / 0.03) % 2 == 0:
        return mix(BRONZE, BLACK, 0.4 * tone)  # the coverts' bronze streaks
    return mix(BLACK, SHEEN, 0.5 * tone)


def face_colour(c):
    d = HEAD_NOSE - HEAD_BACK
    s = float((c - HEAD_BACK) @ d / (d @ d))
    if s > 0.78 and c[1] < head_at(s)[1] - 0.006:  # the bare throat patch under the bill's base
        return mix(THROAT, rgb(200, 120, 30), 0.4 * hash3(c * 29.0))
    return mix(BLACK, SHEEN, 0.2 + 0.5 * hash3(c * 29.0))


# a long stiff wedge of a tail
TAIL = [
    (0.330, 0.262, 0.048, 0.022),
    (0.400, 0.252, 0.058, 0.012),
    (0.470, 0.240, 0.060, 0.007),
]

SWAPS = dict(
    SCALE=SCALE, BLACK=BLACK, BLACK_SHEEN=SHEEN, STRAP=BLACK, STRAP_SHADE=SHEEN, CREAM=BLACK, CREAM_SHADE=SHEEN,
    FLANK=BLACK, FLANK_DARK=SHEEN, BAR=BRONZE, BACK=BLACK, WING_BROWN=BRONZE, WING_DARK=BLACK, PRIMARY=BLACK,
    UNDERWING=rgb(44, 38, 34), WHITE=BLACK, BELLY=rgb(36, 30, 28), BILL=BILL, BILL_DARK=rgb(50, 44, 38),
    NAIL=rgb(150, 140, 120), LEGS=rgb(20, 18, 18), LID=rgb(40, 36, 34), EYE=EYE_GREEN,
    ACCENTS=[EYE_GREEN, THROAT], body_colour=body_colour, face_colour=face_colour,
    HEAD=HEAD, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, TAIL=TAIL, STRAP_EDGES=[],
    neck=neck, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, FAR_HEAD=FAR_HEAD, EYE_S=EYE_S, EYE_UP=EYE_UP,
    seat_eye=small_eye, BONES=BONES,
)
ACCENTS = SWAPS["ACCENTS"]


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    V, T, C = swapped(base, SWAPS, base.build, level, head_turn=head_turn, rest=rest, wings=wings, afloat=afloat)
    lift = np.array([0.0, base.WATERLINE if afloat else 0.0, 0.0])
    V = (warp(V / SCALE + lift, base.TAGS) - lift) * SCALE + np.array([0.0, FLOOR_M, 0.0])
    for b in list(base.JOINTS):  # BONES already holds the warped joints
        base.JOINTS[b] = base.JOINTS[b] + np.array([0.0, FLOOR_M, 0.0])
    return V, T, C


def build_folded(level=0):
    V, T, C, tags = swapped(base, SWAPS, base.build_folded, level)
    return warp(V / SCALE, tags) * SCALE + np.array([0.0, FLOOR_M, 0.0]), T, C, tags


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)

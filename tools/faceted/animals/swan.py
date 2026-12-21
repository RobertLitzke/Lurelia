"""Trumpeter swan: the Canada goose (goose.py) as a form, after the library
entry's notes and colours (no sheet): big and all white, a black bill running
back in black lores to the eye, black legs, and a long neck held in a gentle S.

Built through `_form.swapped` on goose.py with its colours swapped and its own
neck, head and bill tables (in the goose's frame, before SCALE). The neck is
its own run of slices (`NECK_ROWS`): thick where it flows out of the breast,
tapering to a slim upper neck, the base curving back and the upper neck
forward to near vertical under a head bowed a little. More slices where it
bends, fewer where it runs straight. The head is a wedge running into the
long black bill. The neck and head joints move with them (`BONES`); the
goose's flight numbers (FEED) lay the neck out ahead.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import goose as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3, path_frames, place, full_ring, skin, seat_eye  # noqa: E402

NAME = "swan"
TITLE = "Trumpeter swan"
GAME_CREATURE = "swan"
# the voxel swan (`like: goose` at 1.45) is 1.51 m bill to tail and 1.60 m to the crown
K = 1.47
SCALE = base.SCALE * K
FEED = dict(base.FEED, fly_neck=1.42)  # the neck level out ahead in a glide
CARRY = base.CARRY
WATERLINE = base.WATERLINE
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
WING_FOLD = base.WING_FOLD

# ---------------------------------------------------------------- neck
NECK_ROWS = [  # z, y, half-width, front, back: up from inside the breast into the head
    (-0.282, 0.225, 0.082, 0.086, 0.072),  # inside the breast
    (-0.298, 0.290, 0.070, 0.070, 0.062),  # the front runs down into the breast's front
    (-0.293, 0.350, 0.058, 0.057, 0.052),
    (-0.277, 0.415, 0.048, 0.047, 0.044),  # the base curves back
    (-0.258, 0.485, 0.041, 0.040, 0.037),
    (-0.250, 0.560, 0.036, 0.035, 0.033),
    (-0.258, 0.635, 0.033, 0.032, 0.030),  # then forward
    (-0.277, 0.700, 0.031, 0.030, 0.029),
    (-0.293, 0.762, 0.029, 0.029, 0.028),  # the upper neck near vertical
    (-0.298, 0.842, 0.022, 0.022, 0.021),  # up inside the head
]
FAR_NECK = (0, 1, 3, 5, 7, 9)


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(base.neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    skin(m, rings, base.neck_colour, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.010,
         jitter=0.0015 if level == 0 else 0.0, seed=7, organic=base.ORGANIC)


# ---------------------------------------------------------------- head
# bowed a little: the axis drops forward to the bill's base
HEAD_BACK = np.array([0.0, 0.856, -0.270])
HEAD_NOSE = np.array([0.0, 0.834, -0.398])
HEAD = [  # s along the head: half-width, above the axis, below it, brow. A wedge into the bill
    (0.00, (0.027, 0.024, 0.034, 0.90)),  # the nape, as deep as the neck under it
    (0.22, (0.032, 0.035, 0.036, 0.92)),
    (0.50, (0.031, 0.031, 0.030, 0.95)),
    (0.78, (0.025, 0.023, 0.023, 0.98)),
    (1.00, (0.020, 0.017, 0.018, 1.00)),
]
FAR_HEAD = (0, 2, 4)
EYE_S, EYE_UP = 0.66, 0.006
# the long flat black bill, from inside the face, the knob at its base
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.390, 0.836, 0.019, 0.019),
    (-0.425, 0.824, 0.018, 0.012),
    (-0.458, 0.813, 0.017, 0.008),
    (-0.480, 0.806, 0.015, 0.006),
]
BILL_TIP = np.array([0.0, 0.801, -0.492])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD_FOCUS = tuple(head_at(0.6) * SCALE)


def small_eye(V, T, c, o, tt, vv, ring, **k):
    """goose.head's lid, three quarters of the goose's, for the smaller head."""
    return seat_eye(V, T, c, o, tt, vv, [(x * 0.75, y * 0.75) for x, y in ring], **k)


NECK_JOINT = (0.0, 0.300, -0.300)  # where the neck leaves the breast
HEAD_JOINT = (0.0, 0.805, -0.300)  # under the head, at the neck's top
BONES = [(b, p, {"neck": NECK_JOINT, "head": HEAD_JOINT}.get(b, j), bl * K) for b, p, j, bl in base.BONES]

# ---------------------------------------------------------------- colours
WHITE = rgb(242, 238, 230)
WHITE_SHADE = rgb(222, 216, 204)
WHITE_COOL = rgb(228, 228, 224)
BLACK = rgb(30, 26, 24)


def face_colour(c):
    d = HEAD_NOSE - HEAD_BACK
    s = float((c - HEAD_BACK) @ d / (d @ d))
    # the black lores: the bill's black runs back to the eye, under the forehead
    y = c[1] - head_at(s)[1]
    if s > EYE_S - 0.05 and -0.012 < y < 0.004 + 0.02 * (s - EYE_S):
        return mix(BLACK, rgb(50, 44, 40), 0.4 * hash3(c * 29.0))
    return mix(WHITE, WHITE_SHADE, 0.15 + 0.45 * hash3(c * 29.0))


SWAPS = dict(
    SCALE=SCALE, BLACK=WHITE, BLACK_SHEEN=WHITE_SHADE, STRAP=WHITE, STRAP_SHADE=WHITE_SHADE,
    CREAM=WHITE, CREAM_SHADE=WHITE_SHADE, FLANK=WHITE, FLANK_DARK=WHITE_SHADE, BAR=WHITE_COOL,
    BACK=WHITE, WING_BROWN=WHITE, WING_DARK=WHITE_SHADE, PRIMARY=WHITE_COOL, UNDERWING=WHITE_SHADE,
    WHITE=WHITE, BELLY=WHITE_SHADE, BILL=BLACK, BILL_DARK=rgb(20, 18, 16), NAIL=rgb(16, 14, 12),
    LEGS=BLACK, face_colour=face_colour, STRAP_EDGES=[],
    neck=neck, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, FAR_HEAD=FAR_HEAD, EYE_S=EYE_S,
    EYE_UP=EYE_UP, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP, seat_eye=small_eye, BONES=BONES,
)


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    return swapped(base, SWAPS, base.build, level, head_turn=head_turn, rest=rest, wings=wings, afloat=afloat)


def build_folded(level=0):
    return swapped(base, SWAPS, base.build_folded, level)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)

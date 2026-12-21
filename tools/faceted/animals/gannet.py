"""Northern gannet, traced from refs/gannet_flying.jpg (the user's four-view sheet of a
gannet in flight: front, side, top and three-quarter).

Built through albatross.py's parts with its own tables (`_form.swapped`):
the albatross's part functions look their tables, colours and shapes up as
globals and work out the wing rows, wrist and bones when called. The library
gannet is `like: albatross` with no rig of its own, so it takes the
albatross's bones (no neck, legs).

A gannet's shape differs from the albatross's: a long straight dagger of a
bill running on from a sloping forehead, a buff-yellow head over a white
throat with black bare skin round the eye and along the gape, a slimmer body,
a pointed wedge tail, narrower pointed wings with the whole hand black, and
black feet. Traced at 0.95 m bill tip to tail tip (a real gannet is
0.87-1.0 m). The sheet's top view spans 1.49 m at that length, where a real
gannet spans about 1.75 m, so the wings are built at SPAN_K 1.18. The voxel
gannet is 0.86 m long and 1.8 m across, close to a real one, so SCALE is 1.0.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import albatross as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

NAME = "gannet"
TITLE = "Northern gannet"
GAME_CREATURE = "gannet"
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.31, -0.33)
FEED = base.FEED
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
REFS = {
    "side": dict(image="refs/gannet_flying.jpg", crop=(1480, 110, 2310, 570), nose_px=18, rump_px=817,
                 ground_px=585, nose_z=-0.50, length=0.95, bg="fit", build=dict(wings="spread", legs="tucked")),
    "top": dict(image="refs/gannet_flying.jpg", crop=(480, 680, 950, 1410), bg="fit", nose_px=16, rump_px=459,
                mid_px=366, nose_z=-0.50, length=0.95, build=dict(wings="spread", legs="tucked")),
}

WHITE = rgb(244, 242, 234)
WHITE_SHADE = rgb(222, 220, 212)
BUFF = rgb(230, 200, 136)        # the head and nape
BUFF_SHADE = rgb(214, 182, 120)
FACE = rgb(30, 30, 34)           # the bare black skin round the eye and along the gape
PRIMARY = rgb(38, 36, 38)
EYE = rgb(176, 196, 208)          # the pale blue-grey iris in a ring of black skin
ACCENTS = [EYE, FACE]

# Sections square to the length: z, top, bottom, half-width (before the
# albatross's Y_SHIFT lift; the belly on FLOOR, the voxel gannet's floor).
BODY = [
    (-0.230, 0.301, 0.186, 0.048),  # the neck, inside the head's back
    (-0.170, 0.307, 0.162, 0.080),
    (-0.100, 0.300, 0.147, 0.090),
    (-0.030, 0.293, 0.135, 0.092),
    (0.040, 0.284, 0.124, 0.090),
    (0.110, 0.268, 0.130, 0.078),
    (0.145, 0.257, 0.140, 0.068),
    (0.180, 0.244, 0.155, 0.058),
]
BODY_START = (0.0, 0.245, -0.250)
BODY_END = (0.0, 0.205, 0.225)
FAR_BODY = (0, 2, 4, 5, 7)

HEAD_BACK = np.array([0.0, 0.262, -0.205])
HEAD_NOSE = np.array([0.0, 0.248, -0.372])  # the bill's base
HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.052, 0.040, 0.082, 0.92)),
    (0.30, (0.057, 0.052, 0.076, 0.95)),
    (0.55, (0.052, 0.062, 0.046, 1.00)),
    (0.78, (0.045, 0.058, 0.034, 1.00)),
    (1.00, (0.030, 0.031, 0.028, 0.96)),
]
FAR_HEAD = (0, 1, 2, 4)
EYE_S = 0.86
EYE_UP = 0.020
EYE_R = 0.0085
EYE_LOOK = 0.35  # a gannet looks forward along its bill


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    axis = head_at(s)
    eye = head_at(EYE_S) + np.array([0.0, EYE_UP, 0.0])
    tone = hash3(c * 29.0)
    if s > 0.88 and c[1] < axis[1] + 0.004:  # the black line along the gape
        return FACE
    if c[1] > axis[1] - 0.012 - 0.03 * (1 - s):  # the buff crown, nape and cheeks, paler toward the neck
        return mix(mix(BUFF, BUFF_SHADE, 0.15 + 0.5 * tone), WHITE, max(0.0, 0.35 - s) * 1.2)
    return mix(WHITE, WHITE_SHADE, 0.1 + 0.4 * tone)


def body_colour(c, i, j):
    """White, the buff of the nape fading down the neck to the shoulders."""
    tone = hash3(c * 23.0)
    white = mix(WHITE, WHITE_SHADE, 0.2 + 0.4 * tone)
    if c[2] < -0.12 and c[1] > 0.225:
        return mix(mix(BUFF, BUFF_SHADE, 0.3 * tone), white, min(1.0, max(0.0, (c[2] + 0.22) / 0.10)))
    return white


BILL_PATH = [  # z, y, half-width, half-depth: a straight dagger
    (-0.362, 0.246, 0.024, 0.024),
    (-0.410, 0.237, 0.016, 0.020),
    (-0.450, 0.226, 0.011, 0.014),
    (-0.480, 0.215, 0.007, 0.009),
]
BILL_TIP = np.array([0.0, 0.208, -0.504])
HOOK = 0.003

TAIL = [  # z, y, half-width, half-thickness
    (0.180, 0.205, 0.056, 0.022),
    (0.290, 0.188, 0.078, 0.008),
    (0.360, 0.186, 0.058, 0.005),
]


def tail_end(p, w):
    """A pointed wedge: the middle feathers longest."""
    return 0.010 + 0.085 * (1 - min(1.0, abs(p[0]) / w))


FLOOR = 0.122 / SCALE
Y_SHIFT = 0.050
LEG = [(0.030, 0.190, 0.080), (0.036, 0.075)]
LEG_R = (0.011, 0.007, 0.020)
LEG_TOE = 0.050

SHOULDER = np.array([0.050, 0.272, -0.130])
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness
    (0.060, -0.165, 0.105, 0.022),
    (0.124, -0.152, 0.074, 0.018),
    (0.170, -0.146, 0.070, 0.017),
    (0.214, -0.140, 0.074, 0.015),
    (0.305, -0.169, 0.053, 0.012),
    (0.365, -0.177, 0.034, 0.010),
    (0.455, -0.157, 0.031, 0.008),
    (0.545, -0.126, 0.036, 0.006),
    (0.590, -0.108, 0.037, 0.006),
    (0.635, -0.089, 0.036, 0.005),
    (0.695, -0.058, 0.019, 0.004),
]
WING_TIP_SHEET = (0.745, -0.020)
WRIST_I = 5
FAR_WING = (0, 3, 5, 7, 10)
SPAN_K = 1.18
CHORD_K = 1.1
BLACK_SHEET = 0.37
UNDER_BLACK_SHEET = 0.37
TRAIL_NOTCH = 0.008

FOLD_Z = [-0.120, -0.050, 0.020, 0.090, 0.160, 0.220]
FOLD_TIP = np.array([0.020, 0.212, 0.400])
FOLD_BLACK_Z = 0.120
FOLD_LOW = (0.190, 0.15)
LIFT = 0.008
THICK = 0.006

NAMES = dict(
    SCALE=SCALE, WHITE=WHITE, WHITE_SHADE=WHITE_SHADE, CREAM=WHITE, BACK=WHITE,
    DARK=WHITE_SHADE, DARK_2=WHITE_SHADE, PRIMARY=PRIMARY, COVERT=WHITE, COVERT_2=WHITE_SHADE,
    UNDERWING=WHITE, UNDER_EDGE=WHITE_SHADE, UNDER_TIP=PRIMARY, TAIL_COL=WHITE,
    HEAD_COL=BUFF, HEAD_SHADE=BUFF_SHADE, BROW=None, BILL=rgb(160, 174, 186), BILL_DARK=rgb(128, 142, 156),
    BILL_TIP_COL=rgb(160, 174, 186), BILL_HOOK_Z=-9.0, LEGS=rgb(50, 54, 58), EYE=EYE, ACCENTS=ACCENTS,
    HOOK=HOOK, BODY=BODY, BODY_START=BODY_START, BODY_END=BODY_END, FAR_BODY=FAR_BODY,
    HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, FAR_HEAD=FAR_HEAD, EYE_S=EYE_S, EYE_UP=EYE_UP,
    EYE_R=EYE_R, EYE_RING=FACE, EYE_LOOK=EYE_LOOK, head_colour=head_colour, body_colour=body_colour, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP,
    TAIL=TAIL, tail_end=tail_end, FLOOR=FLOOR, Y_SHIFT=Y_SHIFT, LEG=LEG, LEG_R=LEG_R, LEG_TOE=LEG_TOE,
    SHOULDER=SHOULDER, WING_SHEET=WING_SHEET, WING_TIP_SHEET=WING_TIP_SHEET, WRIST_I=WRIST_I,
    FAR_WING=FAR_WING, SPAN_K=SPAN_K, CHORD_K=CHORD_K, BLACK_SHEET=BLACK_SHEET,
    UNDER_BLACK_SHEET=UNDER_BLACK_SHEET, TRAIL_NOTCH=TRAIL_NOTCH, FOLD_Z=FOLD_Z, FOLD_TIP=FOLD_TIP,
    FOLD_BLACK_Z=FOLD_BLACK_Z, FOLD_LOW=FOLD_LOW, LIFT=LIFT, THICK=THICK,
)

BONES = swapped(base, NAMES, base.bones)
WING_FOLD = swapped(base, NAMES, base.fold_angles)


def build(level=0, head_turn=0.0, rest=False, wings="spread", legs="down"):
    return swapped(base, dict(NAMES, BONES=BONES, WING_FOLD=WING_FOLD), base.build, level, head_turn=head_turn,
                   rest=rest, wings=wings, legs=legs)


def build_folded(level=0):
    return swapped(base, dict(NAMES, BONES=BONES, WING_FOLD=WING_FOLD), base.build_folded, level)


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")

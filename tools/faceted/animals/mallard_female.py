"""Mallard hen: the drake (mallard.py) mottled brown, without his curl.

library/creatures/mallard_female.json is the mallard with body 146,110,74,
head 126,94,62, neck and white 150,114,78, breast 158,120,82, wing 104,80,56,
tail 118,90,62 and beak 200,132,58: brown all over, a darker crown, an
orange-brown bill and no neck ring. Here the brown is mottled face by face
(dark feather centres on buff), with a dark crown and eye stripe as a real hen
has. She keeps the blue speculum, which hens have too; the voxel hen's wings
are plain brown.

The drake is 1,008 triangles near and the voxel mallard 948. Dropping the
curl, and drawing the tail and neck at the far level's rows (the tail is
plain brown and the neck mostly hidden afloat), brings her to 918.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mallard as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "mallard_female"
TITLE = "Mallard hen"
GAME_CREATURE = "mallard_female"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD

BUFF = rgb(176, 138, 96)        # the pale feather edges
BROWN = rgb(146, 110, 74)       # body
DARK = rgb(92, 66, 44)          # the feather centres
BREAST = rgb(158, 120, 82)
FACE_BUFF = rgb(170, 136, 98)   # cheeks and throat, paler than the crown
CROWN = rgb(84, 62, 42)
COLOURS = dict(
    FLANK=BROWN,
    FLANK_SHADE=rgb(126, 94, 62),
    BELLY=rgb(184, 156, 120),
    BACK=rgb(110, 84, 58),
    WING_BROWN=rgb(122, 96, 68),
    WING_DARK=rgb(98, 76, 54),
    PRIMARY=rgb(90, 72, 54),
    UNDERWING=rgb(206, 196, 180),
    RUMP=rgb(104, 78, 54),
    TAIL_WHITE=rgb(150, 118, 84),   # the tail, brown with paler edges
    BILL=rgb(200, 132, 58),
    BILL_DARK=rgb(120, 86, 52),     # the dark saddle on the orange
    LID=rgb(60, 44, 32),
)
ACCENTS = [base.EYE, COLOURS["LID"], base.NAIL, base.SPECULUM]


def mottle(light, c, k=29.0):
    """A feather's buff edge or its dark centre, by face."""
    t = hash3(c * k)
    return mix(light, DARK, 0.55 * smoothstep_(t)) if t > 0.45 else mix(light, BUFF, 0.4 * (0.45 - t) / 0.45)


def smoothstep_(t):
    return float(np.clip((t - 0.45) / 0.55, 0.0, 1.0))


def body_colour(c, i, j):
    z, y, ax = c[2], c[1], abs(c[0])
    if z < base.breast_z(y):
        return mottle(BREAST, c)
    if y > 0.195 and ax < 0.06:
        return mottle(COLOURS["BACK"], c)
    if y < base.WATERLINE - 0.01:
        return mix(COLOURS["BELLY"], BROWN, 0.25 * hash3(c * 23.0))
    return mottle(BROWN, c)


def neck_colour(c, i, j):
    if c[2] > -0.110 and c[1] > 0.250:  # the back of the neck carries the crown's dark down
        return mix(CROWN, BROWN, 0.5 * hash3(c * 19.0))
    return mix(FACE_BUFF, BROWN, 0.6 * hash3(c * 19.0))


def head_colour(c, i, j):
    tone = hash3(c * 29.0)
    eye_y = base.HEAD_BACK[1] + base.EYE_UP
    if c[1] > eye_y + 0.022:  # the crown
        return mix(CROWN, BROWN, 0.3 * tone)
    if abs(c[1] - (eye_y + 0.004)) < 0.009 and c[2] > -0.190:  # the eye stripe, through the eye to the nape
        return mix(CROWN, BROWN, 0.25 * tone)
    return mix(FACE_BUFF, BROWN, 0.35 * tone)


def no_curl(m, level):
    pass


def far_rows(fn):
    def part(m, level, *a):
        return fn(m, 1, *a)
    return part


SWAPS = dict(COLOURS, body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour,
             curl=no_curl, tail=far_rows(base.tail), neck=far_rows(base.neck))


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    """mallard.build with the hen's colours and parts, put back afterwards."""
    return swapped(base, SWAPS, base.build, level, head_turn, rest, wings, afloat)


def build_folded(level=0):
    return swapped(base, SWAPS, base.build_folded, level)


def pose_wings(V, how, fold=None):
    return base.pose_wings(V, how, fold)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

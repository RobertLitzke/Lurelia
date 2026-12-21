"""Douglas squirrel: the red squirrel (red_squirrel.py) in its own colours and
ears, checked against refs/douglas_squirrel_sheet.jpg.

The sheet's side outline matches the red squirrel's at IoU 0.98 everywhere but
the ears, so the body, legs, tail, rig and graze numbers are the red
squirrel's. What changes: short rounded ears with no tufts, an olive-brown
back and crown over orange sides and legs, a dark stripe along the flank
above an orange-buff belly, a buff chest, and a darker tail. The voxel Douglas
squirrel is the grey squirrel at 0.85 where the red is at 0.9, so this one is
built that much smaller.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import red_squirrel as base  # noqa: E402
from kit import mix, rgb, skin, smooth, unit  # noqa: E402

NAME = "douglas_squirrel"
TITLE = "Douglas squirrel"
GAME_CREATURE = "douglas_squirrel"
SCALE = base.SCALE * 0.85 / 0.9
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * 0.85 / 0.9)
REFS = {k: dict(v, image="refs/douglas_squirrel_sheet.jpg") for k, v in base.REFS.items()}
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

# the red squirrel's colour names, from medians over the sheet's side panel
COLOURS = dict(
    COAT=rgb(180, 112, 60),       # orange sides
    COAT_TOP=rgb(124, 106, 70),   # the olive-brown back and crown
    COAT_DARK=rgb(146, 82, 42),   # the haunch's shade
    CREAM=rgb(214, 178, 128),     # buff chest
    FACE=rgb(160, 108, 62),
    MUZZLE=rgb(196, 170, 122),
    PAW=rgb(136, 80, 50),
    TAIL=rgb(146, 78, 42),        # rust core
    TAIL_DARK=rgb(76, 50, 34),    # the dark brown outer plume
    EAR_IN=rgb(108, 62, 42),
    NOSE=rgb(76, 52, 34),
)
STRIPE = rgb(78, 52, 34)          # the dark line along the flank
BELLY = rgb(192, 136, 78)         # orange-buff underside

# The user asked for the Douglas a little greyer than the sheet: every coat colour
# goes this share of the way to its own grey (same lightness).
GREY = 0.25


def greyed(c):
    return mix(c, np.full(3, float(np.dot(c, [0.299, 0.587, 0.114]))), GREY)


COLOURS = {k: (v if k == "NOSE" else greyed(v)) for k, v in COLOURS.items()}
STRIPE, BELLY = greyed(STRIPE), greyed(BELLY)


def body_colour(c, *_):
    x, y, z = c
    B = base
    col = mix(B.COAT, B.COAT_TOP, smooth(0.085, 0.108, y))
    # the dark stripe along the lower flank, between the legs
    stripe = smooth(0.010, 0.004, abs(y - 0.063)) * smooth(-0.036, -0.022, z) * smooth(0.058, 0.042, z) \
        * smooth(0.014, 0.024, abs(x))
    col = mix(col, STRIPE, 0.9 * stripe)
    under = smooth(0.056, 0.048, y) * smooth(0.030, 0.018, abs(x))
    col = mix(col, BELLY, under)
    chest = smooth(-0.045, -0.065, z) * smooth(0.100, 0.085, y) * smooth(0.024, 0.014, abs(x))
    col = mix(col, B.CREAM, chest)
    shade = smooth(0.04, 0.08, z) * smooth(0.09, 0.06, y) * smooth(0.02, 0.04, abs(x))
    return mix(col, B.COAT_DARK, 0.5 * shade)


# Short round ears at the back of the skull, no tufts
EAR_TIP = np.array([0.021, 0.144, -0.067])
EAR_BACK = greyed(rgb(100, 72, 48))


def ear(m, level, side):
    s3 = np.array([side, 1.0, 1.0])
    base_p, tip = base.EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base_p)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))  # the hollow opens forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base_p)
    rows = [(-0.55, 0.006, 0.003), (0.05, 0.011, 0.0035), (0.45, 0.012, 0.0035), (0.82, 0.009, 0.003)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base_p + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c - face * th * 0.2, c - across * w + face * th * 0.45,
                               c - across * 0.6 * w - face * th, c + across * 0.6 * w - face * th]))

    def col(c, i, j):
        f = (c - base_p) @ axis / L
        if j == 1 and 0.0 < f < 0.85:
            return base.EAR_IN
        return EAR_BACK if j >= 3 else base.FACE

    skin(m, rings, col, start="flat", end=base_p + axis * L * 1.04)


ACCENTS = [base.LID, base.EYE, COLOURS["NOSE"], base.CLAW]


def build(level=0, head_turn=22.0, rest=False):
    """red_squirrel.build with this module's colours, ears and size, put back
    afterwards so the red squirrel in the same process keeps its own."""
    swaps = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, ear=ear)
    keep = {k: getattr(base, k) for k in swaps}
    try:
        for k, v in swaps.items():
            setattr(base, k, v)
        return base.build(level, head_turn, rest)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

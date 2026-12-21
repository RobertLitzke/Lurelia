"""Saiga ewe, traced from refs/saiga_female_sheet.jpg (the user's four-view sheet).

The saiga's female form (library saiga_female, `like` saiga at 0.9). Her
sheet is drawn at the ram's pixel scale and place, and her side outline
matches his at IoU 0.976 below the horns (0.94 with them): she is the ram
without horns, her belly about 1 cm higher where his sheath hangs, and her
lower legs a shade darker. Like the steppe ewe she swaps the ram module's
tables for the length of build().
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import saiga as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "saiga_female"
TITLE = "Saiga (ewe)"
GAME_CREATURE = "saiga_female"
# the ram's SCALE times the library form's `scale` (0.9 of the saiga's)
SCALE = base.SCALE * 0.9
HEAD_FOCUS = tuple(np.array([0.0, 0.80, -0.62]) * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/saiga_female_sheet.jpg", crop=(1090, 40, 1720, 575), nose_px=27, rump_px=605,
                 ground_px=527, nose_z=-0.775, length=1.25, floor_cut=515, bg="rows"),
    # the top panel's lower half has the legs and shadow under it: its upper half, cut by saturation, mirrored
    "top": dict(image="refs/saiga_female_sheet.jpg", crop=(140, 740, 860, 960), mask="refs/saiga_female_top_mask.png",
                nose_px=14, rump_px=668, mid_px=108.5, nose_z=-0.775, length=1.25),
}

# for views.py
EYE_S = base.EYE_S
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(  # her side panel against his at the same points: the lower legs darker, the rest within 4/255
    LEG=rgb(180, 132, 86),
    LEG_LOW=rgb(190, 146, 100),
)

# His rings with the belly 1 cm higher under the flank, where his sheath hangs,
# and a tenth narrower: her top and front panels give 0.18 m at the ribs
# where his rings give 0.20.
NARROW = 0.9
BODY = [(z, top, bot + (0.01 if 0.0 < z < 0.25 else 0.0), w * NARROW, k) for z, top, bot, w, k in base.BODY]
# the shoulder and haunch masses come in with the ribs
FORE = [(x * NARROW if y > 0.45 else x, z, y, w * (NARROW if y > 0.45 else 1.0), f, b) for x, z, y, w, f, b in base.FORE]
HIND = [(x * NARROW if y > 0.45 else x, z, y, w * (NARROW if y > 0.45 else 1.0), f, b) for x, z, y, w, f, b in base.HIND]

# The ram's rig (the pronghorn's bones, through `like`): his joints carry over,
# since she is traced at his size and place. export.py reads a blend as game
# metres on the scaled model, so the blends shrink with her SCALE.
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = dict(base.FEED)

SWAP = dict(BODY=BODY, FORE=FORE, HIND=HIND, BONES=BONES, SCALE=SCALE, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False, **_):
    V, T, C = swapped(base, SWAP, base.build, level, head_turn=head_turn, antlers=False, rest=rest)
    RANGES.clear()
    RANGES.update(base.RANGES)
    TAGS[:] = base.TAGS
    JOINTS.clear()
    JOINTS.update(base.JOINTS)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

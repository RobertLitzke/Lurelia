"""Bighorn lamb, traced from refs/bighorn_juvenile_sheet.jpg (the user's four-view sheet).

The bighorn's juvenile form (library bighorn_juvenile, `like` bighorn_female
with no `scale`), so its game model is the ewe's size and the game draws it
at 0.62 of that. Its sheet is drawn at the ewe's pixel scale and place, and
its side outline matches hers within a pixel or two everywhere but the horns
and ears (IoU 0.92 between the two masks), so the lamb is the ewe's build
(bighorn_female.py over bighorn.py) at her SCALE, traced at 1.6 m like her,
with what differs: horn buds in place of her horns, much bigger ears standing
out to the sides, bigger and rounder eyes, a skull a little wider over the
eyes (its front panel), and a paler fawn coat.

The side panel's backdrop lightens toward the middle as on the ewe's sheet:
the side REFS uses the corner cut above the belly and the saturation cut below
it (refs/bighorn_juvenile_side_mask.png).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import bighorn as base  # noqa: E402
import bighorn_female as ewe  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "bighorn_juvenile"
TITLE = "Bighorn (lamb)"
GAME_CREATURE = "bighorn_juvenile"
SCALE = ewe.SCALE  # the library form has no `scale`: the ewe's model size, drawn at 0.62 in game
HEAD_FOCUS = ewe.HEAD_FOCUS
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/bighorn_juvenile_sheet.jpg", crop=(1100, 40, 1740, 590), nose_px=39, rump_px=597,
                 ground_px=530, nose_z=-0.99, length=1.6, mask="refs/bighorn_juvenile_side_mask.png"),
    "top": dict(image="refs/bighorn_juvenile_sheet.jpg", crop=(200, 700, 860, 1000), nose_px=20, rump_px=631,
                mid_px=152, nose_z=-0.99, length=1.6, bg="rows"),
}

# for views.py
EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(  # medians over patches of its side panel: a pale fawn coat, darker legs
    COAT=rgb(186, 158, 124),
    COAT_TOP=rgb(204, 176, 140),
    COAT_SHADE=rgb(142, 112, 86),
    BELLY=rgb(140, 104, 76),
    FACE=rgb(174, 144, 110),
    FACE_SHADE=rgb(140, 112, 86),
    LEG=rgb(140, 108, 80),
    LEG_SHADE=rgb(118, 94, 74),
    TAIL=rgb(190, 160, 124),
    EAR_IN=rgb(204, 168, 130),
    HORN=rgb(150, 124, 98),
    HORN_RIDGE=rgb(132, 108, 86),
    HORN_TIP=rgb(166, 142, 116),
)
ACCENTS = [base.NOSE, base.HOOF, base.EYE]  # no HORN_RIDGE: too near the coat (see bighorn.py)

# Horn buds: short cones up and a little out and back off the forehead, tips at
# y 1.39 in the side panel and +-0.10 in the front panel.
HORN_PATH = [
    (0.045, 1.245, -0.765, 0.030),
    (0.062, 1.325, -0.748, 0.028),
    (0.080, 1.362, -0.728, 0.020),
    (0.094, 1.385, -0.708, 0.010),
]

# Big ears, out to the sides: front panel tips at +-0.30, y 1.33; side tip at z -0.52.
EAR_BASE = np.array([0.085, 1.215, -0.64])
EAR_TIP = np.array([0.30, 1.33, -0.53])
EAR_W = 1.6

# Bigger, rounder eyes than the adults' (the user asked for this on the elk calf).
EYE_SIZE = (0.046, 0.040)

# The ewe's head, a little wider over the eyes (its front panel: 0.142 at y 1.13 against her 0.128).
HEAD = [(s, (w * (1.06 if s <= 0.3 else 1.0), a, b, br, j)) for s, (w, a, b, br, j) in ewe.HEAD]

BONES = ewe.BONES
FEED = dict(ewe.FEED)

SWAP = dict(ewe.SWAP, HORN_PATH=HORN_PATH, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP, EAR_W=EAR_W, EYE_SIZE=EYE_SIZE,
            HEAD=HEAD, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=18.0, rest=False):
    V, T, C = swapped(base, SWAP, base.build, level, head_turn=head_turn, rest=rest, scale=SCALE)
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

"""Bighorn ewe, traced from refs/bighorn_female_sheet.jpg (the user's four-view sheet).

The bighorn's female form (library bighorn_female, `like` bighorn at 0.82).
Her sheet is drawn at the ram's pixel scale and place, and her side outline
matches his to a pixel or two everywhere but the horns, the neck and the
withers (IoU 0.91 between the two masks), so she is traced at his 1.6 m and
nose position and takes his body section, legs, tail, eyes and rig. What
differs: short ridged horns that rise off the forehead and sweep back and a
little out, where he has a full curl; a slimmer neck whose crest runs down
from behind the ears; withers 2-3 cm lower; a narrower head (from her front
panel) with a narrower muzzle; bigger ears; and a coat a shade lighter.
Like the steppe ewe she swaps the ram module's tables for the length of
build().

Her side panel's backdrop lightens toward the middle: the corner cut takes the
gap between the legs in and the saturation cut loses the white muzzle and
rump, so the side REFS uses a mask made of the corner cut above the belly and
the saturation cut below it (refs/bighorn_female_side_mask.png).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import bighorn as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "bighorn_female"
TITLE = "Bighorn (ewe)"
GAME_CREATURE = "bighorn_female"
# the ram's SCALE times the library form's `scale` (0.82)
SCALE = base.SCALE * 0.82
HEAD_FOCUS = (0.0, 1.12 * SCALE, -0.80 * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/bighorn_female_sheet.jpg", crop=(1100, 40, 1740, 590), nose_px=39, rump_px=597,
                 ground_px=530, nose_z=-0.99, length=1.6, mask="refs/bighorn_female_side_mask.png"),
    "top": dict(image="refs/bighorn_female_sheet.jpg", crop=(200, 700, 860, 1000), nose_px=20, rump_px=631,
                mid_px=152, nose_z=-0.99, length=1.6, bg="rows"),
}

# for views.py
EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(  # medians over patches of her side panel: a shade lighter than his
    COAT=rgb(166, 126, 92),
    COAT_TOP=rgb(184, 144, 108),
    FACE=rgb(148, 108, 78),
    HORN=rgb(166, 134, 98),
    HORN_RIDGE=rgb(142, 112, 80),
    HORN_TIP=rgb(190, 166, 130),
)
ACCENTS = [base.NOSE, base.HOOF, base.EYE]  # no HORN_RIDGE: too near the coat (see bighorn.py)

# His rings with the withers 2-3 cm lower and the belly a centimetre higher
# at z 0.16; behind z 0.05 the outlines agree.
BODY = [
    (-0.63, 0.94, 0.70, 0.10, 0.5),
    (-0.57, 1.01, 0.58, 0.165, 0.45),
    (-0.46, 1.06, 0.52, 0.20, 0.42),
    (-0.31, 1.073, 0.50, 0.22, 0.45),
    (-0.15, 1.05, 0.50, 0.21, 0.5),
    (0.01, 1.034, 0.495, 0.228, 0.55),
    (0.16, 1.048, 0.515, 0.218, 0.55),
] + list(base.BODY[7:])
# the shoulder blade's top row lowered with the withers
FORE = [(x, z, y - (0.025 if y > 0.9 else 0.0), w, f, b) for x, z, y, w, f, b in base.FORE]

NECK = [  # z, crest, throat, half-width: from her side columns; the crest runs down from behind the ears
    (-0.42, 1.075, 0.53, 0.16),  # inside the chest
    (-0.52, 1.145, 0.60, 0.14),
    (-0.60, 1.205, 0.71, 0.12),
    (-0.67, 1.245, 0.81, 0.105),
    (-0.73, 1.25, 0.91, 0.092),  # into the back of the head
]

# His head rows narrowed to her front panel (0.12-0.127 at the eyes against
# his 0.13-0.135), the muzzle narrowest (0.055 at the pad).
HEAD = [(s, (w * k, a, b, br, j)) for (s, (w, a, b, br, j)), k in
        zip(base.HEAD, (0.94, 0.94, 0.94, 0.94, 0.93, 0.92, 0.9, 0.9, 0.9))]

# bigger ears, out and a little up and back: front panel tips at +-0.25
EAR_BASE = np.array([0.08, 1.21, -0.64])
EAR_TIP = np.array([0.245, 1.285, -0.59])
EAR_W = 1.15

# Her horn's centreline (one side, +x) and radius: from inside the skull, up
# off the forehead ahead of the ears, then back and a little out in one arc to
# a tip over the neck. y and z from the side panel, x from the front panel
# (the arc's top at +-0.14, tips at +-0.26), radius from the band's depth.
HORN_PATH = [
    (0.045, 1.245, -0.785, 0.032),
    (0.060, 1.325, -0.765, 0.034),
    (0.085, 1.372, -0.728, 0.031),
    (0.120, 1.405, -0.670, 0.027),
    (0.165, 1.420, -0.592, 0.022),
    (0.215, 1.412, -0.512, 0.016),
    (0.258, 1.392, -0.448, 0.009),
]

# The ram's rig (the bighorn's bones): his joints carry over, since she is
# traced at his size and place. export.py reads a blend as game metres on
# the scaled model, so the blends shrink with her SCALE.
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = dict(base.FEED)

SWAP = dict(BODY=BODY, FORE=FORE, NECK=NECK, HEAD=HEAD, HORN_PATH=HORN_PATH, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP,
            EAR_W=EAR_W, BONES=BONES, **COLOURS)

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

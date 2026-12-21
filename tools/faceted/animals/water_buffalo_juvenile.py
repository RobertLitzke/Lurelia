"""Water buffalo calf, from refs/water_buffalo_juvenile_sheet.jpg: a form of the cow
(water_buffalo_female.py), which is a form of the bull (water_buffalo.py).

The calf's sheet draws the cow's body at the cow's size (side outline IoU 0.90
against the bull's, the same differences as hers), so it is traced at the bull's
length and nose position and built with her tables. The game draws a juvenile at
0.62 of its model, and the voxel calf is the cow's size, so SCALE is hers. What
differs: short horn nubs from the corners of the crown (front panel: out to
+-0.42, tips at 1.79 m), bigger ears standing out level (tips at +-0.57 and
1.48 m), bigger eyes (the skill's juvenile rule) and no udder.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import water_buffalo as base  # noqa: E402
import water_buffalo_female as cow  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "water_buffalo_juvenile"
TITLE = "Water buffalo calf"
GAME_CREATURE = "water_buffalo_juvenile"
_MASKS = "refs/water_buffalo_juvenile_"
REFS = {
    "side": dict(base.REFS["side"], image="refs/water_buffalo_juvenile_sheet.jpg", nose_px=24, rump_px=682,
                 ground_px=468, mask=_MASKS + "side_mask.png"),
    # drawn 1% smaller than the bull's top panel; the mask is the upper half mirrored
    "top": dict(base.REFS["top"], image="refs/water_buffalo_juvenile_sheet.jpg", nose_px=17, rump_px=689, mid_px=171,
                mask=_MASKS + "top_mask.png"),
}
SCALE = cow.SCALE
HEAD_FOCUS = cow.HEAD_FOCUS
ACCENTS = base.ACCENTS
# the head's axis, for views.py's eye.png
EYE_S, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at
FEED = base.FEED
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = cow.BONES

HORN_PATH = [(0.12, 1.625, -1.23), (0.24, 1.66, -1.21), (0.33, 1.70, -1.18), (0.39, 1.755, -1.15),
             (0.41, 1.80, -1.12)]
HORN_SIZE = [(0.045, 0.045), (0.042, 0.04), (0.034, 0.032), (0.024, 0.022), (0.012, 0.011)]
HORN_FAR = (0, 2, 4)


def build(level=0, head_turn=15.0, shape=None, rest=False):
    return swapped(base, dict(BODY=cow.BODY, NECK=cow.NECK, HEAD=cow.HEAD, HORN_PATH=HORN_PATH, HORN_SIZE=HORN_SIZE,
                              HORN_FAR=HORN_FAR, HORN_SIDES=6, EYE_K=1.35, EAR_W=1.35,
                              EAR_BASE=(0.16, 1.46, -1.23), EAR_TIP=(0.56, 1.46, -1.18)),
                   base.build, level, head_turn, shape, rest, SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

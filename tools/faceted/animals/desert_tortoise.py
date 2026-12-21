"""Desert tortoise: a form of the land tortoise (tortoise.py), with no sheet of its own.

library/creatures/desert_tortoise.json is `like: tortoise` at `scale` 0.75:
sandier, with a taller, narrower dome (its voxel shell is 0.96 as wide and
1.12 as tall as the tortoise's). So this is the tortoise's code and rig at
0.75, its dome a sixth higher over the rim and its plan 0.955 as wide, and
every colour moved by the square root of the ratio of the desert entry's
material to the tortoise entry's (shell, rim, skin, scale), so the sheet's
shading stays.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import tortoise as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "desert_tortoise"
TITLE = "Desert tortoise"
GAME_CREATURE = "desert_tortoise"
K = 0.75  # the library entry's scale over the tortoise
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the tortoise's sheet: overlay.py shows how far this one departs from it
# joints scale in build(); blends are in the game's metres, so they scale here
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
# views.py's eye.png
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at


def ratio(new, old):
    return np.array(new, float) / np.array(old, float)


# library/creatures: desert_tortoise's colours over tortoise's, per material
SHELL_K = ratio((150, 120, 80), (128, 96, 60))
RIM_K = ratio((128, 96, 60), (96, 74, 48))
SKIN_K = ratio((168, 140, 104), (140, 118, 96))
SCALE_K = ratio((140, 114, 82), (104, 86, 66))
WHICH = {
    "SHELL": SHELL_K, "GOLD": SHELL_K, "OLIVE": SHELL_K, "UMBER": SHELL_K,
    "MARGIN": RIM_K, "RIM_UNDER": RIM_K, "BRIDGE": RIM_K,
    "SKIN": SKIN_K, "SKIN_LIGHT": SKIN_K, "SKIN_DARK": SKIN_K, "BEAK": SKIN_K, "FOOT": SKIN_K,
    "SCALE_COL": SCALE_K, "CLAW": SCALE_K,
}
# half the ratio (its square root): the whole ratio on the sheet's lighter
# colours washed the shell out to straw
COLOURS = {n: np.clip(getattr(base, n) * np.sqrt(k), 0, 1) for n, k in WHICH.items()}
ACCENTS = [base.EYE, COLOURS["CLAW"]]

SHAPE = dict(DOME=1.16, NARROW=0.955)  # a taller, narrower dome


def build(level=0, head_turn=20.0, rest=False):
    return swapped(base, dict(COLOURS, **SHAPE, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

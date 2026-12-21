"""Lion's mane jelly: moon_jelly.py's builder through `_form.swapped`, with
its own tables and colours, after library/creatures/lions_mane_jelly.json
(no sheet).

The entry: a crimson-gold bell about 1.5 m across, a shallow dome with a
scalloped rim of eight lobes that glows faintly, a mass of frilled crimson
and orange oral arms hanging from the middle like curtains, and eight
clusters of long, fine pale yellow-red tentacles trailing to the ground of
its 2.5 m box. Same one-bone rig as the moon jelly (`body`, root), so every
part is `body:rigid`.

SCALE: the voxel bell is 9.6 voxels of 0.08 m in radius, 0.768 m, against the
moon jelly's traced 0.161, so 4.77. The tables below are in the moon jelly's
traced metres: the bell is the voxel ellipsoid's cap (centre 22.5 voxels up,
radii 9.6 and 8, cut off at 21), the subumbrella the air ellipsoid carved
under it, the arms down to 8 voxels and the tentacles to 1 or 2.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import moon_jelly as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "lions_mane_jelly"
TITLE = "Lion's mane jelly"
GAME_CREATURE = "lions_mane_jelly"
SCALE = 0.768 / 0.161
REFS = {}
BONES = base.BONES                       # blend 0: nothing to rescale
HEAD_FOCUS = (0.0, 0.43 * SCALE, 0.0)
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# the entry's colours
BELL = rgb(176, 48, 38)
CROWN = rgb(196, 74, 40)
RIM = rgb(236, 150, 60)       # glows 0.3 in the entry
UNDER = rgb(146, 38, 32)
ARM = rgb(226, 128, 52)
FRILL = rgb(244, 176, 80)
TENT = rgb(240, 184, 96)
TENT2 = rgb(232, 150, 100)
ACCENTS = []
_nearest = nearest_glow(dict(bell=BELL, crown=CROWN, rim=RIM, under=UNDER, arm=ARM, frill=FRILL, tent=TENT, tent2=TENT2),
                        dict(rim=0.3))


def glow(c):
    """The rim's 0.3, only for colours close to it: the orange arms are about
    as near the rim's orange as their own, and half of them glowed."""
    return _nearest(c) if np.abs(np.asarray(c, float) - RIM).sum() < 0.06 else 0.0


def _cap(y, cy=22.5 * 0.08 / SCALE, rx=0.161, ry=8 * 0.08 / SCALE):
    return round(rx * math.sqrt(max(0.0, 1 - ((y - cy) / ry) ** 2)), 4)


RIM_Y = 21.0 * 0.08 / SCALE              # 0.352
APEX = 30.5 * 0.08 / SCALE               # 0.512
PROFILE = [(_cap(y), round(y, 4)) for y in (0.505, 0.490, 0.466, 0.436, 0.405, 0.380, 0.362)] + [(0.152, RIM_Y)]
UNDER_PROFILE = [(0.136, RIM_Y + 0.004), (0.104, 0.385), (0.052, 0.404)]
UNDER_TOP = 0.412

# eight clusters of five, between the lobes' middles (in the notches), as the
# voxel ones hang in pairs at every 45 degrees
TENTS = [(45 * c + d, 0.300 + 0.034 * ((c * 5 + i) * 7 % 5) / 4, (c * 5 + i) * 1.3)
         for c in range(8) for i, d in enumerate((-9, -4.5, 0, 4.5, 9))]

SWAPS = dict(
    SCALE=SCALE,
    APEX=APEX, PROFILE=PROFILE, UNDER_PROFILE=UNDER_PROFILE, UNDER_TOP=UNDER_TOP,
    # eight deep lobes: the notches (odd points, at 22.5 + 45k) draw in and up
    LOBE_DROP=0.006, LOBE_RISE=0.016, LOBE_IN=0.030,
    TOP=CROWN, SIDE=BELL, RIM=RIM, UNDER=UNDER, CROWN=None,
    TOP_FROM=0.47, RIM_FROM=RIM_Y + 0.030,
    GONADS=False,
    ARMS=[22.5 + 45 * k for k in range(8)], ARM_COL=[ARM, rgb(208, 96, 44)], FRILL=FRILL,
    ARM_TOP=0.405, ARM_BOTTOM=8 * 0.08 / SCALE, ARM_R0=0.016, ARM_R1=0.050,
    ARM_W0=0.013, ARM_W1=0.020, ARM_FRILL=0.32, ARM_TWIST=0.7, ARM_SWAY=0.014,
    ARM_N=7, ARM_N_FAR=4,
    TENTS=TENTS, TENTS_FAR=3, TENT_COLS=[TENT, TENT2],
    TENT_R=0.140, TENT_TOP=RIM_Y + 0.006, TENT_W=0.0016, TENT_TH=0.0007,
    TENT_SWAY=0.020, TENT_OUT=0.012, TENT_N=4, TENT_N_FAR=3,
)


def build(level=0, head_turn=0.0, rest=False):
    return swapped(base, SWAPS, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

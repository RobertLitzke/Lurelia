"""Ice elk: the bull elk (elk.py) in glacier blue, with glowing ice antlers.

library/creatures/ice_elk.json is the elk with coat 132,192,238 (glow 0.4),
belly 176,226,255 (0.5), mane 150,216,255 (0.7), rump 190,236,255 (0.5),
leg 60,120,200 (0.3) and antler 170,245,255 (1.6). Each colour here takes the
glow of the entry colour it stands for (`_form.nearest_glow`).

The bull elk is 1,860 triangles near and the voxel ice elk 1,718, so this one
draws the antlers at the elk's far level (fewer tines and rings, which reads
as ice) and its legs with five-sided rings (`elk.LEG_SIDES`): 1,623 near.
The cow and calf (ice_elk_female.py, ice_elk_juvenile.py) take ICE.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import elk as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "ice_elk"
TITLE = "Ice elk"
GAME_CREATURE = "ice_elk"
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = getattr(base, "FEED", {})

# the elk modules' colour names; elk.py, cow_elk.py and elk_juvenile.py share them
ICE = dict(
    COAT=rgb(132, 192, 238),
    COAT_TOP=rgb(150, 204, 244),
    HIND_LEG=rgb(72, 134, 208),
    COAT_DARK=rgb(108, 168, 226),
    MANE=rgb(150, 216, 255),     # the bright rime mane
    FACE=rgb(124, 184, 232),
    MUZZLE=rgb(156, 208, 242),
    NOSE_PAD=rgb(40, 62, 96),
    NOSE=rgb(24, 34, 54),
    LEG=rgb(60, 120, 200),
    HOOF=rgb(34, 52, 84),
    RUMP=rgb(190, 236, 255),
    ANT_BASE=rgb(140, 222, 248),
    ANT_MID=rgb(170, 245, 255),
    ANT_TIP=rgb(214, 252, 255),
    EAR_IN=rgb(100, 152, 212),
)
ICE_GLOW = dict(COAT=0.4, COAT_TOP=0.4, COAT_DARK=0.4, FACE=0.4, MUZZLE=0.5, MANE=0.7, RUMP=0.5,
                LEG=0.3, HIND_LEG=0.3, EAR_IN=0.3, ANT_BASE=1.6, ANT_MID=1.6, ANT_TIP=1.6)
ACCENTS = [ICE["NOSE"], ICE["NOSE_PAD"], ICE["HOOF"]]
glow = nearest_glow(ICE, ICE_GLOW)


def far_antler(m, level, side, _plain=base.antler):
    _plain(m, 1, side)


def ice_horn(m, pts, r0, r1, sides, tip_len, base_col, tip_from=0.55, mid_col=None, tip_col=None, _plain=base.horn):
    """kit.horn with ICE in place of its ivory defaults (the elk's tines take them)."""
    _plain(m, pts, r0, r1, sides, tip_len, base_col, tip_from,
           ICE["ANT_MID"] if mid_col is None else mid_col, ICE["ANT_TIP"] if tip_col is None else tip_col)


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    """elk.build in ICE colours, far-level antlers and five-sided legs, put back afterwards."""
    return swapped(base, dict(ICE, antler=far_antler, horn=ice_horn, LEG_SIDES=5), base.build, level, head_turn, antlers, shape, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

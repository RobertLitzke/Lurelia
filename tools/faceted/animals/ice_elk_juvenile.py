"""Ice elk calf: the elk calf (elk_juvenile.py) in the ice elk's colours, with
glowing white spots.

library/creatures/ice_elk_juvenile.json is the elk calf with coat 110,176,232
(glow 0.35), spot 220,248,255 (0.9), belly 190,232,255 and leg 70,130,205
(0.3). The voxel calf has two rows of spots along the back; here one row runs
along each upper flank, each spot a diamond cone seated on the body with surface_hit, as on the whitetail
fawn (deer_juvenile.py), 8 triangles apiece. The plain calf is 1,238
triangles near, the voxel form's count exactly, so five-sided leg rings
(`elk_juvenile.LEG_SIDES`) pay for eight spots near, six far.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import elk_juvenile as base  # noqa: E402
import ice_elk  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb, skin, surface_hit, unit  # noqa: E402

NAME = "ice_elk_juvenile"
TITLE = "Ice elk calf"
GAME_CREATURE = "ice_elk_juvenile"
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = getattr(base, "FEED", {})

SPOT = rgb(220, 248, 255)
CALF = dict(ice_elk.ICE, COAT=rgb(110, 176, 232), COAT_TOP=rgb(126, 188, 238), COAT_DARK=rgb(92, 156, 220),
            FACE=rgb(104, 168, 226), MUZZLE=rgb(150, 204, 242), RUMP=rgb(190, 232, 255),
            LEG=rgb(70, 130, 205), HIND_LEG=rgb(80, 140, 210))
ACCENTS = ice_elk.ACCENTS + [SPOT]
glow = nearest_glow(dict(CALF, SPOT=SPOT), dict(ice_elk.ICE_GLOW, COAT=0.35, COAT_TOP=0.35, COAT_DARK=0.35,
                                                 FACE=0.35, SPOT=0.9))

# a row along the upper flank, as the voxel calf's side row: (height, z) in the calf's metres
SPOTS_NEAR = [(1.60, z) for z in (-0.50, -0.10, 0.30, 0.68)]
SPOTS_FAR = [(1.60, z) for z in (-0.4, 0.1, 0.6)]


def add_spots(m, level):
    BV = m.V[-1]
    BT = m.T[-1] - (m.nv - len(BV))
    for y, z in (SPOTS_NEAR if level == 0 else SPOTS_FAR):
        for side in (-1, 1):
            hit = surface_hit(BV, BT, np.array([side * 2.0, y, z]), np.array([-side * 1.0, 0.0, 0.0]))
            if hit is None or hit[0] is None:
                continue
            c, n = hit
            t1 = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])
            t2 = unit(np.cross(n, t1))
            ring = np.array([c + n * 0.008 + t1 * 0.10 * np.cos(q) + t2 * 0.065 * np.sin(q)
                             for q in np.arange(4) * np.pi / 2])
            skin(m, [ring], lambda *_: SPOT, start=c - n * 0.03, end="flat")


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
    plain = base.body

    def body(m, lv):
        plain(m, lv)
        add_spots(m, lv)

    return swapped(base, dict(CALF, LEG_SIDES=5, body=body), base.build, level, head_turn, antlers, shape, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

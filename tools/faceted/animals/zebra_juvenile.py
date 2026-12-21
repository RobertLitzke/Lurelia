"""Zebra foal: zebra.py's parts on the foal's tables (horse_juvenile.py), with no sheet.

The foal's long legs, short body, big head, eyes and ears, and its rig and
graze numbers, striped by zebra.py's code: brown stripes on cream, as
library/creatures/zebra_juvenile.json has them (coat 238,228,208, stripe
118,82,56, mane 110,78,54, muzzle 70,52,40). The library form has no `scale`:
the game draws it at a juvenile's 0.62, so it is built at the voxel foal
model's size, the faceted foal's (tools/faceted/sizes.json) times the zebra's 0.92.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import horse_juvenile as foal  # noqa: E402
import zebra  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "zebra_juvenile"
TITLE = "Zebra foal"
GAME_CREATURE = "zebra_juvenile"
SCALE = round(foal.SCALE * 1.1761 * zebra.K, 4)
REFS = {}

COLOURS = dict(
    WHITE=rgb(238, 228, 208),
    WHITE_LOW=rgb(224, 212, 192),
    BLACK=rgb(118, 82, 56),
    MANE_TIP=rgb(96, 66, 46),
    MUZZLE=rgb(70, 52, 40),
    EAR_IN=rgb(214, 202, 184),
    HOOF=rgb(64, 52, 44),
    LID=rgb(44, 32, 26),
)
ACCENTS = [COLOURS["BLACK"], COLOURS["HOOF"], COLOURS["LID"], zebra.EYE]

# The foal's neck joint 7 cm further back in the chest, and a little less crouch: with the
# foal's own numbers the muzzle stopped 6 cm over the grass (searched by posing the export)
NECK_AT = (0.0, 1.05, -0.43)
BONES = [(b, p, NECK_AT if b == "neck" else j, L * SCALE / foal.SCALE) for b, p, j, L in foal.BONES]
FEED = {"feed_head": -0.3, "feed_crouch": 0.06}
RANGES = foal.RANGES
TAGS = foal.TAGS
JOINTS = zebra.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = foal.HEAD_BACK, foal.HEAD_NOSE, foal.EYE_S, foal.head_at
HEAD_FOCUS = tuple(np.array(foal.HEAD_FOCUS) * SCALE)


# A foal's stripes are fewer and broader, which also keeps it near the voxel foal's count
STRIPES = dict(PERIOD=0.22, LEG_BANDS=3, HIND_BANDS=4, FACE_BANDS=2)


def build(level=0, head_turn=22.0, rest=False):
    return swapped(zebra, dict(COLOURS, **STRIPES, B=foal, SCALE=SCALE, NECK_AT=NECK_AT), zebra.build, level, head_turn,
                   rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

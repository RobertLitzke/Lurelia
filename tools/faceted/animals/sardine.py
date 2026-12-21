"""Sardine: the herring shoal's fish (herring.py through herring_shoal.py) at
0.55, bluer, with a row of dark spots along each flank.

library/creatures/sardine.json is `like` herring_shoal at scale 0.55, with a
bluer back (herring 72,102,132), a brighter silver (192,200,212) and fins in
the back's colour. The fins stay translucent here, leaning to that blue. The
spots run along the top of the flank just under the back's edge, from behind
the gill cover to over the anal fin, as on a European pilchard: five a side,
each a three-sided point, paid for by dropping the small pelvic fins so the
near level stays under the voxel sardine's 184 triangles.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import herring as base  # noqa: E402
import herring_shoal as parent  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "sardine"
TITLE = "Sardine"
GAME_CREATURE = "sardine"
K = 0.55                         # the entry's scale, on the herring shoal
SCALE = parent.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * SCALE / base.SCALE)
REFS = base.REFS
# blends are game metres on the scaled model: the herring's times SCALE over its SCALE
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

COLOURS = dict(
    BACK=rgb(64, 96, 132),        # the entry's herring (72,102,132), a shade deeper
    SILVER=rgb(186, 194, 206),    # the entry's silver, toward the herring's flank shading
    BELLY=rgb(212, 218, 228),
    CHEEK=rgb(190, 204, 214),
    SNOUT=rgb(58, 76, 102),
    FIN=rgb(150, 160, 174),       # translucent, leaning to the back's blue
    SHEEN=[rgb(176, 202, 206), rgb(204, 190, 206), rgb(168, 188, 218)],
)
# The row of spots, in the herring's traced metres: under the back's edge
# (herring.UPPER of the depth down) on the silver, from behind the gill cover
# back. Near level only: at the far level they are under a pixel.
SPOTS = [(-0.070, 0.085), (-0.042, 0.086), (-0.014, 0.086), (0.014, 0.084), (0.042, 0.081)]
SPOT_R = 0.0060                  # traced metres: 3.3 mm from the middle on the sardine
ACCENTS = base.ACCENTS


def build(level=0, head_turn=0.0, rest=False):
    swaps = dict(COLOURS, SCALE=SCALE, BONES=BONES, SPOTS=SPOTS, SPOT_R=SPOT_R, PELVICS=False)
    return swapped(base, swaps, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

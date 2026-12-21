"""The brown monkey of the river jungle: the macaque (macaque.py) recoloured, at 1/1.05 of it.

No sheet. library/creatures/macaque.json is the monkey at scale 1.05, so the
monkey is the macaque's mesh, rig and tables at SCALE / 1.05, in the monkey
entry's colours (coat 122,98,62, belly 186,164,134, face 196,158,140, dark
36,28,24). Its notes have it going on all fours with its tail up behind it,
so the tail is swapped for one that leaves the rump level and curls up, as
the voxel monkey's does; the rest is the macaque's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import macaque as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "monkey"
TITLE = "Monkey"
GAME_CREATURE = "monkey"
K = 1.0 / 1.05  # macaque.json is the monkey at 1.05
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the macaque's sheet: the outline but for the tail
BONES = [(b, p, j, blend * K) for b, p, j, blend in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
# for views.py's eye.png
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

COAT = rgb(122, 98, 62)
BELLY = rgb(186, 164, 134)
FACE = rgb(196, 158, 140)
DARK = rgb(36, 28, 24)

COLOURS = dict(
    COAT=COAT,
    COAT_TOP=mix(COAT, rgb(150, 124, 84), 0.6),  # the sunlit back
    SHADE=mix(COAT, BELLY, 0.35),
    CHEST=mix(BELLY, COAT, 0.25),
    LEG=mix(COAT, DARK, 0.18),
    HAND=mix(COAT, DARK, 0.45),
    FINGER=mix(COAT, DARK, 0.65),
    CROWN=mix(COAT, DARK, 0.08),
    CHEEK=mix(BELLY, COAT, 0.35),
    FACE=FACE,
    MUZZLE=mix(FACE, BELLY, 0.2),
    BROW=mix(BELLY, COAT, 0.15),
    SOCKET=mix(FACE, DARK, 0.18),
    NOSE=mix(FACE, DARK, 0.45),
    EAR=mix(FACE, COAT, 0.25),
    EAR_IN=mix(FACE, DARK, 0.30),
    TAIL_COL=COAT,
    TAIL_TIP=mix(COAT, DARK, 0.25),
    LID=DARK,
)
ACCENTS = [COLOURS["LID"], base.EYE]

# the tail up behind: out of the rump level, then rising and curling over at the tip
TAIL = dict(
    TAIL_PX=[(530, 118, 16), (562, 122, 16), (602, 112, 14.5), (636, 88, 12.5), (656, 56, 10.5), (664, 26, 8.5)],
    TAIL_TIP_PX=(660, 6),
    TAIL_DARK=900,  # no dark tip: TAIL_TIP never shows
)


def tail(m, level):
    """macaque.tail on this module's path, with its own far-level picks (six rings, not nine)."""
    path = [np.array([0.0, base.Y(y), base.Z(x)]) for x, y, _ in TAIL["TAIL_PX"]]
    radii = [r * base.K for _, _, r in TAIL["TAIL_PX"]]
    tip = np.array([0.0, base.Y(TAIL["TAIL_TIP_PX"][1]), base.Z(TAIL["TAIL_TIP_PX"][0])])
    base.tail_skin(m, level, path, radii, (0, 2, 3, 4, 5), lambda *_: COLOURS["TAIL_COL"], tip)


def build(level=0, head_turn=20.0, rest=False):
    """macaque.build with this module's colours, tail and size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE, tail=tail, **TAIL), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

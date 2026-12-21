"""Sea lion bull: the sea lion's male form (sea_lion.py), with no sheet of its own.

library/creatures/sea_lion_male.json is `like: sea_lion` at `scale` 1.3, its
voxel form a thick maned neck and chest and a raised crest on the crown. So
this is the sea lion's code and rig at 1.3, changed only where a bull differs,
and kept a modest variation:

- the neck and shoulders heavier: the neck rings a fifth wider and a tenth
  deeper, the chest and shoulders a tenth more, back to the cow's body by
  the middle of the back;
- a raised forehead crest: the crown rows stand 3-4 cm higher over the eyes
  and behind them, and the head is a little wider;
- a darker brown coat, the neck and crest the darkest.

Everything else (flippers, eyes, ears, joints) is the cow's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sea_lion as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "sea_lion_male"
TITLE = "Sea lion bull"
GAME_CREATURE = "sea_lion_male"
K = 1.3  # the library entry's scale over the sea lion
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the cow's sheet: overlay.py shows how far the bull departs from it
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# darker brown, the neck and crest darkest
COLOURS = dict(
    TAN=rgb(150, 110, 74),
    PALE=rgb(178, 146, 110),
    TAWNY=rgb(126, 88, 58),
    BROWN=rgb(104, 70, 46),
    DARK=rgb(80, 54, 38),
    GREYBACK=rgb(132, 106, 82),
    FLIPPER=rgb(92, 66, 48),
    FLIPPER_DARK=rgb(70, 54, 44),
)
NECK_DARK = rgb(92, 62, 42)
ACCENTS = base.ACCENTS
# for views.py's eye.png
head_at, EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE = base.head_at, base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE


def heavier(i):
    """How much heavier ring i of the spine is: (width, depth) factors."""
    w = [1.12, 1.16, 1.20, 1.20, 1.18, 1.15, 1.12, 1.09, 1.05, 1.02]
    d = [1.06, 1.08, 1.10, 1.10, 1.10, 1.09, 1.07, 1.05, 1.03, 1.01]
    return (w[i], d[i]) if i < len(w) else (1.0, 1.0)


SPINE = [(z, y, dep * heavier(i)[1], w * heavier(i)[0], keel)
         for i, (z, y, dep, w, keel) in enumerate(base.SPINE)]

CREST = {0.0: 0.012, 0.15: 0.035, 0.32: 0.045, 0.48: 0.030, 0.60: 0.010}  # on the forehead, not the nape
HEAD = [(s, (w * 1.06, a + CREST.get(s, 0.0), b * 1.04, brow, jaw)) for s, (w, a, b, brow, jaw) in base.HEAD]

base_coat = base.coat


def coat(c):
    """The cow's coat in the bull's browns, the neck darkened further."""
    col = base_coat(c)
    neck = float(np.clip((c[1] - 0.6) / 0.5, 0.0, 1.0)) * float(np.clip((0.05 - c[2]) / 0.3, 0.0, 1.0))
    return mix(col, NECK_DARK, 0.35 * neck)


base_head_colour = base.head_colour


def head_colour(c, s, side_j):
    col = base_head_colour(c, s, side_j)
    return mix(col, NECK_DARK, 0.4 * max(0.0, 1.0 - s / 0.45))  # the crest and crown


BONES = [(b, p, j, blend * K) for b, p, j, blend in base.BONES]
SWAP = dict(SCALE=SCALE, SPINE=SPINE, HEAD=HEAD, BONES=BONES, coat=coat, head_colour=head_colour, **COLOURS)


def build(level=0, head_turn=12.0, rest=False):
    """sea_lion.build with this module's tables, colours and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

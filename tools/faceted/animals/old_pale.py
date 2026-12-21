"""Old Pale: the alligator (alligator.py) white and half as long again, with no sheet.

library/creatures/old_pale.json is `like: alligator` at `scale` 1.6, in white
hide (226,222,206), belly (240,236,226) and ridge (204,198,182), with a red
eye that glows a little (190,60,50, 0.4). The same mesh, rig and graze numbers
as the alligator, through `_form.swapped` on the crocodile with the alligator's
snout, at the alligator's SCALE x 1.6. The mouth line, lids and claws go to
pale pinks and greys so the face still reads on a white head.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import alligator  # noqa: E402
import crocodile as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "old_pale"
TITLE = "Old Pale"
GAME_CREATURE = "old_pale"
K = 1.6  # the entry's scale against the alligator
SCALE = alligator.SCALE * K
HEAD_FOCUS = tuple(np.array(alligator.HEAD_FOCUS) * K)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = alligator.FEED
# export.py reads a blend as game metres on the scaled model
BONES = [(b, p, j, bl * K) for b, p, j, bl in alligator.BONES]

HIDE = rgb(226, 222, 206)
BELLY = rgb(240, 236, 226)
RIDGE = rgb(204, 198, 182)
COLOURS = dict(
    HIDE=HIDE,
    HIDE_BACK=rgb(232, 228, 214),
    OLIVE=rgb(216, 214, 196),      # the scattered facets: a faint cream
    RIDGE=RIDGE,
    TAIL_DARK=rgb(212, 206, 190),
    BELLY=BELLY,
    JAW=mix(BELLY, HIDE, 0.45),
    LEG=rgb(220, 216, 200),
    CLAW=rgb(178, 166, 150),
    MOUTH=rgb(150, 116, 110),      # a pinkish mouth line
    NOSTRIL=rgb(132, 108, 100),
    LID=rgb(206, 170, 160),
    EYE=rgb(190, 60, 50),          # the entry's red eye, glowing 0.4
)
ACCENTS = [COLOURS["EYE"], COLOURS["LID"], COLOURS["MOUTH"]]
glow = nearest_glow(COLOURS, {"EYE": 0.4})


def _finer_body():
    """The crocodile's body with a ring between each pair over the shoulders, ribs and hips: the
    culled export came to 590 near at the plain rows, under the 609 floor."""
    rows = list(base.BODY)
    out = [rows[0], rows[1]]
    for a, b in zip(rows[1:5], rows[2:6]):
        out.append(tuple((x + y) / 2 for x, y in zip(a, b)))
        out.append(b)
    out.append(rows[6])
    return out


BODY = _finer_body()
FAR_BODY = (0, 3, 5, 9, 10)  # the plain far rows (0, 2, 3, 5, 6) in the finer table

SWAP = dict(alligator.SWAP, SCALE=SCALE, BONES=BONES, BODY=BODY, FAR_BODY=FAR_BODY, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """crocodile.build with the alligator's snout, this module's colours and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


def head_at(s):
    return swapped(base, SWAP, base.head_at, s)


EYE_S = base.EYE_S
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = alligator.HEAD_NOSE

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

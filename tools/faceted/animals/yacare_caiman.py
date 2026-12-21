"""Yacare caiman: the crocodile (crocodile.py) with paint and a middling snout, no sheet of its own.

library/creatures/yacare_caiman.json is its own voxel model on its own rig,
but the rig has the crocodile's bones (body, head, tail, tail_tip, four
one-bone legs), so the mesh file's joints serve it. Its notes describe a
crocodile's build: a long, fairly narrow snout between an alligator's and a
crocodile's, lower teeth showing along the jaw line, a low wide body with
scutes, a double tail crest merging to one toward the tip, and olive-brown
hide with dark crossbands over the flanks and tail. So this module changes
only those, through `_form.swapped`:

- the entry's colours, with the crossbands painted by place along z (each
  face takes the band its centre falls in, so the bands are blotchy at
  this face size);
- a snout between the two: the nose 4 cm back of the crocodile's and the rows
  ahead of the eyes a little wider;
- the size: 2.76 m long voxels against the crocodile's 4.08, so `SCALE` is the
  crocodile's times 2.76 / 4.08.

The teeth stay, as the notes have them showing.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import crocodile as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, smooth  # noqa: E402

NAME = "yacare_caiman"
TITLE = "Yacare caiman"
GAME_CREATURE = "yacare_caiman"
SCALE = base.SCALE * 2.76 / 4.08  # the voxel caiman's length over the voxel crocodile's
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) / base.SCALE * SCALE)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
# export.py reads each blend as game metres on the scaled model: shrink the crocodile's by the size ratio
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = base.FEED

# library/creatures/yacare_caiman.json
HIDE = rgb(84, 80, 52)
BAND = rgb(60, 57, 37)
BELLY = rgb(190, 182, 148)
COLOURS = dict(
    HIDE=HIDE,
    HIDE_BACK=rgb(90, 86, 56),
    OLIVE=rgb(92, 88, 54),
    RIDGE=rgb(62, 60, 40),
    TAIL_DARK=rgb(76, 72, 46),
    BELLY=BELLY,
    JAW=mix(BELLY, HIDE, 0.15),  # the notes: a yellowish-cream jaw
    LEG=rgb(80, 76, 50),
    CLAW=rgb(170, 160, 120),
    TOOTH=rgb(226, 220, 190),
    MOUTH=rgb(40, 36, 26),
    NOSTRIL=rgb(30, 28, 22),
    LID=rgb(58, 54, 36),
    EYE=base.EYE,
)
ACCENTS = [BAND * 0.85, COLOURS["EYE"], COLOURS["LID"], COLOURS["TOOTH"], COLOURS["MOUTH"]]

HEAD_NOSE = np.array([0.0, 0.63, -1.96])
NOSE_TIP = np.array([0.0, 0.665, -1.96])
HEAD = [  # s: half-width, above the axis, below it, brow: between the crocodile's and the alligator's
    (-0.04, (0.27, 0.22, 0.24, 1.00)),
    (0.15, (0.27, 0.27, 0.21, 1.02)),
    (0.30, (0.25, 0.24, 0.16, 1.16)),
    (0.48, (0.215, 0.20, 0.12, 1.00)),
    (0.66, (0.185, 0.15, 0.115, 0.98)),
    (0.84, (0.16, 0.135, 0.095, 1.00)),
    (0.95, (0.12, 0.11, 0.055, 1.02)),
]

BAND_P = 0.30  # the crossbands' spacing along the body and tail, traced metres
base_hide = base.hide


def hide(c, col):
    """The hide with dark crossbands from the shoulders to the tail's tip."""
    col = base_hide(c, col)
    z = float(c[2])
    if z > -0.75:
        q = (z + 0.75) / BAND_P
        if q - math.floor(q) < 0.45:
            col = BAND * 0.85  # a shade under the entry's band, or flat shading lost it
    return col


SWAP = dict(SCALE=SCALE, HEAD_NOSE=HEAD_NOSE, NOSE_TIP=NOSE_TIP, HEAD=HEAD, hide=hide, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """crocodile.build with this module's snout, paint and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


def head_at(s):
    return swapped(base, SWAP, base.head_at, s)


EYE_S = base.EYE_S
HEAD_BACK = base.HEAD_BACK

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

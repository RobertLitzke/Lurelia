"""American alligator: a form of the crocodile (crocodile.py), with no sheet of its own.

library/creatures/alligator.json is `like: crocodile` with no `scale`, so it
shares the crocodile's rig and size. Its notes give the differences, and this
module changes only those, through `_form.swapped`:

- near black, with a pale belly (the entry's colours);
- a broad, rounded U snout, shorter than the crocodile's: the head rows from
  the eyes forward wider, the nose 8 cm further back, a blunt rounded tip;
- the upper jaw overlaps the lower, so no teeth show: `teeth` is swapped for
  nothing and the lip band stays a dark mouth line.

Everything else (body, tail, legs, eyes, joints, graze numbers) is the crocodile's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import crocodile as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "alligator"
TITLE = "American alligator"
GAME_CREATURE = "alligator"
SCALE = base.SCALE  # the entry has no scale of its own: the crocodile's size
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS  # the crocodile's sheet: overlay.py shows how far the alligator departs from it
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = base.BONES
FEED = base.FEED

# library/creatures/alligator.json: hide (52, 56, 44), belly (196, 188, 156),
# ridge (36, 40, 32), eye (36, 28, 24)
HIDE = rgb(52, 56, 44)
BELLY = rgb(196, 188, 156)
RIDGE = rgb(36, 40, 32)
COLOURS = dict(
    HIDE=HIDE,
    HIDE_BACK=rgb(58, 62, 48),
    OLIVE=rgb(58, 62, 46),          # the scattered facets: barely greener than the hide
    RIDGE=RIDGE,
    TAIL_DARK=rgb(42, 46, 36),
    BELLY=BELLY,
    JAW=mix(BELLY, HIDE, 0.45),      # the lower jaw greys toward the dark hide
    LEG=rgb(48, 52, 41),
    CLAW=rgb(150, 146, 120),
    MOUTH=rgb(30, 28, 24),
    NOSTRIL=rgb(26, 26, 22),
    LID=rgb(34, 36, 30),
    EYE=base.EYE,
)
ACCENTS = [COLOURS["EYE"], COLOURS["LID"], COLOURS["MOUTH"]]

# the broad U snout: wider from the eyes forward, and shorter
HEAD_NOSE = np.array([0.0, 0.63, -1.92])
NOSE_TIP = np.array([0.0, 0.66, -1.92])
HEAD = [  # s: half-width, above the axis, below it, brow
    (-0.04, (0.28, 0.22, 0.24, 1.00)),
    (0.15, (0.28, 0.27, 0.21, 1.02)),
    (0.30, (0.26, 0.24, 0.16, 1.16)),
    (0.48, (0.235, 0.20, 0.125, 1.00)),
    (0.66, (0.215, 0.155, 0.12, 0.98)),
    (0.84, (0.19, 0.14, 0.10, 1.00)),
    (0.95, (0.15, 0.12, 0.06, 1.02)),  # a blunt, rounded front
]


def no_teeth(m, HV, HT, level):
    """The alligator's upper jaw hides its teeth."""


SWAP = dict(SCALE=SCALE, HEAD_NOSE=HEAD_NOSE, NOSE_TIP=NOSE_TIP, HEAD=HEAD, teeth=no_teeth, **COLOURS)


def build(level=0, head_turn=0.0, rest=False):
    """crocodile.build with this module's snout and colours, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


def head_at(s):
    return swapped(base, SWAP, base.head_at, s)


EYE_S = base.EYE_S
HEAD_BACK = base.HEAD_BACK

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

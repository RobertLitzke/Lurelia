"""Unicorn: the whitetail buck (deer.py) born white, with one horn and no antlers.

library/creatures/unicorn.json is the deer with coat and belly 240,236,228 and
a horn 244,236,214 glowing 1.1, a segment rising from the forehead steeply
forward (9.4 voxels up and 2.8 forward, about 0.45 m). Its legs keep the
deer's brown in the voxel entry; the notes say the animal is born white, so
here it is white all over, with pale hooves and a dark nose and eyes.

The horn is a four-sided spiral, each ring turned 45 degrees on the last so
its facets twist round it, seated on the forehead between the ears and
tagged rigid on the head where the antlers were. 936 triangles near, against
the buck's 1,086 and the voxel unicorn's 1,106.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _whitetail as wt  # noqa: E402
import deer as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, place, poly, rgb, skin, surface_hit, transport, unit  # noqa: E402

NAME = "unicorn"
TITLE = "Unicorn"
GAME_CREATURE = "unicorn"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = getattr(base, "FEED", {})

# warmer than the entry's 244,236,214: export.py snaps any face within 0.06 of an
# accent to it, and at the entry's colour half the white coat took the horn's glow
HORN = rgb(240, 216, 160)
COLOURS = dict(
    COAT=rgb(240, 236, 228),
    COAT_TOP=rgb(246, 243, 236),
    HIND_LEG=rgb(228, 224, 216),
    COAT_DARK=rgb(220, 216, 208),
    MANE=rgb(234, 230, 222),
    FACE=rgb(238, 234, 226),
    MUZZLE=rgb(224, 218, 210),
    NOSE_PAD=rgb(96, 88, 88),
    NOSE=rgb(40, 34, 34),
    LEG=rgb(232, 228, 220),
    HOOF=rgb(158, 150, 140),
    RUMP=rgb(236, 232, 224),
    WHITE=rgb(250, 248, 244),
    EAR_IN=rgb(232, 212, 208),
    EAR_RIM=rgb(204, 198, 190),
)
EYE_RING = rgb(206, 198, 194)
ACCENTS = [COLOURS["NOSE"], COLOURS["NOSE_PAD"], HORN]

# in the deer's traced (cow-elk) metres, before SCALE: 0.45 m in game
HORN_LEN = 0.72
HORN_DIR = unit(np.array([0.0, 0.96, -0.29]))  # up and a little forward, as the voxel horn
HORN_R = 0.058


def glow(c):
    """The entry's 1.1 on the horn alone."""
    return 1.1 if np.abs(np.asarray(c) - HORN).max() < 0.03 else 0.0


def horn(m, level, side):
    """Called for each antler: one horn, on the first call."""
    if side != -1:
        return
    # cast down onto everything built so far; the ears stand off the midline
    HV, HT = np.vstack(m.V), np.vstack(m.T)
    top = base.head_at(0.16) + UP * 1.0
    c, n = surface_hit(HV, HT, top, -UP)
    root = c - HORN_DIR * 0.03
    k = 5 if level == 0 else 3
    pts = [root + HORN_DIR * HORN_LEN * f for f in np.linspace(0.0, 0.88, k)]
    fr = transport(pts)
    rings = []
    for i, (p, (t, u, v)) in enumerate(zip(pts, fr)):
        r = HORN_R * (1.0 - 0.82 * i / (k - 1))
        rings.append(place(p, u, v, poly(4, r, r, i * math.pi / 4 * (4 / (k - 1)))))
    skin(m, rings, lambda *_: HORN, start=pts[0] - HORN_DIR * 0.02, end=root + HORN_DIR * HORN_LEN)


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    """deer.build, white, with the horn in place of the antlers; put back afterwards."""
    head = wt.coat(base.head, COLOURS["COAT_TOP"], COLOURS["FACE"], EYE_RING)
    return swapped(base, dict(COLOURS, antler=horn, head=head), base.build, level, head_turn, antlers, shape, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

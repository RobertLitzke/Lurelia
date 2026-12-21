"""Glossy starling: the starling (starling.py) recoloured for the library's
`glossy_starling` ("a starling in metallic blue-green with a bright orange
belly"; body 34,96,150, head 28,70,140, wing 26,126,140, tail 30,64,120,
belly 226,120,40, beak 24,24,30, legs 40,32,28; its extra op recolours the
body below the flank to the belly colour).

The starling's iridescent `coat` (purple, green, teal and bronze facets) is
swapped to blues and blue-greens with the buff spangles taken out, the head
a deeper blue, the wings and tail blue-green. The orange belly is painted by
position under the folded wing, from the lower breast back to the vent, (a pale
band above it, as a superb starling has, came out as one or two odd white
faces on this body and is left off). The bill
and legs are near black. Same size as the starling (the entry has no scale).

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import starling as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "glossy_starling"
TITLE = "Glossy starling"
GAME_CREATURE = "glossy_starling"
K = 1.0  # the entry's scale against the starling
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
# for views.py's eye.png: the eye as built, the floor lift included
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


ORANGE = rgb(226, 120, 40)
ORANGE_DARK = rgb(196, 96, 30)
HEAD_BLUE = rgb(28, 70, 140)
EYE = base.EYE
ACCENTS = [EYE, ORANGE]


def belly_y(z):
    """The orange's upper edge along the flank: under the folded wing, rising
    a little toward the breast."""
    return float(np.interp(z, [-0.08, -0.04, 0.02, 0.08, 0.14], [0.150, 0.132, 0.112, 0.100, 0.092]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    t = hash3(c * 23.0) * 0.5 + 0.5
    if y < belly_y(z) and z > -0.10:
        return mix(ORANGE, ORANGE_DARK, 0.4 * t)
    if z < -0.06 and y > 0.20:  # the nape
        return base.coat(c, 19.0)
    return base.coat(c, 23.0)


def head_colour(c, i, j):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    e = base.head_at(base.EYE_S)
    if s > base.EYE_S - 0.06 and abs(c[0]) > 0.012 and e[1] - 0.010 < c[1] < e[1] + 0.008:  # the dark lores
        return base.LORE
    return mix(HEAD_BLUE, base.coat(c, 29.0), 0.35)


COLOURS = dict(
    NIGHT=rgb(18, 34, 78), PURPLE=rgb(40, 62, 146), GREEN=rgb(28, 122, 132), TEAL=rgb(34, 96, 150),
    BRONZE=rgb(30, 110, 120), SPOT=rgb(34, 96, 150), LORE=rgb(14, 18, 34),
    WING_BROWN=rgb(26, 112, 128), WING_DARK=rgb(18, 70, 96), EDGE=rgb(40, 134, 150), UNDERWING=rgb(24, 52, 96),
    TAIL_COL=rgb(30, 64, 120), BILL=rgb(24, 24, 30), BILL_BASE=rgb(34, 34, 40), LEGS=rgb(40, 32, 28),
    CLAW=rgb(24, 20, 18), IRIS=rgb(40, 30, 24),
)
SWAPS = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, head_colour=head_colour)


def build(*a, **k):
    return swapped(base, SWAPS, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAPS, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

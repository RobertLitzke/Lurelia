"""Pond turtle: a form of the sea turtle (sea_turtle.py), with no sheet of its own.

library/creatures/pond_turtle.json is `like: sea_turtle` at `scale` 0.65: a
dark olive-brown, low, smooth shell and yellow-streaked skin. Its voxel form
is the sea turtle's shape, flippers and all, so this is the sea turtle's code
and rig through `_form.swapped` at 0.65:

- the colours from the entry: shell (62,60,40), scute (44,42,30), rim
  (86,78,44), belly (196,172,96), skin (70,72,48), each scute a step either
  side of those;
- the dome 0.8 of the sea turtle's over its rim and the scutes' centres
  barely raised, so the shell reads low and smooth;
- yellow streaks along the head and neck (by height on the head, so they run
  nose to shell), and the flippers' scale net yellow and sparser.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sea_turtle as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb, smooth  # noqa: E402

NAME = "pond_turtle"
TITLE = "Pond turtle"
GAME_CREATURE = "pond_turtle"
K = 0.65  # the library entry's scale over the sea turtle
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the sea turtle's sheet: overlay.py shows how far this one departs from it
# joints scale in build(); blends are in the game's metres, so they scale here
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

STREAK = rgb(206, 182, 76)  # the yellow streaks
SKIN = rgb(70, 72, 48)
EYE = base.EYE
ACCENTS = [EYE]

COLOURS = dict(
    LIGHT=rgb(74, 72, 48), SHELL=rgb(62, 60, 40), GOLD=rgb(70, 64, 38), DEEP=rgb(44, 42, 30), TEAL=rgb(52, 52, 36),
    MARGIN=rgb(86, 78, 44), RIM_UNDER=rgb(46, 42, 28), BRIDGE=rgb(150, 132, 72), PLASTRON=rgb(196, 172, 96),
    SKIN=SKIN, SKIN_PALE=STREAK, SKIN_DARK=rgb(58, 60, 40), THROAT=rgb(168, 150, 70), BEAK=rgb(84, 82, 52),
    DOME=0.80, LIFT=0.010, MOSAIC=0.4,
)


def head_colour(c):
    """Yellow streaks along the head and neck, by height across them."""
    x, y, z = c
    if z < -0.645 or (z < -0.60 and y < 0.265):
        return COLOURS["BEAK"]
    if y < 0.235:
        return COLOURS["THROAT"]
    t = ((y - 0.21) * 26.0 + 0.35 * abs(x) * 10.0) % 1.0
    col = STREAK if t < 0.22 else (SKIN if z < -0.40 else mix(SKIN, COLOURS["SKIN_DARK"], 0.4))
    return mix(col, COLOURS["THROAT"], 0.4 * smooth(0.28, 0.23, y)) if col is not STREAK else col


def build(level=0, head_turn=20.0, rest=False, **k):
    names = dict(COLOURS, head_colour=head_colour, SCALE=SCALE)
    return swapped(base, names, base.build, level, head_turn, rest, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

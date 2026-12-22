"""A town's other dog: the collie (town_dog.py) as a yellow farm dog, sandy with a
pale belly and a dark muzzle."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import numpy as np  # noqa: E402
import town_dog as form  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, smooth  # noqa: E402

base = form.base
NAME = "town_dog_tan"
TITLE = "Town dog (yellow)"
GAME_CREATURE = "town_dog_tan"
SCALE = 0.94
HEAD_FOCUS = tuple(v * SCALE / form.SCALE for v in form.HEAD_FOCUS)
RANGES, TAGS, JOINTS, BONES, ACCENTS = form.RANGES, form.TAGS, form.JOINTS, form.BONES, form.ACCENTS
SAND = rgb(190, 146, 94)
SAND_TOP = rgb(168, 122, 76)
PALE = rgb(224, 204, 168)


def body_colour(c, *_):
    col = mix(SAND, SAND_TOP, smooth(0.50, 0.60, c[1]) * 0.8 + 0.2 * hash3(np.asarray(c) * 9.0))
    col = mix(PALE, col, smooth(0.35, 0.41, c[1]))
    return mix(col, PALE, 0.7 * smooth(-0.27, -0.31, c[2]) * smooth(0.60, 0.50, c[1]))


COLOURS = dict(COAT=SAND, COAT_TOP=SAND_TOP, SADDLE=SAND_TOP, CREAM=PALE, COAT_DARK=SAND_TOP, LEG=SAND, PAW=PALE, CROWN=mix(SAND, SAND_TOP, 0.6),
               MUZZLE=rgb(116, 84, 58), BAND=mix(SAND, SAND_TOP, 0.5), EAR_BACK=rgb(138, 94, 58))


def build(level=0, head_turn=22.0, rest=False):
    swap = dict(form.SWAP, SCALE=SCALE, body_colour=body_colour, **COLOURS)
    return swapped(form, dict(WHITE=PALE), swapped, base, swap, base.build, level, head_turn, rest)

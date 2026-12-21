"""Ermine: the stoat (stoat.py) in its winter coat, for the library's `stoat`,
which is the ermine of Jokulgil ("Stoat in ermine": white with a black tail
tip). All white with a faint yellow wash on the belly and haunch, the black
tail tip, dark eye and nose. Same shape and size as the stoat; the brown
summer coat traced from the sheet is `stoat_summer` (stoat.py).

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import stoat as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "ermine"
TITLE = "Ermine (stoat in winter coat)"
GAME_CREATURE = "stoat"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(238, 236, 230), COAT_LIGHT=rgb(246, 245, 240), COAT_DARK=rgb(214, 212, 204),
    CREAM=rgb(240, 232, 206), CHEST=rgb(236, 230, 210), LEG=rgb(226, 224, 216),
    PAW=rgb(232, 228, 218), EAR_IN=rgb(220, 196, 190), NOSE=rgb(52, 40, 40),
)
ACCENTS = [base.LID, base.EYE, base.TIP, COLOURS["NOSE"]]


def build(level=0, head_turn=18.0, rest=False):
    return swapped(base, COLOURS, base.build, level, head_turn, rest)

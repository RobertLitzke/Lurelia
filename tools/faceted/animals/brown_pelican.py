"""Brown pelican: the white pelican (white_pelican.py, traced from the user's pelican
sheets) recoloured for the library's brown_pelican, "big and grey-brown":
silver grey-brown back and coverts, a dark brown belly and breast, black
flight feathers, a white head with a pale yellow crown, the neck grey-brown
with a white stripe down its front, a grey bill with a red-orange hook, a dark
olive pouch and black feet.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day). Same shape and size as the white pelican.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import white_pelican as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "brown_pelican"
TITLE = "Brown pelican"
GAME_CREATURE = "brown_pelican"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
CARRY = base.CARRY
WING_FOLD = base.WING_FOLD

HEAD_WHITE = rgb(240, 236, 226)
HEAD_SHADE = rgb(222, 214, 196)
CROWN = rgb(236, 220, 160)
BELLY = rgb(70, 56, 46)
BELLY_SHADE = rgb(56, 44, 38)

COLOURS = dict(
    WHITE=rgb(128, 118, 106), WHITE_SHADE=rgb(104, 96, 88),   # the grey-brown body, neck and tail
    CREAM=rgb(232, 226, 212), CREAM_SHADE=rgb(212, 204, 188),  # the white stripe down the neck's front
    WING_TAN=rgb(150, 142, 132), WING_EDGE=rgb(184, 178, 168), WING_BROWN=rgb(112, 102, 92),
    WING_DARK=rgb(78, 70, 64), PRIMARY=rgb(34, 30, 30), COVERT=rgb(166, 160, 150),
    SECONDARY=rgb(58, 52, 50), UNDER=rgb(92, 84, 76), UNDER_DARK=rgb(48, 42, 40),
    BILL=rgb(150, 140, 128), BILL_DARK=rgb(118, 108, 98), HOOK=rgb(210, 96, 52),
    POUCH=rgb(70, 72, 56), POUCH_DARK=rgb(52, 54, 44), FACE=rgb(120, 112, 104),
    FEET=rgb(34, 30, 30), LID=rgb(150, 150, 150),
)
ACCENTS = [base.EYE, COLOURS["HOOK"]]


def body_colour_for(round_):
    white = base_body(round_)

    def col(c, i, j):
        x, row = base.px_of(c)
        tone = hash3(c * 23.0)
        breast = row < 300 and x < 300 and c[1] > 0 and (x < 240 or row > 230)
        if breast or row > 330:  # breast and belly, dark
            if not (round_ and row < base.wing_low_row(x) and x > base.wing_front_x(row)):
                return mix(BELLY, BELLY_SHADE, 0.2 + 0.5 * tone)
        return white(c, i, j)
    return col


def head_colour(c, i, j):
    x, row = base.px_of(c)
    tone = hash3(c * 23.0)
    if x < 232 and row > 52:
        return mix(COLOURS["FACE"], HEAD_SHADE, 0.15 * tone)
    if row < 30:  # the crown's yellow wash
        return mix(CROWN, HEAD_WHITE, 0.3 * tone)
    return mix(HEAD_WHITE, HEAD_SHADE, 0.15 + 0.35 * tone)


base_body = base.body_colour_for
SWAP = dict(COLOURS, body_colour_for=body_colour_for, head_colour=head_colour)


def build(*a, **k):
    return swapped(base, SWAP, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAP, base.build_folded, *a, **k)

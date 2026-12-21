"""Acorn woodpecker: the pileated (pileated_woodpecker.py) through woodpecker.py's
`Form`, recoloured after the library's `acorn_woodpecker` (`like` woodpecker at
1.3): a clown face, black round the bill and chin, a white forehead and a pale
yellow-white throat and cheek, a red cap on a low crest, a white eye (a pale
lid round the dark eye), a black back, a black breast band streaked white over
a white belly, a white rump, black wings with a white patch at the primaries'
base, a black tail. No sheet."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import pileated_woodpecker as base  # noqa: E402
import woodpecker as wp  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "acorn_woodpecker"
TITLE = "Acorn woodpecker"
GAME_CREATURE = "acorn_woodpecker"
CREAM = rgb(240, 232, 196)
RED = rgb(206, 44, 40)
EYE = base.EYE
ACCENTS = [EYE, RED]
black, white, tone = wp.black, wp.white, wp.tone


def body_colour(c, i=0, j=0):
    s = base.l2s(np.asarray(c, float))
    if wp.front(s):
        if s[1] > 0.285:  # the pale throat
            return mix(CREAM, wp.SHADE, 0.4 * tone(c, 19.0))
        if s[1] > 0.225:  # the black breast band, streaked white
            return white(c, 19.0) if tone(c, 19.0) > 0.70 else black(c, 19.0)
        return white(c)
    if s[1] < 0.200 and abs(c[0]) < 0.6 * wp.body_width_at(s):  # the white rump
        return white(c, 17.0)
    return black(c)


def head_colour(c, *_):
    z, y = c[2], c[1]
    if y > base.crest_line(z) and z > -0.030:  # the red cap
        return RED
    if z < -0.040 and y < 0.349:  # black round the bill and the chin
        return black(c, 29.0)
    if z < -0.030 and y > 0.345:  # the white forehead
        return white(c, 29.0)
    if y > base.crest_line(z) - 0.004:
        return white(c, 29.0)
    if y > base.white_bot(z) + 0.004 or (z > -0.004 and y > 0.330):  # black round the eye to the nape
        return black(c, 31.0)
    return mix(CREAM, wp.SHADE, 0.4 * tone(c, 31.0))  # the pale cheek and throat


def crest_colour(c, *_):
    return RED if c[2] > -0.030 else white(c, 17.0)


def upper_colour(c, f):
    x = abs(c[0])
    if base.HAND_X < x < base.HAND_X + 0.035 and 0.2 < f < 0.8:  # the white patch at the primaries' base
        return white(c, 13.0)
    return black(c, 13.0)


def folded_colour(c, outer, j, n):
    return wp.BLACK if not outer else black(c, 11.0)


NAMES = dict(wp.NAMES, body_colour=body_colour, head_colour=head_colour, crest_colour=crest_colour,
             upper_colour=upper_colour, folded_colour=folded_colour, tail_colour=lambda c, *_: black(c, 29.0),
             LID=rgb(238, 232, 210))
FORM = wp.Form(0.82, 11 * 0.0075 * 1.05 * 1.3, NAMES)
FORM.export(sys.modules[__name__])

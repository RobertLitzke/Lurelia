"""Northern flicker: the pileated (pileated_woodpecker.py) through woodpecker.py's
`Form`, recoloured after the library's `northern_flicker` (`like` woodpecker at
1.6): a brown back and wings barred black, a grey-brown face under a tan
crown, a red moustache, a black bib on the upper breast, a buff belly spotted
black, a white rump, a black tail, salmon-red underwings. The crest is cut to a
low cap. No sheet."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import pileated_woodpecker as base  # noqa: E402
import woodpecker as wp  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "northern_flicker"
TITLE = "Northern flicker"
GAME_CREATURE = "northern_flicker"
BROWN = rgb(150, 112, 74)
BROWN_LIGHT = rgb(172, 134, 94)
BAR = rgb(40, 30, 26)
BUFF = rgb(220, 200, 164)
GREY = rgb(150, 140, 130)
TAN = rgb(160, 126, 92)
RED = rgb(200, 50, 40)
SALMON = rgb(222, 112, 88)
EYE = base.EYE
ACCENTS = [EYE, RED]
tone = wp.tone


def barred(c, seed=23.0, freq=90.0):
    """Brown, barred black across the feathers (bars by height along the bird)."""
    s = base.l2s(np.asarray(c, float))
    if (s[1] * freq) % 1.0 < 0.30:
        return mix(BAR, BROWN, 0.25)
    return mix(BROWN, BROWN_LIGHT, 0.5 * tone(c, seed))


def body_colour(c, i=0, j=0):
    s = base.l2s(np.asarray(c, float))
    if wp.front(s):
        if s[1] > 0.300:  # the grey-buff throat
            return mix(GREY, BUFF, 0.5)
        if s[1] > 0.262:  # the black bib
            return mix(BAR, BAR, 0.0)
        return mix(BAR, BUFF, 0.3) if tone(c, 19.0) > 0.72 else mix(BUFF, rgb(204, 182, 146), 0.4 * tone(c, 17.0))
    if s[1] < 0.200 and abs(c[0]) < 0.6 * wp.body_width_at(s):  # the white rump
        return wp.white(c, 17.0)
    return barred(c)


def head_colour(c, *_):
    z, y, ax = c[2], c[1], abs(c[0])
    if y > base.crest_line(z) - 0.004:  # the tan crown
        return mix(TAN, BROWN, 0.4 * tone(c, 29.0))
    if z < base.MOUS_END and y > base.mous_bot(z) - 0.002 and y < base.white_bot(z) and ax > 0.0075:
        return RED  # the red moustache
    if z > 0.004 and y < 0.336:  # the brown nape
        return mix(TAN, BROWN, 0.5)
    return mix(GREY, BUFF, 0.35 * tone(c, 29.0))  # the grey-buff face


def crest_colour(c, *_):
    return mix(TAN, BROWN, 0.4 * tone(c, 17.0))


def upper_colour(c, f):
    return barred(c, 13.0, 120.0) if f < 0.7 else mix(BAR, BROWN, 0.35)


def lower_colour(c, f=0.0):
    return mix(SALMON, RED, 0.3 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return BAR
    if c[2] > 0.075:  # the dark primaries' tips
        return mix(BAR, BROWN, 0.3)
    return barred(c, 11.0, 110.0)


def tail_colour(c, *_):
    under = c[1] < float(np.interp(c[2], [t[0] for t in base.TAIL], [t[1] for t in base.TAIL])) - 0.002
    return mix(SALMON, BAR, 0.5) if under and c[2] < 0.110 else mix(BAR, rgb(60, 50, 44), 0.5 * tone(c, 29.0))


NAMES = dict(wp.NAMES, body_colour=body_colour, head_colour=head_colour, crest_colour=crest_colour,
             upper_colour=upper_colour, lower_colour=lower_colour, folded_colour=folded_colour,
             tail_colour=tail_colour, BILL=rgb(56, 52, 50), BILL_LIT=rgb(96, 92, 88), BILL_DARK=rgb(36, 34, 34),
             LEGS=rgb(90, 84, 80))
FORM = wp.Form(1.0, 11 * 0.0075 * 1.05 * 1.6, NAMES)
FORM.export(sys.modules[__name__])

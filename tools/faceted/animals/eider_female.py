"""Common eider duck: the mallard hen (mallard_female.py) recoloured for the
library's `eider_female` (the eider's female form: "warm brown barred darker
across the body"; body 142,100,62, head and neck 136,96,60, breast 146,104,66,
wing 112,78,48, tail 100,72,46, bar 84,58,38; its extra ops lay dark bars
across the body every few voxels).

The hen's parts (no curl, the far level's tail and neck rows) with the
mallard hen's mottling swapped for a few bold dark bars across the breast and
flanks, leaning back as they rise, on a plain warm brown. Bars narrower than
the faces under them read as mottling, so each bar's two edges are cut into
the body's faces (`kit.split_at`, near level only, and only where the folded
wing doesn't cover them). The head and neck are plain warm brown, darker on
the crown; the speculum a dull brown in place of the mallard's blue; the bill
grey-olive, the legs grey-green.

The shape is the drake's (eider.py `SHAPE`): the wedge of a bill running
straight up the forehead with no stop, the feathering reaching forward along
its sides, the heavier body, thick neck and broad head.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import mallard as base  # noqa: E402
import mallard_female as hen  # noqa: E402
import eider  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, hash3, mix, rgb, split_at  # noqa: E402

NAME = "eider_female"
TITLE = "Common eider (duck)"
GAME_CREATURE = "eider_female"
K = 1.0  # the entry's scale against the eider, which is the mallard's size
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at
EYE_UP = eider.EYE_UP

BROWN = rgb(142, 100, 62)
BUFF = rgb(170, 128, 86)
BAR = rgb(84, 58, 38)
BREAST = rgb(146, 104, 66)
HEAD_COL = rgb(136, 96, 60)
CROWN = rgb(104, 72, 46)
BELLY = rgb(118, 86, 58)
SPECULUM = rgb(96, 70, 46)
EYE = base.EYE
LID = rgb(60, 44, 32)
ACCENTS = [EYE, LID]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


BAR_PERIOD = 0.100  # one bar every 10 cm along the bird
BAR_WIDTH = 0.030
BAR_TOP = 0.178  # the bars stop under the folded wing's edge
BARS = range(-1, 2)  # three bold bars along the flank


def bar_v(c):
    """Distance along the bird, measured across the bars, which lean back as they rise."""
    return c[2] + 0.45 * (c[1] - 0.15)


def in_bar(c):
    k = bar_v(c) // BAR_PERIOD
    return k in BARS and (bar_v(c) % BAR_PERIOD) < BAR_WIDTH


def barred(c, light):
    if c[1] < BAR_TOP and in_bar(c):
        return mix(BAR, light, 0.12 * tone(c, 23.0))
    return mix(light, BUFF, 0.25 * tone(c, 23.0))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if y < base.WATERLINE - 0.01:  # the belly, darker and plain
        return mix(BELLY, BAR, 0.3 * tone(c, 23.0))
    return barred(c, BREAST if z < base.breast_z(y) else BROWN)


def neck_colour(c, i, j):
    return mix(HEAD_COL, BUFF, 0.25 * tone(c, 19.0))


def head_colour(c, i, j):
    eye_y = base.HEAD_BACK[1] + base.EYE_UP
    t = tone(c, 29.0)
    if c[1] > eye_y + 0.012:  # the darker crown
        return mix(CROWN, HEAD_COL, 0.4 * t)
    return mix(HEAD_COL, BUFF, 0.25 * t)


def _shows(c):
    return base.WATERLINE - 0.004 < c[1] < BAR_TOP + 0.003


BAR_FIELDS = [(lambda c, e=k * BAR_PERIOD + w: (bar_v(c) - e) * 10.0, _shows)
              for k in BARS for w in (0.0, BAR_WIDTH)]
_body = base.body


def body(m, level, round_=False):
    """The mallard's body cut along each bar's edges at the near level, coloured by face."""
    tmp = Model()
    _body(tmp, level, round_)
    V, T, _ = tmp.arrays()
    if level == 0:
        for f, where in BAR_FIELDS:
            V, T = split_at(V, T, f, 0.0, where)
    V, T = np.asarray(V, float), np.asarray(T, int)
    tn = 0.03 + 0.06 * base.ORGANIC
    C = [np.clip(np.asarray(body_colour(V[t].mean(0), 0, 0)) * (1 + tn * hash3(V[t].mean(0) * 3.3)), 0, 1) for t in T]
    m.add(V, T, C)


COLOURS = dict(
    FLANK_SHADE=rgb(118, 84, 54), BELLY=BELLY, BACK=rgb(110, 78, 50), WING_BROWN=rgb(112, 78, 48),
    WING_DARK=rgb(92, 64, 40), PRIMARY=rgb(80, 58, 40), UNDERWING=rgb(196, 184, 166), RUMP=rgb(100, 72, 46),
    TAIL_WHITE=rgb(100, 72, 46), BILL=rgb(96, 100, 84), BILL_DARK=rgb(76, 80, 66), SPECULUM=SPECULUM, LID=LID,
    LEGS=rgb(96, 112, 90),
)
SWAPS = dict(hen.SWAPS, **COLOURS, **eider.SHAPE, SCALE=SCALE, body_colour=body_colour, neck_colour=neck_colour,
             head_colour=head_colour, body=body, bill=eider.wedge_bill(lambda c: neck_colour(c, 0, 0)))


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    return swapped(base, SWAPS, base.build, level, head_turn, rest, wings, afloat)


def build_folded(level=0):
    return swapped(base, SWAPS, base.build_folded, level)


def pose_wings(V, how, fold=None):
    return swapped(base, SWAPS, base.pose_wings, V, how, fold)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

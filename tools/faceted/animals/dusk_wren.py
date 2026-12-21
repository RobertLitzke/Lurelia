"""Dusk wren: the sparrow (sparrow.py, the spotted towhee) recoloured for the
library's `dusk_wren` ("a small jewel-coloured wren with a softly glowing
crown"; body, wings and tail 58,108,120, head 110,82,160, breast 210,196,176,
crown 150,230,200 glowing 1.2, scale 0.8).

Painted by position: a teal back, wings and tail with darker bars across the
flight feathers and tail as a wren's, a violet face and nape down to the shoulders, a cream breast
and belly, and the crown above the eye in glowing mint (`glow`, through
`_form.nearest_glow`, so only the crown's colours glow). The crown is an
accent so export.py keeps it exact.

The tail is a wren's, through swapped names: short, barred across its
length, the folded primaries ending over its base (`FOLD_TIP`), the rump
carried a little higher and fuller into it (`BODY`). Perched it is cocked up
42 degrees (`COCKED`, in the folded twins); in flight it trails straight back
(`TAIL`), as on the dipper (dipper.py `twin_tail`).

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from dipper import twin_tail  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "dusk_wren"
TITLE = "Dusk wren"
GAME_CREATURE = "dusk_wren"
K = 0.8  # the entry's scale against the sparrow
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
CARRY = base.CARRY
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


# ---------------------------------------------------------------- shape
def _rump(z, top, bot, w):
    lift = float(np.interp(z, [0.0, 0.05, 0.09], [0.0, 0.006, 0.014]))
    return (z, top + lift, bot, w * float(np.interp(z, [0.0, 0.09], [1.0, 1.15])))


BODY = [_rump(*r) for r in base.BODY]
BODY_END = (0.0, 0.110, 0.110)
TAIL_COCK = 0.73  # perched: 42 degrees above level
TAIL_FLY = -0.42  # in flight, before flight.rs tips the body forward by FLY_TIP (0.52)
TAIL_ROOT = np.array([0.080, 0.116])  # z, y, inside the rump
# distance along the tail, half-width, half-thickness: about a third of the towhee's
TAIL_ROWS = [(0.0, 0.017, 0.011), (0.016, 0.019, 0.006), (0.030, 0.021, 0.0045), (0.042, 0.022, 0.0035)]


def tail_rows(angle):
    c, s = np.cos(angle), np.sin(angle)
    return [(TAIL_ROOT[0] + d * c, TAIL_ROOT[1] + d * s, w, h) for d, w, h in TAIL_ROWS]


TAIL = tail_rows(TAIL_FLY)
COCKED = tail_rows(TAIL_COCK)
FOLD_TIP = np.array([0.015, 0.126, 0.106])

TEAL = rgb(58, 108, 120)
TEAL_DARK = rgb(36, 74, 86)
TEAL_LIGHT = rgb(76, 132, 140)
VIOLET = rgb(110, 82, 160)
VIOLET_DARK = rgb(84, 62, 128)
CROWN = rgb(150, 230, 200)
CREAM = rgb(210, 196, 176)
CREAM_SHADE = rgb(188, 174, 154)
EYE = base.EYE
IRIS = rgb(40, 30, 40)
ACCENTS = [EYE, IRIS, CROWN]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def neck_front(c):
    ys = [r[0] for r in base.NECK]
    return c[2] < float(np.interp(c[1], ys, [r[1] for r in base.NECK]))


def head_s_dy(c):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    return s, c[1] - base.head_at(s)[1]


def tail_along(c):
    """Distance along the tail from its root, cocked or trailing."""
    return float(np.hypot(c[2] - TAIL_ROOT[0], c[1] - TAIL_ROOT[1]))


def barred(c, light, dark, along, period):
    """Dark bars across the feathers every `period` along `along`."""
    return dark if (along / period) % 1.0 < 0.38 else mix(light, dark, 0.2 * tone(c, 13.0))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = y > base.spine_at(z)[1] + 0.008
    if back:  # teal from the shoulders back; the violet ends with the neck
        return mix(TEAL, TEAL_DARK, 0.5 * tone(c, 23.0))
    rel = abs(c[0]) / max(base.body_width(z), 1e-3)
    if rel > 0.80 and z > -0.06 and y > 0.12:  # the teal upper flank
        return mix(TEAL, TEAL_LIGHT, 0.4 * tone(c, 37.0))
    return mix(CREAM, CREAM_SHADE, 0.5 * tone(c, 37.0))


def neck_colour(c, i, j):
    if neck_front(c):
        return mix(CREAM, CREAM_SHADE, 0.4 * tone(c, 27.0))
    return mix(VIOLET, VIOLET_DARK, 0.4 * tone(c, 27.0))


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if dy > 0.019 and s < 0.88:  # the glowing crown
        return CROWN
    if dy < -0.018 and s > 0.2:  # the cream throat
        return mix(CREAM, CREAM_SHADE, 0.4 * tone(c, 29.0))
    return mix(VIOLET, VIOLET_DARK, 0.45 * tone(c, 29.0))


def tail_colour(c, *_):
    return barred(c, TEAL, TEAL_DARK, tail_along(c), 0.014)


def upper_colour(c, f):
    x = abs(c[0])
    if x < base.HAND_X and f < 0.5:  # the coverts
        return mix(TEAL, TEAL_LIGHT, 0.5 * tone(c, 13.0))
    return barred(c, TEAL, TEAL_DARK, x, 0.03)


def lower_colour(c):
    return mix(CREAM_SHADE, TEAL, 0.35 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return TEAL_DARK
    if c[2] > 0.0:  # the barred flight feathers
        return barred(c, TEAL, TEAL_DARK, c[2], 0.022)
    return mix(TEAL, TEAL_LIGHT, 0.5 * tone(c, 11.0))


COLOURS = dict(
    INK=TEAL_DARK, SLATE=TEAL, BUFF=CREAM, RUF_DARK=CREAM_SHADE, BILL=rgb(46, 40, 50), BILL_RIDGE=rgb(96, 88, 104),
    LEGS=rgb(150, 120, 120), CLAW=rgb(60, 50, 54), IRIS=IRIS, SPOTS=[],
)
SWAPS = dict(COLOURS, SCALE=SCALE, BODY=BODY, BODY_END=BODY_END, TAIL=TAIL, FOLD_TIP=FOLD_TIP,
             body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour,
             tail_colour=tail_colour, upper_colour=upper_colour, lower_colour=lower_colour,
             folded_colour=folded_colour)
glow = nearest_glow(dict(TEAL=TEAL, TEAL_DARK=TEAL_DARK, TEAL_LIGHT=TEAL_LIGHT, VIOLET=VIOLET, VIOLET_DARK=VIOLET_DARK,
                         CROWN=CROWN, CREAM=CREAM, CREAM_SHADE=CREAM_SHADE, EYE=EYE, IRIS=IRIS,
                         BILL=COLOURS["BILL"], LEGS=COLOURS["LEGS"]), {"CROWN": 1.2})

build, build_folded = twin_tail(SWAPS, COCKED)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Skylark: the sparrow (sparrow.py, the spotted towhee) recoloured for the
library's `skylark` ("a small streaked brown bird of the open down and the
heath"; body 140,116,84, head 126,104,76, cap 110,90,64, breast 214,196,162,
legs 170,140,110, scale 0.95).

Painted by position: a brown back streaked dark face by face, a darker
streaked crown over a pale stripe above the eye, brown cheeks, a buff breast
streaked at the top, a pale belly, brown wings with buff feather edges and
the white trailing edge a skylark shows in flight, a brown tail with white
outer feathers, pinkish legs. The towhee's white wing spots are left off. The
skylark's small crest is not built.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "skylark"
TITLE = "Skylark"
GAME_CREATURE = "skylark"
K = 0.95  # the entry's scale against the sparrow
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

BROWN = rgb(140, 116, 84)
STREAK = rgb(84, 66, 46)
EDGE = rgb(184, 158, 116)
CAP = rgb(110, 90, 64)
CHEEK = rgb(126, 104, 76)
PALE = rgb(214, 198, 166)
BREAST = rgb(214, 196, 162)
BELLY = rgb(230, 222, 204)
WHITE = rgb(236, 232, 222)
EYE = base.EYE
IRIS = rgb(58, 42, 30)
ACCENTS = [EYE, IRIS]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def neck_front(c):
    ys = [r[0] for r in base.NECK]
    return c[2] < float(np.interp(c[1], ys, [r[1] for r in base.NECK]))


def head_s_dy(c):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    return s, c[1] - base.head_at(s)[1]


def tail_rel(c):
    zs = [t[0] for t in base.TAIL]
    return abs(c[0]) / float(np.interp(c[2], zs, [t[2] for t in base.TAIL]))


def streaked(c, col, seed, share=0.35):
    t = tone(c, seed)
    if t > 1.0 - share:
        return mix(STREAK, col, 0.25)
    return mix(col, EDGE, 0.35 * t)


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = y > base.spine_at(z)[1] + 0.008
    if back:
        return streaked(c, BROWN, 23.0)
    rel = abs(c[0]) / max(base.body_width(z), 1e-3)
    if z < -0.060:  # the buff breast, streaked across its top
        return streaked(c, BREAST, 37.0, 0.30 if y > 0.15 else 0.0)
    if rel < 0.55 + (0.15 - y) * 3.0:  # the pale belly
        return mix(BELLY, BREAST, 0.4 * tone(c, 37.0))
    return mix(BREAST, BROWN, 0.3 * tone(c, 37.0))  # the buff flanks


def neck_colour(c, i, j):
    if neck_front(c):
        return streaked(c, BREAST, 27.0, 0.25)
    return streaked(c, BROWN, 27.0)


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if dy > 0.019:  # the streaked crown
        return streaked(c, CAP, 29.0, 0.45)
    if dy > 0.010 and 0.15 < s < 0.92:  # the pale stripe over the eye
        return PALE
    if dy < -0.018 and s > 0.2:  # the pale throat
        return mix(BELLY, BREAST, 0.4 * tone(c, 29.0))
    if dy < -0.004 and s < 0.40:  # the dark rim of the ear coverts
        return mix(CHEEK, STREAK, 0.45)
    return mix(CHEEK, EDGE, 0.3 * tone(c, 29.0))


def tail_colour(c, *_):
    if tail_rel(c) > 0.75 and c[2] > 0.11:  # the white outer feathers
        return WHITE
    return mix(STREAK, BROWN, 0.5 * tone(c, 29.0))


def upper_colour(c, f):
    x = abs(c[0])
    if f > 0.88 and x < base.HAND_X:  # the white trailing edge of the secondaries
        return WHITE
    if x < base.HAND_X and f < 0.5:  # the coverts, dark-centred and buff-edged
        return streaked(c, BROWN, 13.0, 0.4)
    return mix(BROWN, STREAK, 0.3 + 0.4 * tone(c, 13.0))


def lower_colour(c):
    return mix(BELLY, BREAST, 0.6 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return STREAK
    if j == n - 1:  # the buff feather edges along the lower rows
        return mix(EDGE, BROWN, 0.3)
    return streaked(c, BROWN, 11.0, 0.45)


COLOURS = dict(
    INK=STREAK, SLATE=BROWN, BUFF=BREAST, RUF_DARK=BROWN, BILL=rgb(96, 84, 70), BILL_RIDGE=rgb(150, 132, 108),
    LEGS=rgb(170, 140, 110), CLAW=rgb(90, 74, 60), IRIS=IRIS, SPOTS=[],
)
SWAPS = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour,
             tail_colour=tail_colour, upper_colour=upper_colour, lower_colour=lower_colour,
             folded_colour=folded_colour)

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

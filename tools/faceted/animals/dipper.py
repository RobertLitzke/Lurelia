"""Dipper: the sparrow (sparrow.py, the spotted towhee) recoloured for the
library's `dipper` ("a dumpy dark brown bird with a white bib"; body 58,44,36,
head 76,56,42, breast 236,232,224, legs 120,100,90, scale 1.0).

Painted by position: a chocolate head and nape, a dark slate-brown back,
wings and tail, a white bib over the throat and upper breast with a chestnut
band under it, as the British dipper has, then the dark belly; pale legs. The
towhee's white wing spots and tail corners are left off.

The shape is the dipper's own, through swapped names: a rounder, dumpier body
(`BODY` wider and deeper, the rump fuller), a short tail, the folded primaries
ending over its base (`FOLD_TIP`). The tail has two forms. Perched it is
cocked up 35 degrees (`COCKED`), built into the folded twins tagged `tail`, so
the game swaps it in with the folded wings and round body (anim/mod.rs: any
bone's twin takes over at once mid-fold). In flight it is the main mesh's tail
(`TAIL`), angled down so it trails straight back once flight tips the body
forward: flight.rs has no tail pitch a mesh can set, and the cocked tail stood
up at 65 degrees in a glide. The bib's
edges are cut into the faces (`kit.split_at`, near level only) so it ends on a
clean line: along its lower edge on the breast and the chestnut band's, and
up each side of the throat where it meets the chocolate nape.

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
from kit import Model, hash3, mix, rgb, split_at  # noqa: E402

NAME = "dipper"
TITLE = "Dipper"
GAME_CREATURE = "dipper"
K = 1.0  # the entry's scale against the sparrow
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
# The sparrow's body made rounder: 15% wider, the belly a little deeper, the
# back carried level further toward a full rump, where the towhee's tapers.
def _round(z, top, bot, w):
    lift = float(np.interp(z, [-0.02, 0.04, 0.09], [0.0, 0.008, 0.016]))
    drop = float(np.interp(z, [-0.10, -0.04, 0.04, 0.09], [0.0, 0.008, 0.008, 0.0]))
    return (z, top + lift, bot - drop, w * float(np.interp(z, [-0.13, -0.10, 0.09], [1.0, 1.15, 1.25])))


BODY = [_round(*r) for r in base.BODY]
BODY_END = (0.0, 0.112, 0.110)
TAIL_COCK = 0.61  # perched: 35 degrees above level, back and up from the rump
TAIL_FLY = -0.42  # in flight, before flight.rs tips the body forward by FLY_TIP (0.52)
TAIL_ROOT = np.array([0.080, 0.118])  # z, y, inside the rump


def tail_rows(rows, angle):
    """Tail rows (distance along the tail, half-width, half-thickness) at an
    angle above level -> a sparrow TAIL table."""
    c, s = np.cos(angle), np.sin(angle)
    return [(TAIL_ROOT[0] + d * c, TAIL_ROOT[1] + d * s, w, h) for d, w, h in rows]


# A dipper's tail is short, about a third of the towhee's past the rump.
TAIL_ROWS = [(0.0, 0.019, 0.012), (0.018, 0.021, 0.006), (0.034, 0.024, 0.0045), (0.046, 0.025, 0.0035)]
TAIL = tail_rows(TAIL_ROWS, TAIL_FLY)
COCKED = tail_rows(TAIL_ROWS, TAIL_COCK)
FOLD_TIP = np.array([0.016, 0.128, 0.108])

DARK = rgb(58, 44, 36)
DARKER = rgb(40, 32, 28)
CHOC = rgb(76, 56, 42)
CHOC_DARK = rgb(62, 46, 36)
WHITE = rgb(236, 232, 224)
WHITE_SHADE = rgb(212, 206, 196)
CHESTNUT = rgb(118, 64, 38)
EYE = base.EYE
IRIS = rgb(46, 34, 28)
ACCENTS = [EYE, IRIS]


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def neck_front(c):
    ys = [r[0] for r in base.NECK]
    return c[2] < float(np.interp(c[1], ys, [r[1] for r in base.NECK]))


def head_s_dy(c):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    return s, c[1] - base.head_at(s)[1]


def neck_mid_z(y):
    """The neck's middle line, as neck_front uses it, carried down the breast."""
    return float(np.interp(y, [r[0] for r in base.NECK], [r[1] for r in base.NECK]))


def bib_y(z):
    """The white bib's lower edge on the breast, lower in front."""
    return float(np.interp(z, [-0.14, -0.10, -0.07, -0.04], [0.125, 0.128, 0.150, 0.190]))


def in_front(c):
    """On the breast's front, ahead of the neck's middle: the bib, not the nape."""
    return c[2] < neck_mid_z(c[1])


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = y > base.spine_at(z)[1] + 0.008 and not in_front(c)
    if back:
        if z < -0.080:  # the chocolate nape
            return mix(CHOC, CHOC_DARK, 0.5 * tone(c, 23.0))
        return mix(DARK, DARKER, 0.5 * tone(c, 23.0))
    if y > bib_y(z):
        return mix(WHITE, WHITE_SHADE, 0.5 * tone(c, 37.0))
    if y > bib_y(z) - 0.022 and z < -0.03:  # the chestnut band under the bib
        return mix(CHESTNUT, DARK, 0.3 * tone(c, 37.0))
    return mix(DARK, DARKER, 0.6 * tone(c, 37.0))


BIB_FIELDS = [  # near-linear fields whose 0 line is an edge of the bib, and where each cut runs
    (lambda c: c[1] - bib_y(c[2]), lambda c: in_front(c) or c[1] < base.spine_at(c[2])[1] + 0.008),
    (lambda c: c[1] - bib_y(c[2]) + 0.022, lambda c: c[2] < -0.03 and c[1] < base.spine_at(c[2])[1] + 0.008),
    (lambda c: c[2] - neck_mid_z(c[1]), lambda c: c[1] > bib_y(c[2]) - 0.004),
]
_body = base.body
_neck = base.neck


def cut(m, level, build, colour, fields):
    """Build a part into a scratch model, cut it along the fields' 0 lines
    (near level only), and colour each face by its centroid."""
    tmp = Model()
    build(tmp)
    V, T, _ = tmp.arrays()
    if level == 0:
        for f, where in fields:
            V, T = split_at(V, T, f, 0.0, where)
    V, T = np.asarray(V, float), np.asarray(T, int)
    tone = 0.03 + 0.06 * ORGANIC
    C = []
    for t in T:
        cen = V[t].mean(0)
        C.append(np.clip(np.asarray(colour(cen, 0, 0)) * (1 + tone * hash3(cen * 3.3)), 0, 1))
    m.add(V, T, C)


def body(m, level, round_=False):
    cut(m, level, lambda t: _body(t, level, round_), body_colour, BIB_FIELDS)


def neck(m, level):
    cut(m, level, lambda t: _neck(t, level), neck_colour, BIB_FIELDS[2:])


def neck_colour(c, i, j):
    if neck_front(c):
        return mix(WHITE, WHITE_SHADE, 0.5 * tone(c, 27.0))
    return mix(CHOC, CHOC_DARK, 0.5 * tone(c, 27.0))


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if dy < -0.014 and s > 0.15:  # the white chin and throat
        return mix(WHITE, WHITE_SHADE, 0.4 * tone(c, 29.0))
    return mix(CHOC, CHOC_DARK, 0.5 * tone(c, 29.0))


def tail_colour(c, *_):
    return mix(DARK, DARKER, 0.6 * tone(c, 29.0))


def upper_colour(c, f):
    if f > 0.9:  # the flight feathers' paler edges
        return mix(DARK, CHOC, 0.5)
    return mix(DARK, DARKER, 0.2 + 0.6 * tone(c, 13.0))


def lower_colour(c):
    return mix(DARK, CHOC, 0.4 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return DARKER
    if j == n - 1:
        return mix(DARK, CHOC, 0.4)
    return mix(DARK, DARKER, 0.2 + 0.6 * tone(c, 11.0))


COLOURS = dict(
    INK=DARKER, SLATE=DARK, BUFF=DARK, RUF_DARK=DARKER, BILL=rgb(30, 26, 24), BILL_RIDGE=rgb(70, 62, 58),
    LEGS=rgb(120, 100, 90), CLAW=rgb(50, 42, 38), IRIS=IRIS, SPOTS=[],
)
SWAPS = dict(COLOURS, SCALE=SCALE, BODY=BODY, BODY_END=BODY_END, TAIL=TAIL, FOLD_TIP=FOLD_TIP, body=body, neck=neck,
             body_colour=body_colour, neck_colour=neck_colour, head_colour=head_colour,
             tail_colour=tail_colour, upper_colour=upper_colour, lower_colour=lower_colour,
             folded_colour=folded_colour)

def twin_tail(swaps, cocked):
    """build and build_folded for a sparrow form whose perched tail differs from
    its flying one: the perched tail goes into the folded twins, tagged `tail`,
    and a perched build drops the main mesh's tail for it."""
    _folded = base.build_folded

    def build_folded(level=0, grounded=False):
        def run():
            V, T, C, tags = _folded(level, grounded)
            m = Model()
            m.tag = "tail"
            keep = base.TAIL
            base.TAIL = cocked
            try:
                base.tail(m, level)
            finally:
                base.TAIL = keep
            TV, TT, TC = m.arrays()
            if not grounded:
                TV = TV + np.array([0.0, base.FLOOR, 0.0])
            return (np.vstack([V, TV * base.SCALE]), np.vstack([T, TT + len(V)]), np.vstack([C, TC]),
                    list(tags) + list(m.tags))
        return swapped(base, swaps, run)

    def build(level=0, head_turn=0.0, rest=False, wings="spread", grounded=False):
        V, T, C = swapped(base, dict(swaps, build_folded=build_folded), base.build, level, head_turn, rest, wings,
                          grounded)
        if wings == "folded":  # the flying tail gives way to the cocked one in the twins
            a, b = base.RANGES["tail"]
            keep = ~((T >= a) & (T < b)).any(1)
            T, C = T[keep], np.asarray(C)[keep]
        return V, T, C

    return build, build_folded


build, build_folded = twin_tail(SWAPS, COCKED)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

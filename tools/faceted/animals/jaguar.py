"""Jaguar: the cougar (cougar.py) in a golden coat under black rosettes, at 1.15 of it.

library/creatures/jaguar.json is `like` cougar at `scale` 1.15: "stockier and
shorter-tailed than a cougar, golden under black rosettes". No sheet, so the
cougar's shape made a little stockier for nothing: the body and legs 7-8%
thicker, the head 6% broader, the tail drawn up to 0.85 of its length about
its root. Rosettes are hollow diamonds (a ring of four quads round the coat,
8 triangles) lying 4 mm over the flanks; the smaller spots on the back, belly,
legs and head are solid diamonds (2). The tail's last third is banded by the
faces between its rows, ending black.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cougar as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "jaguar"
TITLE = "Jaguar"
GAME_CREATURE = "jaguar"
K = 1.15  # the entry's scale on the cougar
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
head_at, EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE = base.head_at, base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE  # views.py
# export.py reads blends as game metres on the scaled model
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]

COLOURS = dict(  # the entry's coat 214,170,86, belly and muzzle 238,230,206
    COAT=rgb(214, 166, 84),
    COAT_TOP=rgb(200, 150, 72),
    BELLY=rgb(238, 230, 206),
    CREAM=rgb(240, 234, 214),
    PAW=rgb(220, 186, 124),
    FACE=rgb(212, 166, 88),
    BROW=rgb(196, 148, 74),
    MUZZLE=rgb(238, 230, 206),
    CHIN=rgb(242, 236, 220),
    EAR_BACK=rgb(46, 36, 28),
    TUFT=rgb(36, 28, 24),
)
SPOT = rgb(36, 28, 24)  # the entry's spot colour
ACCENTS = [base.NOSE, base.DARK, SPOT, base.LID, base.EYE, base.IRIS]

BODY = [(z, top, bot - 0.012, w * 1.07, k) for z, top, bot, w, k in base.BODY]
FORE = [(x * 1.03, z, y, w * 1.08, f * 1.08, b * 1.08) for x, z, y, w, f, b in base.FORE]
HIND = [(x * 1.03, z, y, w * 1.08, f * 1.08, b * 1.08) for x, z, y, w, f, b in base.HIND]
HEAD = [(s, (w * 1.06, a, b * 1.03, br, jw, top)) for s, (w, a, b, br, jw, top) in base.HEAD]
_root = np.array(base.TAIL[1][0])
TAIL = [(tuple(_root + (np.array(p) - _root) * (0.85 if i > 1 else 1.0)), w * 1.05) for i, (p, w) in enumerate(base.TAIL)]
TAIL_TIP = tuple(_root + (np.array(base.TAIL_TIP) - _root) * 0.85)
TAIL_SPOTS = (0.50, 0.70)  # shares of the tail's length: spots on its top, then the black tip


def tail_colour(c, *_):
    return base.TUFT if base.tail_frac(np.asarray(c)) > 0.86 else base.COAT


def _flank():
    """(z, share of the body's height, angle, hollow): rosettes in two staggered rows, smaller spots above and below."""
    out = []
    for r, (f, zs) in enumerate(((0.62, (-0.28, -0.02, 0.24)), (0.40, (-0.16, 0.10, 0.36)))):
        for z in zs:
            h = np.array([z, f, r + 0.5])
            out.append((z + 0.03 * hash3(h * 5.1), f + 0.04 * hash3(h * 7.7), 0.8 * hash3(h * 3.3), True))
    for z in (-0.30, 0.16):
        out.append((z, 0.86, 0.5 * hash3(np.array([z, 1.0, 2.0])), False))  # along the back
    return out


FLANK = _flank()
LEG_SPOTS = {True: [(0.36, 0.0)], False: [(0.58, -0.03), (0.40, 0.02)]}
HEAD_SPOTS = [(0.045, 0.22), (-0.045, 0.22)]  # (x, s along the head): the crown


def marks(m, level, name, args, rest):
    PV, PT = base.part_mesh(m, 2 if name == "head" else 1)
    casts = []
    if name == "body":
        for side in (-1, 1):
            for z, f, ang, hollow in FLANK:
                y, yc = base.body_point(z, f)
                if f > 0.8:  # over the back: cast from above and out
                    casts.append(((0.35 * side, y + 0.35, z), (-side, -1.0, 0), 0.034, 0.024, ang, 0, SPOT))
                elif hollow:
                    casts.append(((0.6 * side, y, z), (-side, 0, 0), 0.058, 0.046, ang * side + 0.785, 0.40, SPOT))
                else:
                    casts.append(((0.6 * side, y, z), (-side, 0, 0), 0.032, 0.022, ang * side, 0, SPOT))
    elif name == "head" and level == 0:
        for x, s in HEAD_SPOTS:
            p = base.head_at(s)
            casts.append(((x, p[1] + 0.4, p[2]), (0, -1.0, 0), 0.012, 0.009, 0.3, 0, SPOT))
    elif name.startswith(("fore", "hind")) and (level == 0 or name.startswith("hind")):
        side, fore = args[0], args[1]
        path, _ = base.leg_path(side, fore, rest, level)
        ys = [p[1] for p in path][::-1]
        zs = [p[2] for p in path][::-1]
        for y, dz in LEG_SPOTS[fore]:
            casts.append(((0.6 * side, y, np.interp(y, ys, zs) + dz), (-side, 0, 0), 0.028, 0.020, 0.4 * side, 0, SPOT))
    elif name == "tail":
        for (p, w), f in zip(base.tail_path_at(TAIL_SPOTS), TAIL_SPOTS):
            casts.append(((p[0], p[1] + 0.4, p[2]), (0, -1.0, 0), 0.030, 0.022, 0.785, 0, SPOT))
    if casts:
        base.add_pieces(m, [base.spot_shapes(PV, PT, casts, lift=0.006)])


SWAP = dict(COLOURS, SCALE=SCALE, BONES=BONES, BODY=BODY, FORE=FORE, HIND=HIND, HEAD=HEAD, TAIL=TAIL,
            TAIL_TIP=TAIL_TIP, tail_colour=tail_colour, MARKS=marks, EYE_X=base.EYE_X * 1.06)


def build(level=0, head_turn=18.0, rest=False):
    """cougar.build with the jaguar's coat, build and rosettes, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

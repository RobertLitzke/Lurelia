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
import _cat  # noqa: E402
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
ACCENTS = [base.NOSE, base.DARK, SPOT, base.EYE]

BODY = [(z, top, bot - 0.012, w * 1.07, k) for z, top, bot, w, k in base.BODY]
FORE = [(x * 1.03, z, y, w * 1.08, f * 1.08, b * 1.08) for x, z, y, w, f, b in base.FORE]
HIND = [(x * 1.03, z, y, w * 1.08, f * 1.08, b * 1.08) for x, z, y, w, f, b in base.HIND]
HEAD_PTS = _cat.shaped(x=1.08, y=0.98, z=0.98, down=1.08, muzzle=(1.08, 1.06, 0, 0), ruff=1.06)  # broad and heavy-jawed
EAR_PTS = _cat.ear_shaped(x=1.08, y=0.98, z=0.98, wide=0.92, tall=0.80)  # small and round
_root = np.array(base.TAIL[1][0])
TAIL = [(tuple(_root + (np.array(p) - _root) * (0.85 if i > 1 else 1.0)), w * 1.05) for i, (p, w) in enumerate(base.TAIL)]
TAIL_TIP = tuple(_root + (np.array(base.TAIL_TIP) - _root) * 0.85)
TAIL_SPOTS = (0.30, 0.44, 0.58, 0.72)  # shares of the tail's length: spots on its top, then the black tip


def tail_colour(c, *_):
    return base.TUFT if base.tail_frac(np.asarray(c)) > 0.86 else base.COAT


def _flank():
    """(z, share of the body's height, angle, kind): rosettes in three staggered rows down the flank
    (kind 1), solid spots between and below them and along the back (kind 0)."""
    out = []
    for r, (f, zs) in enumerate(((0.74, (-0.34, -0.17, 0.01, 0.19, 0.36)), (0.54, (-0.26, -0.08, 0.10, 0.27)), (0.35, (-0.17, 0.02)))):
        for z in zs:
            h = np.array([z, f, r + 0.5])
            out.append((z + 0.025 * hash3(h * 5.1), f + 0.03 * hash3(h * 7.7), 0.7 * hash3(h * 3.3), 1))
    for z, f in ((-0.36, 0.52), (-0.17, 0.60), (0.01, 0.55), (0.19, 0.58), (0.36, 0.52), (-0.26, 0.30), (0.10, 0.33), (0.20, 0.36),
                 (-0.42, 0.68), (0.43, 0.70), (-0.08, 0.25), (-0.30, 0.95), (-0.14, 0.95), (0.03, 0.95), (0.20, 0.95), (0.36, 0.95)):
        out.append((z, f, 0.5 * hash3(np.array([z, 1.0 + f, 2.0])), 0))
    return out


FLANK = _flank()
LEG_SPOTS = {True: [(0.62, -0.02), (0.54, 0.05), (0.45, -0.02), (0.36, 0.02), (0.25, 0.0)], False: [(0.68, 0.03), (0.60, -0.07), (0.54, 0.05), (0.44, -0.02), (0.34, 0.01), (0.22, 0.0)]}
# the face's spots, sheet pixels: (x, y) seen from the front on the forehead, (z, y) from the side on the cheeks
BROW_SPOTS = [(9, 78, 5, 3), (24, 86, 5, 3), (12, 95, 5, 4), (31, 101, 6, 4)]  # x, y, half-length, half-width
CHEEK_SPOTS = [(112, 74, 6, 4), (124, 48, 6, 4), (112, 26, 5, 3), (134, 20, 6, 4), (124, 2, 5, 3), (146, 34, 6, 4)]

def marks(m, level, name, args, rest):
    PV, PT = base.part_mesh(m)
    casts = []
    if name == "body":
        for side in (-1, 1):
            for z, f, ang, hollow in FLANK if level == 0 else [q for q in FLANK if q[3]]:
                y, yc = base.body_point(z, f)
                if f > 0.8:  # over the back: cast from above and out
                    casts.append(((0.35 * side, y + 0.35, z), (-side, -1.0, 0), 0.036, 0.022, ang, 0, SPOT))
                elif hollow:
                    casts.append(((0.6 * side, y, z), (-side, 0, 0), 0.050, 0.040, ang * side + 0.4, 0.50, SPOT))
                else:
                    casts.append(((0.6 * side, y, z), (-side, 0, 0), 0.026, 0.017, ang * side, 0, SPOT))
    elif name == "head":
        at = np.array(base.NOSE_AT)
        k = base.HEAD_PX
        for side in (-1, 1):
            for x, y, L, W in BROW_SPOTS if level == 0 else ():
                casts.append((at + np.array([x * side * 1.08, y * 0.98, -120]) * k, (0, -0.25, 1.0), L * k, W * k, 1.2, 0, SPOT))
            for z, y, L, W in CHEEK_SPOTS if level == 0 else CHEEK_SPOTS[::2]:
                casts.append((at + np.array([220 * side, y, z]) * k, (-side, 0, 0), L * k, W * k, 0.5, 0, SPOT))
    elif name.startswith(("fore", "hind")) and level == 0:
        side, fore = args[0], args[1]
        path, _ = base.leg_path(side, fore, rest, level)
        ys = [p[1] for p in path][::-1]
        zs = [p[2] for p in path][::-1]
        for y, dz in LEG_SPOTS[fore]:
            casts.append(((0.6 * side, y, np.interp(y, ys, zs) + dz), (-side, 0, 0), 0.024, 0.016, 0.4 * side, 0, SPOT))
    elif name == "tail":
        for (p, w), f in zip(base.tail_path_at(TAIL_SPOTS), TAIL_SPOTS):
            casts.append(((p[0], p[1] + 0.4, p[2]), (0, -1.0, 0), 0.030, 0.022, 0.785, 0, SPOT))
    if casts:
        base.add_pieces(m, [base.spot_shapes(PV, PT, casts, lift=0.006)])


SWAP = dict(COLOURS, SCALE=SCALE, BONES=BONES, BODY=BODY, FORE=FORE, HIND=HIND, HEAD_PTS=HEAD_PTS, EAR_PTS=EAR_PTS, HEAD_OVER={}, TAIL=TAIL,
            TAIL_TIP=TAIL_TIP, tail_colour=tail_colour, MARKS=marks)


def build(level=0, head_turn=18.0, rest=False):
    """cougar.build with the jaguar's coat, build and rosettes, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

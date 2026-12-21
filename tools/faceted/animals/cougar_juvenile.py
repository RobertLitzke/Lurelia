"""Cougar kitten: the cougar (cougar.py) with a kitten's coat and face.

library/creatures/cougar_juvenile.json is `like` cougar with no `scale`, so
its voxel model is its mother's size and the game draws it at its juvenile
scale (0.62): built here at the cougar's size and SCALE, as the lion cub is
at the lioness's, so the rig's joints and blends carry over unchanged.

Its notes: paler than its mother, dark brown spots on the flanks and legs and
dark rings round the tail. No sheet, so the shape is the cougar's with a
kitten's head: a little bigger and rounder, bigger round eyes and bigger
ears. The spots are diamonds lying 4 mm over the coat, the rings are faces
of the tail, its rows set on the rings' edges.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cougar as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, smooth  # noqa: E402

NAME = "cougar_juvenile"
TITLE = "Cougar kitten"
GAME_CREATURE = "cougar_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
head_at, EYE_S, HEAD_BACK, HEAD_NOSE = base.head_at, base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE  # views.py
EYE_UP = base.EYE_UP * 1.08

COLOURS = dict(  # the entry's coat 196,166,122: paler and greyer than the mother's
    COAT=rgb(204, 170, 126),
    COAT_TOP=rgb(194, 160, 116),
    BELLY=rgb(232, 218, 194),
    CREAM=rgb(238, 230, 214),
    PAW=rgb(206, 176, 134),
    FACE=rgb(206, 172, 128),
    BROW=rgb(192, 156, 112),
    TUFT=rgb(70, 52, 36),
)
SPOT = rgb(96, 70, 46)  # the entry's spot colour
ACCENTS = [base.NOSE, base.DARK, COLOURS["TUFT"], SPOT, base.LID, base.EYE, base.IRIS]

# a kitten's head: rounder and a tenth bigger, with bigger round eyes and ears
HEAD = [(s, (w * 1.10, a * 1.08, b * 1.04, br, jw, top)) for s, (w, a, b, br, jw, top) in base.HEAD]
EAR_BASE = base.EAR_BASE * np.array([1.10, 1.0, 1.0]) + np.array([0.0, 0.010, 0.0])
EAR_TIP = base.EAR_TIP * np.array([1.12, 1.0, 1.0]) + np.array([0.0, 0.022, 0.0])
EYE_SIZE = (0.036, 0.023)
BONES = [{"ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
          "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.02)}.get(b[0], b) for b in base.BONES]

# the tail's rows on the edges of its rings: (share of the length, dark)
RINGS = [(0.48, 0.535), (0.60, 0.655), (0.72, 0.775), (0.84, 1.01)]
_fr = [0.0, 0.10, 0.24, 0.36] + [f for r in RINGS[:3] for f in r] + [0.84, 0.92]
TAIL = base.tail_path_at(_fr)
TAIL_FAR = (0, 2, 3, 4, 6, 8, 10, 11)
TIP = base.tail_path_at([1.0])[0][0]


def tail_colour(c, *_):
    f = base.tail_frac(np.asarray(c))
    dark = any(a <= f < b for a, b in RINGS)
    return mix(base.COAT, base.TUFT, 0.85) if dark else base.COAT


# spots: (z, share of the body's height from the belly) on each flank, staggered rows
SPOTS = []
for r, (f, z0) in enumerate(((0.30, -0.30), (0.50, -0.25), (0.70, -0.30))):
    for z in np.arange(z0, 0.42, 0.115):
        h = np.array([z, f, r + 0.5])
        SPOTS.append((z + 0.03 * hash3(h * 5.1), f + 0.06 * hash3(h * 7.7 + 1.0), 0.6 * hash3(h * 3.3)))
LEG_SPOTS = {True: [(0.50, 0.00), (0.36, 0.01), (0.22, 0.0)], False: [(0.58, -0.02), (0.44, 0.02), (0.32, -0.01)]}


def marks(m, level, name, args, rest):
    PV, PT = base.part_mesh(m)
    casts = []
    if name == "body":
        for side in (-1, 1):
            for z, f, ang in SPOTS:
                y, _ = base.body_point(z, f)
                casts.append(((0.6 * side, y, z), (-side, 0, 0), 0.037, 0.024, ang * side, 0, SPOT))
    elif name.startswith(("fore", "hind")) and (level == 0 or name.startswith("hind")):
        side, fore = args[0], args[1]
        path, _ = base.leg_path(side, fore, rest, level)
        ys = [p[1] for p in path][::-1]
        zs = [p[2] for p in path][::-1]
        for y, dz in LEG_SPOTS[fore]:
            casts.append(((0.6 * side, y, np.interp(y, ys, zs) + dz), (-side, 0, 0), 0.024, 0.017, 0.4 * side, 0, SPOT))
    if casts:
        base.add_pieces(m, [base.spot_shapes(PV, PT, casts)])


SWAP = dict(COLOURS, SCALE=SCALE, BONES=BONES, HEAD=HEAD, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP, EAR_W=1.2, EYE_SIZE=EYE_SIZE,
            EYE_X=base.EYE_X * 1.10, EYE_UP=base.EYE_UP * 1.08,  # with the bigger head
            TAIL=TAIL, TAIL_FAR=TAIL_FAR, TAIL_TIP=TIP, tail_colour=tail_colour, MARKS=marks)


def build(level=0, head_turn=18.0, rest=False):
    """cougar.build with the kitten's coat, head and markings, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

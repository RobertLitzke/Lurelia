"""Giant panda: the black bear (bear.py) painted in a panda's black and white,
at 0.95 of it, as library/creatures/panda.json is the bear at 0.95.

The same mesh, rig and tables. The entry paints its voxels white (bear and
muzzle 240,236,228) and recolours black (dark 36,28,24) the legs, a band over
the shoulders, the ears and two eye patches. Here those are picked face by
face from where each face sits on the bear with its head turned back straight
(so a turned head keeps its patches): every leg, a band round the chest and over the shoulders
that leans back as it rises, the hind legs' tops into the thighs, the ears,
an oval leaning down and forward round each eye, and the nose.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bear as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

NAME = "panda"
TITLE = "Giant panda"
GAME_CREATURE = "panda"
K = 0.95
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
FEED = base.FEED
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

WHITE = rgb(240, 236, 228)
WHITE_SHADE = rgb(218, 212, 202)
BLACK = rgb(36, 28, 24)
SHEEN = rgb(60, 50, 46)
# the bear's names, all white: the faces left white keep the bear's own shading
COLOURS = dict(COAT=WHITE, COAT_LIGHT=rgb(246, 243, 236), HUMP=WHITE, DARK=WHITE_SHADE, BELLY=WHITE_SHADE,
               FACE=WHITE, MUZZLE=rgb(236, 232, 224), EAR_IN=BLACK, PAW=BLACK)
ACCENTS = base.ACCENTS


def black(c):
    return mix(BLACK, SHEEN, 0.5 * hash3(c * 17.0))


def is_black(part, c, eyes):
    x, y, z = c
    if part in ("fore_l", "fore_r", "ear_l", "ear_r"):
        return True
    if part in ("hind_l", "hind_r"):  # the leg's top shows through the rump: white there
        return y < 0.74
    if part == "body":
        lean = 0.32 * (y - 0.55)  # the band leans back as it rises over the shoulders
        if -0.60 + lean < z < -0.30 + lean:
            return True
        return z > 0.22 and y < 0.68 and abs(x) > 0.14  # the thighs, low, joining the hind legs
    if part == "neck":
        lean = 0.32 * (y - 0.55)
        return z > -0.60 + lean and y < 0.80
    if part == "head":
        for e in eyes:
            d = c - e
            # an oval leaning down and forward from the eye
            u = d[2] * 0.8 + d[1] * 0.6
            v = -d[2] * 0.6 + d[1] * 0.8
            if (u / 0.075) ** 2 + (v / 0.050) ** 2 + (d[0] / 0.06) ** 2 < 1.0:
                return True
    return False


def paint(V, T, C):
    """Each face's colour from where it sits on the rest pose V (bear metres)."""
    cen = V[T].mean(1)
    C = np.array(C, float)
    eye_c = rgb(12, 9, 8)
    a, b = RANGES["head"]
    in_head = (T[:, 0] >= a) & (T[:, 0] < b)
    is_eye = in_head & (np.abs(C - eye_c).max(1) < 0.05)
    eyes = [cen[is_eye & (cen[:, 0] * s > 0)].mean(0) for s in (-1, 1) if (is_eye & (cen[:, 0] * s > 0)).any()]
    keep = np.zeros(len(T), bool)
    for acc in base.ACCENTS:  # nose, lids, eyes and claws keep their own colours
        keep |= np.abs(C - acc).max(1) < 0.05
    part_of = np.empty(len(T), object)
    for name, (s, e) in RANGES.items():
        part_of[(T[:, 0] >= s) & (T[:, 0] < e)] = name
    for i, c in enumerate(cen):
        if not keep[i] and is_black(part_of[i], c, eyes):
            C[i] = black(c)
    return C


def build(level=0, head_turn=20.0, rest=False):
    """bear.build all white at this size, then the black painted on by the rest pose."""
    V, T, C = swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)
    RV = np.asarray(V) / SCALE
    if head_turn and not rest:  # turned back, so the patches stay where they are on the face
        RV = base.turn_head(RV, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], -head_turn)
    return V, T, paint(RV, np.asarray(T), C)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Fae elephant: the elephant (elephant.py) at 0.45 of it, pale lilac, mossed
along the back, with small tusks that glow, as library/creatures/fae_elephant.json
is the elephant at 0.45.

The same mesh, rig, joints and graze numbers. The entry's colours: coat
196,180,212, hide 170,152,190, nail 150,140,160, dark 36,28,24, moss 92,130,70
and tusk 214,200,255 glowing 1.4 (the fae horse's mane glows 1.4 too). Its
extra_ops lay a flat ellipsoid of moss along the back from the withers to the
rump and two small clumps on it: here the body's faces take the moss by
position (a ragged-edged band over the spine) and two low clumps are seated on
the back. The tusks are the elephant's at 0.6 of their length. The voxel fae
elephant is 1,074 triangles near.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import elephant as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, hash3, mix, rgb, skin, surface_hit, unit  # noqa: E402

NAME = "fae_elephant"
TITLE = "Fae elephant"
GAME_CREATURE = "fae_elephant"
K = 0.45
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
# export.py reads blends as game metres on the scaled model
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = dict(base.FEED)
CARRY = base.CARRY

COLOURS = dict(
    COAT=rgb(196, 180, 212),
    COAT_TOP=rgb(210, 196, 224),
    COAT_LOW=rgb(178, 161, 197),
    BELLY=rgb(162, 146, 182),
    FACE=rgb(200, 184, 216),
    TRUNK=rgb(184, 166, 202),
    TRUNK_RIDGE=rgb(170, 152, 190),
    TRUNK_TIP=rgb(158, 140, 178),
    MOUTH=rgb(104, 86, 116),
    LEG=rgb(176, 160, 196),
    HIND_LEG=rgb(170, 152, 190),
    FOOT=rgb(184, 170, 202),
    NAIL=rgb(150, 140, 160),
    EAR=rgb(192, 176, 210),
    EAR_IN=rgb(206, 172, 204),
    EAR_EDGE=rgb(170, 152, 190),
    TUSK_BASE=rgb(200, 186, 242),
    TUSK=rgb(214, 200, 255),
    TUSK_TIP=rgb(230, 220, 255),
    HAIR=rgb(96, 80, 112),
    LID=rgb(120, 100, 132),
    EYE=rgb(36, 28, 24),
)
MOSS = rgb(92, 130, 70)
MOSS_LIGHT = rgb(112, 152, 84)
ACCENTS = [COLOURS["EYE"], COLOURS["LID"], COLOURS["NAIL"], COLOURS["TUSK"]]


def glow(c):
    """1.4 for the tusks' violet-white, 0 for the rest. By the nearest named colour
    (`_form.nearest_glow`) the coat's lit facets, as pale as the tusk tips, glowed too: the
    tusks alone are blue over 240 and well bluer than red and green."""
    r, g, b = (float(x) * 255 for x in c[:3])
    return 1.4 if b >= 238 and b - (r + g) / 2 >= 26 else 0.0


def moss(c):
    """Moss over the spine from the withers to the rump, its edge ragged."""
    z = c[2]
    if not -1.05 < z < 1.35:
        return None
    rag = 0.10 * hash3(np.array([c[0] * 3.0, 0.0, z * 4.0]))
    width = 0.52 * math.sqrt(max(0.0, 1.0 - ((z - 0.15) / 1.25) ** 2)) + rag
    if abs(c[0]) > width or c[1] < 2.30:
        return None
    return MOSS if hash3(np.array([c[0] * 7.0, c[1], z * 7.0])) > -0.2 else MOSS_LIGHT


CLUMPS = [(-0.12, -0.35), (0.20, 0.55)]  # x, z on the back, as the entry's two moss boxes


def back_extras(m, BV, BT, level):
    """Two low clumps of moss, each a four-sided mound seated on the back."""
    for q, (x, z) in enumerate(CLUMPS):
        hit, n = surface_hit(BV, BT, np.array([x, 8.0, z]), -UP)
        if hit is None:
            continue
        side = unit(np.cross(n, np.array([1.0, 0.0, 0.0])))
        across = unit(np.cross(n, side))
        r = 0.16
        ring = np.array([hit - n * 0.02 + (side * math.cos(a) + across * math.sin(a)) * r
                         for a in (0.3, 1.9, 3.4, 4.9)])
        col = MOSS_LIGHT if q else mix(MOSS, MOSS_LIGHT, 0.5)
        skin(m, [ring], lambda *_, c=col: c, start="flat", end=hit + n * 0.10)


def _tusks():
    p0 = np.array(base.TUSK_PATH[0])
    return [tuple(p0 + (np.array(p) - p0) * 0.6) for p in base.TUSK_PATH]


SWAP = dict(COLOURS, SCALE=SCALE, moss=moss, back_extras=back_extras, TUSK_PATH=_tusks())


def build(level=0, head_turn=0.0, rest=False):
    """elephant.build in the fae colours at this size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

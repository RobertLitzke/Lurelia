"""Fae horse: the horse (horse.py) smaller and lilac, with a glowing violet
mane and tail, at 0.85 of it, as library/creatures/fae_horse.json is the
horse at 0.85.

The same mesh, rig and tables. The entry's colours: coat 190,166,210, belly
226,214,236, muzzle 150,120,150 and mane 214,170,255 glowing 1.4 (its notes:
the mane and tail glow violet at dusk). Here the mane, forelock and tail take
that glow (`_form.nearest_glow`, so the shaded locks glow with them), and the
horse's blaze is a paler lilac rather than cream. The horse is 1,306
triangles near and the voxel fae horse 1,244; five-sided leg rings
(`horse.LEG_SIDES`) bring this one under it.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import horse as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "fae_horse"
TITLE = "Fae horse"
GAME_CREATURE = "fae_horse"
K = 0.85
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

COLOURS = dict(
    COAT=rgb(190, 166, 210),
    COAT_TOP=rgb(206, 186, 224),
    BELLY=rgb(226, 214, 236),
    SHADE=rgb(166, 142, 190),
    FACE=rgb(196, 174, 214),
    BLAZE=rgb(224, 212, 236),
    MUZZLE=rgb(150, 120, 150),
    NOSE=rgb(70, 54, 72),
    MANE=rgb(214, 170, 255),
    MANE_DARK=rgb(176, 128, 236),
    HOOF=rgb(96, 84, 104),
    TAIL_TOP=rgb(214, 170, 255),
    TAIL_HAIR=rgb(184, 136, 242),
    EAR_IN=rgb(132, 104, 150),
    EAR_DARK=rgb(160, 134, 184),
    LID=rgb(70, 52, 78),
)
ACCENTS = [COLOURS["NOSE"], COLOURS["LID"], base.EYE, COLOURS["HOOF"]]
glow = nearest_glow(dict(COLOURS, EYE=base.EYE),
                    dict(MANE=1.4, MANE_DARK=1.4, TAIL_TOP=1.4, TAIL_HAIR=1.4))


def build(level=0, head_turn=22.0, rest=False):
    """horse.build in the fae colours at this size, put back afterwards."""
    return swapped(base, dict(COLOURS, SCALE=SCALE, LEG_SIDES=5), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

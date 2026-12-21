"""Bumblebee: the honeybee (bee.py) rounder, fuzzier and black and yellow, at the
entry's 1.6.

library/creatures/bumblebee.json is the bee at scale 1.6 with bee and fuzz both
yellow (230,196,70) and a bigger abdomen (an ellipsoid 2.75 voxels round over the
bee's 2.2), the thorax's front and the abdomen's tail recoloured dark. So the
same head, wings and legs, a rounder body with its points pushed alternately out
and in and a stronger jitter for the fur, and bands as whole rings of facets: a
dark front to the thorax, a yellow collar, a dark band, a yellow band and a dark
tail. The voxel bumblebee's yellow covers the bee's middle stripes; the dark band
here is the bee's, kept so it reads as a bumblebee and not a yellow bee.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bee as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "bumblebee"
TITLE = "Bumblebee"
GAME_CREATURE = "bumblebee"
K = 1.6
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

YELLOW = rgb(230, 196, 70)
SWAP = dict(
    GOLD=YELLOW,
    FUZZ=YELLOW,
    JITTER=0.13,
    SHAG=0.03,
    # the wings lifted onto the taller body
    FOREWING=[(x, y + 0.75, z) for x, y, z in base.FOREWING],
    HINDWING=[(x, y + 0.85, z) for x, y, z in base.HINDWING],
    # rounder: the abdomen as deep and wide as the voxel one's 2.75 voxels
    BODY=[
        (13.6, 5.75, 2.3, 2.25),    # thorax
        (15.1, 5.65, 2.45, 2.4),    # thorax to abdomen
        (16.9, 5.55, 2.8, 2.75),
        (18.8, 5.5, 2.7, 2.65),
        (20.2, 5.45, 2.0, 1.95),
    ],
    BODY_END=(0.0, 5.35, 21.4),
    BANDS=["DARK", "GOLD", "DARK", "GOLD", "DARK", "DARK"],
    BANDS_FAR=["DARK", "GOLD", "DARK", "DARK", "DARK"],
)
ACCENTS = [base.EYE]


def build(level=0, head_turn=0.0, rest=False):
    """bee.build with this module's colours, body and size, put back afterwards."""
    return swapped(base, dict(SWAP, SCALE=SCALE), base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

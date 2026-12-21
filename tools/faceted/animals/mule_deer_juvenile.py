"""Mule deer fawn: the mule deer doe (mule_deer_female.py) with the whitetail fawn's
white spots (deer_juvenile.add_spots: small diamond cones seated on the body),
bigger, rounder eyes and still bigger ears. No sheet.

library/creatures/mule_deer_juvenile.json is `like: mule_deer_female` with spots;
the game draws it at its 0.62 juvenile scale, so it is the doe's size here, as
deer_juvenile is deer_female's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer_female as base  # noqa: E402
import deer_juvenile  # noqa: E402
import mule_deer  # noqa: E402
import mule_deer_female as doe  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "mule_deer_juvenile"
TITLE = "Mule deer fawn"
GAME_CREATURE = "mule_deer_juvenile"
SCALE = doe.SCALE
HEAD_FOCUS = doe.HEAD_FOCUS
REFS = doe.REFS
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, SHAPE = doe.EYE_S, doe.HEAD_BACK, doe.HEAD_NOSE, doe.head_at, doe.SHAPE
BONES = doe.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = doe.FEED
ACCENTS = doe.ACCENTS

SPOT = rgb(232, 222, 204)  # the entry's spot, a touch lighter
SWAP = mule_deer.swaps(base, mule_deer.COLOURS, ear_base=(-0.02, 0.14, 0.14), ear_len=0.62, ear_w=0.18,
                       rump=(0.86, 1.88, 1.42), tail_path=doe.TAIL_PATH, with_antlers=False)
_coat_body = base.body


def body(m, lv):
    _coat_body(m, lv)
    swapped(deer_juvenile, dict(SPOT=SPOT), deer_juvenile.add_spots, m, lv)


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
    sh = dict(shape or {}, scale=SCALE)
    sw = dict(SWAP, body=body, EYE_K=deer_juvenile.EYE_K)
    return swapped(base, sw, base.build, level, head_turn, False, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

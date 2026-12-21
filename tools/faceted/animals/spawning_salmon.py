"""Spawning salmon (the male on the run): the salmon (salmon.py) with its
colours, back and jaw swapped, as a form.

library/creatures/spawning_salmon.json is `like` salmon with no scale, so it
takes the salmon's rig and the voxel salmon's size; SCALE stays the salmon's.
Its notes give crimson flanks and olive-green heads, and its run morph a dark
olive-bronze back and coppery red flanks.

What makes it the spawning male: the hump, the back raised behind the head
(the rings over the gill and the dorsal's front lifted, the dorsal fin lifted
with them); the kype, a lower jaw that hooks up in front of a snout bent down
to meet it (its own wedge, built with the body); an olive-green head over a
dark olive-bronze back; deep crimson flanks; a dull grey-rose belly; dark fins.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import salmon as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, mix, rgb, skin, smooth  # noqa: E402

NAME = "spawning_salmon"
TITLE = "Spawning salmon"
GAME_CREATURE = "spawning_salmon"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = {}
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# ------------------------------------------------------------------ colours
HEAD = rgb(84, 98, 52)        # olive-green head
HEAD_LO = rgb(112, 118, 74)
BRONZE = rgb(64, 54, 36)      # the run morph's dark olive-bronze back
CRIMSON = rgb(158, 38, 40)    # the upper flank
RED = rgb(178, 56, 50)        # the lower flank, a shade lighter
BELLY = rgb(150, 122, 116)    # dull grey-rose
FIN = rgb(48, 46, 36)
TAILC = rgb(58, 52, 40)
JAW = rgb(132, 128, 86)       # the kype, the head's olive, paler
ACCENTS = [base.EYE]

# ------------------------------------------------------------------ the hump
# The salmon's rings with the back raised from the gill to the dorsal fin.
BODY = [
    (-0.410, 0.262, 0.182, 0.046),
    (-0.270, 0.352, 0.148, 0.072),   # the hump rises behind the head
    (-0.090, 0.392, 0.136, 0.078),   # its top, ahead of the dorsal fin
    (0.050, 0.346, 0.150, 0.066),
    (0.180, 0.300, 0.182, 0.044),
    (0.320, 0.268, 0.214, 0.020),
]
NOSE = (0.0, 0.192, -0.488)          # the snout bent down over the kype
DORSAL = [(-0.075, 0.380), (-0.030, 0.462), (0.035, 0.440), (0.055, 0.340)]
# the kype: the lower jaw hooking up in front, a wedge in the midline plane, (z, y)
KYPE = [(-0.380, 0.206), (-0.505, 0.226), (-0.500, 0.196), (-0.420, 0.178)]
KYPE_TH = 0.014


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    head = smooth(-0.24, -0.30, z)
    if band == 0:
        return HEAD if head > 0.5 else BRONZE
    if band == 1:
        top, bot = base.depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        if head > 0.5:
            return HEAD_LO
        return CRIMSON if f < 0.5 else RED
    return mix(BELLY, HEAD_LO, head)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in base.BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(base.section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=base.BODY_END, jitter=0.001 if level == 0 else 0.0, seed=5,
         organic=base.ORGANIC)
    # the kype, built with the body so it takes the body's tag
    rim = [(0.0, yy, zz) for zz, yy in KYPE]
    base.lens(m, rim, np.mean(rim, axis=0), (1.0, 0.0, 0.0), KYPE_TH, JAW)


def tail_colour(c, i, j):
    return TAILC


SWAP = dict(
    BODY=BODY, NOSE=NOSE, DORSAL=DORSAL, body=body, body_colour=body_colour,
    BACK=BRONZE, SNOUT=HEAD, FIN=FIN, TAILC=TAILC, SPOT=FIN, tail_colour=tail_colour,
)


def build(level=0, head_turn=0.0, rest=False):
    """salmon.build with the spawning male's back, jaw and colours, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
EYE_S = base.EYE_S
head_at = base.head_at

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

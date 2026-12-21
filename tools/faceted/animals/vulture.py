"""White-backed vulture: the condor (condor.py) recoloured for the library's
`vulture` ("a brown soaring plank with a bald head"; body 78,68,58, belly
92,80,68, head 196,188,176, brow 170,160,150, beak 70,62,54, wing 62,54,48,
wing tip 40,34,30, tail 54,48,44, legs 110,100,90, white 240,236,228, scale
0.75; its extra op paints the lower back white).

The bare head and neck are grey-white over dark grey wrinkles, the ruff
white, the body, coverts and tail brown and the flight feathers near black.
By position: the white patch on the lower back and rump (`body_colour`, above
the spine from the middle of the back to the tail) and the pale underwing
coverts in front of the dark flight feathers (`lower_colour`), as a
white-backed vulture shows in flight. The condor's shape stays; the white
back is mostly under the folded wings when it perches.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import condor as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, smooth  # noqa: E402

NAME = "vulture"
TITLE = "White-backed vulture"
GAME_CREATURE = "vulture"
K = 0.75  # the entry's scale against the condor
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
# for views.py's eye.png
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def head_s_dy(c):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    return s, c[1] - base.head_at(s)[1]

WHITE = rgb(240, 236, 228)
WHITE_SHADE = rgb(218, 212, 202)
BROWN = rgb(78, 68, 58)
BROWN_DARK = rgb(62, 54, 46)
BELLY = rgb(92, 80, 68)
EYE = base.EYE
ACCENTS = [EYE]


def body_colour(c, i, j):
    z, y = c[2], c[1]
    d = y - base.spine_frame(z)[1]
    if d > 0.0:
        if 0.0 < z < 0.20:  # the white lower back and rump
            return mix(WHITE, WHITE_SHADE, 0.6 * tone(c, 23.0))
        return mix(BROWN, BROWN_DARK, 0.4 * tone(c, 23.0))
    return mix(BELLY, BROWN_DARK, 0.6 * tone(c, 23.0))


def lower_colour(c, f):
    """The pale underwing coverts in front of the dark flight feathers."""
    if f < 0.48:
        return mix(WHITE_SHADE, BELLY, 0.35 * tone(c, 11.0))
    return mix(rgb(40, 34, 30), BROWN_DARK, 0.4 * tone(c, 11.0))


COLOURS = dict(
    SKIN=rgb(196, 188, 176), SKIN_DARK=rgb(150, 142, 134), SKIN_LIGHT=rgb(212, 206, 196), NECK_COL=rgb(110, 102, 96),
    RUFF=WHITE, RUFF_SHADE=WHITE_SHADE, BODY_COL=BROWN, BODY_DARK=BROWN_DARK, BACK=BROWN, COVERT=rgb(88, 76, 64),
    COVERT_LIGHT=rgb(106, 92, 78), REMIGES=rgb(50, 42, 36), PRIMARY=rgb(40, 34, 30), UNDERWING=WHITE_SHADE,
    BAR=BELLY, BREAST_SHADE=BROWN_DARK, TAIL_COL=rgb(54, 48, 44), TAIL_LIGHT=rgb(66, 58, 52),
    TAIL_UNDER=rgb(48, 42, 38), THIGH=BROWN_DARK, FOOT=rgb(110, 100, 90), BEAK=rgb(70, 62, 54),
    BEAK_TIP=rgb(44, 40, 36), LID=rgb(120, 110, 102),
)
SWAPS = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, lower_colour=lower_colour)

def build(*a, **k):
    return swapped(base, SWAPS, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAPS, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

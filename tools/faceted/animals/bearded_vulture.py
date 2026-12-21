"""Bearded vulture: the condor (condor.py) recoloured for the library's
`bearded_vulture` ("a huge slate-winged vulture with a cream head and a
rust-orange breast it stains itself in iron mud"; body 196,118,62, belly
204,126,66, head 232,220,196, brow 30,28,30, eye 210,60,40, beak 70,66,62,
wing and tail 70,74,82, wing tip 50,52,58, legs 120,120,124, scale 1.05).

Painted by position: a cream head with the black mask through the eye to the
bill and the black "beard" under it, a red ring round the eye (the lid), the
neck and the condor's ruff rust-orange as the breast and belly are, the back,
wings and tail slate with paler streaked coverts, grey legs. The condor's
shape stays: its bare neck, ruff and crest read here as feathering, and a
bearded vulture's narrow pointed wings and long wedge tail are shape changes
this form doesn't make.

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

NAME = "bearded_vulture"
TITLE = "Bearded vulture"
GAME_CREATURE = "bearded_vulture"
K = 1.05  # the entry's scale against the condor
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

CREAM = rgb(232, 220, 196)
CREAM_SHADE = rgb(214, 200, 172)
BLACK = rgb(30, 28, 30)
RED = rgb(210, 60, 40)
RUST = rgb(196, 118, 62)
RUST_DARK = rgb(170, 100, 54)
SLATE = rgb(70, 74, 82)
EYE = base.EYE
ACCENTS = [EYE, RED, BLACK]


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if s > 0.35 and abs(dy - base.EYE_UP) < 0.016:  # the black mask, through the eye to the bill
        return BLACK
    if s > 0.70 and dy < -0.012:  # the beard under the bill
        return BLACK
    return mix(CREAM, CREAM_SHADE, 0.5 * tone(c, 29.0))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    d = y - base.spine_frame(z)[1]
    if d > 0.0 and z > -0.20:  # the slate back
        return mix(SLATE, rgb(56, 60, 68), 0.5 * tone(c, 23.0))
    return mix(RUST, RUST_DARK, 0.5 * tone(c, 23.0))


COLOURS = dict(
    SKIN=rgb(222, 180, 130), SKIN_DARK=rgb(206, 150, 96), SKIN_LIGHT=CREAM, NECK_COL=rgb(214, 150, 92),
    RUFF=RUST, RUFF_SHADE=RUST_DARK, BODY_COL=RUST, BODY_DARK=RUST_DARK, BACK=SLATE, COVERT=rgb(78, 82, 92),
    COVERT_LIGHT=rgb(104, 108, 116), REMIGES=rgb(62, 66, 74), PRIMARY=rgb(50, 52, 58), UNDERWING=rgb(60, 62, 70),
    BAR=rgb(54, 56, 62), BREAST_SHADE=rgb(70, 72, 80), TAIL_COL=SLATE, TAIL_LIGHT=rgb(84, 88, 96),
    TAIL_UNDER=rgb(62, 64, 72), THIGH=RUST_DARK, FOOT=rgb(120, 120, 124), TALON=rgb(40, 38, 40),
    BEAK=rgb(70, 66, 62), BEAK_TIP=rgb(50, 48, 46), LID=RED,
)
SWAPS = dict(COLOURS, SCALE=SCALE, head_colour=head_colour, body_colour=body_colour)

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

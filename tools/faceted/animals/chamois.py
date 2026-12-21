"""Chamois: the serow female (serow_female.py over serow.py) recoloured, with
its own horns, for the library's `chamois` ("a small brown goat-antelope with
a pale face and short hooked horns"; `like` serow at 0.95, coat 118,82,56,
light 222,206,180). No sheet.

The female's sleek build and rig, in a warm brown coat with a dark stripe down
the crest and back, a darker band low on the flanks and dark brown legs, a
pale cream face, cheeks and throat, the chamois's dark stripe from the horn
base through the eye to the corner of the mouth, a dark tail, and short black
horns that rise straight up off the forehead and hook sharply back at the tip.
Built through `_form.swapped`, as the rime wolf and arctic fox are.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import serow as base  # noqa: E402
import serow_female as doe  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb, smooth, unit  # noqa: E402

NAME = "chamois"
TITLE = "Chamois"
GAME_CREATURE = "chamois"
K = 0.95  # the entry's scale against the serow
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = doe.REFS  # no sheet of its own: the serow female's outline
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]  # blends are game metres
FEED = dict(base.FEED)
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

COLOURS = dict(
    COAT=rgb(118, 82, 56),
    COAT_TOP=rgb(126, 90, 62),
    COAT_SHADE=rgb(84, 58, 40),     # the dark band low on the flanks
    BELLY=rgb(98, 72, 52),
    MANE=rgb(58, 42, 30),           # the dark stripe down the crest and back
    RUFF=rgb(222, 206, 180),        # pale throat and cheeks
    FACE=rgb(222, 206, 180),
    FACE_SHADE=rgb(200, 184, 158),
    BROW=rgb(210, 192, 164),
    MUZZLE=rgb(214, 200, 176),
    LEG=rgb(64, 46, 34),
    LEG_SHADE=rgb(52, 38, 30),
    EAR_OUT=rgb(118, 82, 56),
    EAR_IN=rgb(70, 52, 40),
    TAIL=rgb(58, 42, 30),
    HORN=rgb(30, 26, 24),
    HORN_RIDGE=rgb(36, 31, 28),
    HORN_TIP=rgb(24, 21, 20),
)
STRIPE = rgb(52, 38, 30)
ACCENTS = [base.NOSE, base.HOOF, base.EYE, COLOURS["HORN"]]

# Short horns, one side (+x), in the serow's traced metres: from inside the
# skull straight up off the forehead ahead of the ears, then hooked sharply
# back and down at the tip.
HORN_PATH = [
    (0.028, 0.99, -0.748, 0.015),
    (0.034, 1.06, -0.752, 0.017),
    (0.040, 1.13, -0.752, 0.015),
    (0.045, 1.185, -0.746, 0.012),
    (0.049, 1.218, -0.728, 0.010),
    (0.051, 1.228, -0.703, 0.007),
    (0.052, 1.212, -0.680, 0.005),
    (0.052, 1.188, -0.668, 0.003),
]

_head_colour = base.head_colour


def head_colour(c):
    """The serow's head colours (pale here), with the dark stripe from the horn
    base through the eye to the corner of the mouth."""
    col = _head_colour(c)
    t = base.HEAD_NOSE - base.HEAD_BACK
    L = np.linalg.norm(t)
    t = t / L
    s = float((c - base.HEAD_BACK) @ t) / L
    v = unit(np.cross(t, np.array([1.0, 0, 0])))
    if v[1] < 0:
        v = -v
    h = float((c - base.head_at(min(max(s, 0.0), 1.0))) @ v)
    if 0.08 < s < 0.86 and abs(c[0]) > 0.02:
        line = float(np.interp(s, [0.08, 0.30, 0.86], [0.13, 0.075, -0.005]))
        k = smooth(0.030, 0.018, abs(h - line))
        if k > 0.5:
            return STRIPE if col is not base.NOSE else col
        col = mix(col, STRIPE, k)
    return col


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    names = dict(doe.SWAP, BONES=BONES, HORN_PATH=HORN_PATH, RIDGED_TO=0.45, head_colour=head_colour, **COLOURS)
    V, T, C = swapped(base, names, base.build, level, head_turn=head_turn, rest=rest,
                      scale=SCALE if scale is None else scale)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Steppe sheep ewe, traced from refs/steppe_sheep_female_sheet.jpeg (the user's four-view sheet).

The steppe sheep's female form (library steppe_sheep_female, `like`
steppe_sheep at 0.92). Her sheet is drawn at the ram's pixel scale and
place, and her side, top and front outlines match his to a pixel or two
everywhere but the neck, the withers and the horns, so she is traced at his
1.4 m and nose position and takes his head, eyes, legs, tail and rig. What
differs: no throat mane, so a slimmer neck whose throat runs 4-9 cm higher;
withers 3-4 cm lower where his mane stood over them; a belly a little
higher where his sheath was; ears 2.5 cm higher and further out; and short
ridged horns that rise off the forehead and sweep back and out to tips over
the ears, where he has a full curl. Like the lioness she swaps the ram
module's tables for the length of build().
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import steppe_sheep as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "steppe_sheep_female"
TITLE = "Steppe sheep (ewe)"
GAME_CREATURE = "steppe_sheep_female"
# the ram's SCALE times the library form's `scale` (0.92)
SCALE = base.SCALE * 0.92
HEAD_FOCUS = (0.0, 0.92 * SCALE, -0.70 * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/steppe_sheep_female_sheet.jpeg", crop=(1500, 110, 2350, 790), nose_px=32, rump_px=806,
                 ground_px=666, nose_z=-0.868, length=1.4, bg="sat"),
    "top": dict(image="refs/steppe_sheep_female_sheet.jpeg", crop=(200, 900, 1160, 1400), nose_px=27, rump_px=900,
                mid_px=258, nose_z=-0.868, length=1.4, bg="sat"),
}

# for views.py
EYE_S = base.EYE_S
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(  # medians over patches of her side panel; the coat a shade warmer than his
    COAT=rgb(202, 152, 100),
    HORN=rgb(182, 144, 102),
    HORN_RIDGE=rgb(160, 122, 86),
    HORN_TIP=rgb(206, 174, 132),
)
ACCENTS = [base.NOSE, base.HOOF, base.EYE, COLOURS["HORN_RIDGE"]]

# His rings with the withers 3-4 cm lower (his mane stood over them) and the
# belly 1 cm higher at z 0.16; behind z 0.05 the outlines agree.
BODY = [
    (-0.56, 0.76, 0.56, 0.08, 0.5),
    (-0.50, 0.84, 0.47, 0.13, 0.45),
    (-0.40, 0.865, 0.43, 0.16, 0.42),
    (-0.26, 0.875, 0.42, 0.17, 0.45),
    (-0.12, 0.862, 0.42, 0.16, 0.5),
    (0.02, 0.87, 0.41, 0.172, 0.55),
    (0.16, 0.88, 0.44, 0.165, 0.55),
] + list(base.BODY[7:])
# the shoulder blade's top row lowered with the withers
FORE = [(x, z, y - (0.02 if y > 0.8 else 0.0), w, f, b) for x, z, y, w, f, b in base.FORE]

NECK = [  # z, crest, throat, half-width: from her side columns; no mane, so a higher, slimmer throat
    (-0.36, 0.85, 0.48, 0.13),   # inside the chest
    (-0.44, 0.885, 0.48, 0.118),
    (-0.52, 0.945, 0.59, 0.10),
    (-0.58, 0.98, 0.665, 0.086),
    (-0.63, 0.955, 0.74, 0.076),  # into the back of the head
]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        rings.append(np.array([(x, (top + bot) / 2 + y, z) for x, y in full_ring(base.neck_half(a, w, a))]))

    def col(c, *_):
        x, y, z = c
        col = mix(base.COAT, base.COAT_TOP, smooth(0.86, 0.95, y))
        # the pale throat and bib under the neck, rising toward the jaw
        line = 0.60 + 0.16 * smooth(-0.40, -0.64, z)
        return mix(col, base.CREAM, smooth(line + 0.04, line - 0.04, y))

    skin(m, rings, col, start="flat", end=(0, 0.88, -0.66), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


EAR_BASE = np.array([0.07, 0.945, -0.585])
EAR_TIP = np.array([0.205, 1.03, -0.505])  # front panel: tips at +-0.21, 2.5 cm higher than his


def ear(m, level, side):
    """The ram's spoon ear (pale hollow forward and out), to her tip."""
    sx = -side  # the head frame's u points to -x
    base_ = EAR_BASE * np.array([sx, 1.0, 1.0])
    tip = EAR_TIP * np.array([sx, 1.0, 1.0])
    axis = unit(tip - base_)
    face = unit(np.array([0.45 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base_)
    rows = [(-0.34, 0.010, 0.008), (0.05, 0.026, 0.012), (0.40, 0.035, 0.013), (0.72, 0.027, 0.010),
            (0.99, 0.006, 0.005)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base_ + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base_) @ axis / L
        if j == 1 and 0.08 < f < 0.92:
            return base.EAR_IN
        return base.FACE_SHADE

    skin(m, rings, col, start="flat", end=base_ + axis * L * 1.02)
    return base_


# Her horn's centreline (one side, +x) and radius: from inside the skull, up
# off the forehead ahead of the ears, then back and out in one arc to a tip
# over and behind the ear. y and z from the side panel, x from the front
# panel (tips at +-0.25, the top of the arc at +-0.15), radius from the
# band's depth square to it.
HORN_PATH = [
    (0.040, 0.965, -0.655, 0.027),
    (0.050, 1.025, -0.636, 0.027),
    (0.068, 1.069, -0.609, 0.025),
    (0.102, 1.105, -0.573, 0.022),
    (0.148, 1.123, -0.519, 0.019),
    (0.193, 1.120, -0.465, 0.015),
    (0.226, 1.105, -0.419, 0.010),
    (0.248, 1.085, -0.387, 0.006),
]

# The ram's rig (the bighorn's bones, through `like`): his joints carry over,
# since she is traced at his size and place. export.py reads a blend as game
# metres on the scaled model, so the blends shrink with her SCALE.
BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]
FEED = dict(base.FEED)

SWAP = dict(BODY=BODY, FORE=FORE, HORN_PATH=HORN_PATH, neck=neck, ear=ear, BONES=BONES, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=18.0, rest=False):
    V, T, C = swapped(base, SWAP, base.build, level, head_turn=head_turn, rest=rest, scale=SCALE)
    RANGES.clear()
    RANGES.update(base.RANGES)
    TAGS[:] = base.TAGS
    JOINTS.clear()
    JOINTS.update(base.JOINTS)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

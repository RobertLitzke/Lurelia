"""White-tailed sea eagle: the red-tailed hawk (hawk.py) recoloured for the
library's `sea_eagle` ("broad brown wings like a barn door, a pale head and the
white wedge of tail"; body 96,76,56, belly 90,70,50, head 200,188,160, brow
184,170,140, wing 78,62,46, wing tip 52,40,30, tail 238,236,228, beak, cere and
legs 236,196,60, scale 1.75).

The hawk's colour constants alone carry it: brown back, breast and coverts
(the coverts a little paler, as a sea eagle's are), dark flight feathers and
underwing, the head and nape pale buff, the tail white on both sides, the
beak, cere and feet yellow. The eye stays black.

The shape changes are swapped in as well: broad plank wings, nearly
parallel-edged and longer than the hawk's (span about 2.6 times the glide
length), ending in six deep fingers; a short white wedge of a tail (the hawk's
`tail` with a pointed end in place of its rounded fan); a deep, heavy bill
with a fuller face in front of the eye to carry it. The wrist joint moves
with the wing (BONES).

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import hawk as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, rgb, skin, smooth  # noqa: E402

NAME = "sea_eagle"
TITLE = "White-tailed sea eagle"
GAME_CREATURE = "sea_eagle"
K = 1.75  # the entry's scale against the hawk
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS

# ---------------------------------------------------------------- shape
# Plank wings in the hawk's wing frame (traced metres, before SCALE): out from
# the midline, leading and trailing edges back from the hawk's root leading
# edge, thickness. The chord about 0.44 of the glide length all the way out
# (the hawk's tapers from 0.41), then six deep fingers.
WING = [
    (0.050, 0.000, 0.290, 0.034),
    (0.160, -0.010, 0.300, 0.030),
    (0.270, -0.020, 0.305, 0.025),
    (0.360, -0.026, 0.300, 0.020),  # the wrist
    (0.450, -0.022, 0.292, 0.016),
    (0.540, -0.016, 0.282, 0.012),
]
WRIST_I = 3
WRIST_X = WING[WRIST_I][0]
WRIST_LEAD = WING[WRIST_I][1]
HAND_X = 0.42
FAR_WING = (0, 2, 3, 5)
FINGER_MX = 0.520  # where the fingers leave the hand


def _sheet(x, z):
    """Wing frame (out, back from the root's leading edge) -> the hawk's sheet
    metres, which its finger code takes."""
    return base.SHOULDER_SHEET[0] + (x - base.SHOULDER[0]) / base.SPAN_K, z + base.SHOULDER_SHEET[1]


# base z, tip (out, z), half-chord, in the wing frame: the middle fingers longest
_FING = [(0.005, (0.780, 0.030), 0.022), (0.055, (0.830, 0.088), 0.024), (0.105, (0.845, 0.148), 0.024),
         (0.155, (0.830, 0.206), 0.024), (0.205, (0.790, 0.256), 0.023), (0.250, (0.730, 0.296), 0.021)]
FINGER_X = _sheet(FINGER_MX, 0.0)[0]
FINGERS = [(_sheet(FINGER_MX, zb)[1], _sheet(tx, tz), hc) for zb, (tx, tz), hc in _FING]

# A short wedge of a tail: the hawk's rows drawn in toward the root by 0.72,
# a little narrower, the end pointed (tail()).
TAIL = [(base.TAIL[0][0] + (z - base.TAIL[0][0]) * 0.72, base.TAIL[0][1] + (y - base.TAIL[0][1]) * 0.72, w, h, dr)
        for (z, y, _, h, dr), w in zip(base.TAIL, (0.034, 0.052, 0.064, 0.070, 0.072))]
WEDGE = 0.048  # how far the middle feathers run past the outer ones


def tail(m, level):
    """The hawk's tail with a wedge-shaped end."""
    rows = base.TAIL if level == 0 else [base.TAIL[i] for i in base.FAR_TAIL]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.tail_half(w, h, dr, level)))
             for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * (0.004 + WEDGE * (1.0 - abs(p[0]) / w_last)) for p in rings[-1]]))

    def col(c, i, j):
        if i == 0:
            return base.BACK
        return mix(base.TAIL_COL, base.TAIL_LIGHT, 0.5 * tone(c, 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# A deep, heavy bill (the bald eagle's proportions: about 0.6 of the head's
# length and two thirds of its depth), and a fuller face in front of the eye.
BEAK_PATH = [  # z, y, half-width, half-depth (upper mandible)
    (-0.146, 0.408, 0.021, 0.028),
    (-0.168, 0.408, 0.019, 0.026),
    (-0.190, 0.402, 0.015, 0.022),
    (-0.207, 0.390, 0.010, 0.016),
    (-0.215, 0.374, 0.006, 0.010),
]
BEAK_HOOK = np.array([0.0, 0.356, -0.211])
JAW = [
    (-0.144, 0.384, 0.018, 0.010),
    (-0.170, 0.382, 0.015, 0.008),
    (-0.190, 0.382, 0.010, 0.006),
]
JAW_TIP = np.array([0.0, 0.381, -0.200])
CERE_Z = -0.168
HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.042, 0.026, 0.040, 0.90)),
    (0.20, (0.052, 0.034, 0.046, 0.92)),
    (0.45, (0.058, 0.038, 0.048, 0.98)),
    (0.65, (0.053, 0.035, 0.044, 1.10)),
    (1.00, (0.027, 0.026, 0.029, 0.96)),
]


def _wrist(side):
    return base.wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


TRACED_BONES = [(b, p, tuple(_wrist(-1 if b.endswith("_l_tip") else 1)) if b.endswith("_tip") else j, L)
                for b, p, j, L in base.BONES]
BONES = [(b, p, j, L * K) for b, p, j, L in TRACED_BONES]  # blends are game metres
SHAPE = dict(WING=WING, WRIST_X=WRIST_X, WRIST_LEAD=WRIST_LEAD, HAND_X=HAND_X, FAR_WING=FAR_WING,
             FINGER_X=FINGER_X, FINGERS=FINGERS, TAIL=TAIL, tail=tail, BEAK_PATH=BEAK_PATH, BEAK_HOOK=BEAK_HOOK,
             JAW=JAW, JAW_TIP=JAW_TIP, CERE_Z=CERE_Z, HEAD=HEAD, BONES=TRACED_BONES)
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

YELLOW = rgb(236, 196, 60)
EYE = base.EYE
ACCENTS = [EYE, YELLOW, base.TALON]

COLOURS = dict(
    CROWN=rgb(184, 170, 140), HEAD_COL=rgb(200, 188, 160), CHEEK=rgb(206, 194, 166), THROAT=rgb(196, 184, 156),
    BREAST=rgb(96, 76, 56), BREAST_SHADE=rgb(84, 66, 48), STREAK=rgb(70, 54, 40), BACK=rgb(90, 70, 52),
    COVERT=rgb(104, 84, 62), COVERT_LIGHT=rgb(132, 110, 82), REMIGES=rgb(64, 50, 38), PRIMARY=rgb(52, 40, 30),
    UNDERWING=rgb(74, 58, 44), BAR=rgb(60, 46, 34), TAIL_COL=rgb(238, 236, 228), TAIL_LIGHT=rgb(226, 222, 212),
    TAIL_UNDER=rgb(232, 230, 222), THIGH=rgb(84, 66, 48), FOOT=YELLOW, CERE=YELLOW, BEAK=YELLOW,
    BEAK_TIP=rgb(214, 170, 50), LID=rgb(150, 130, 100),
)
SWAPS = dict(COLOURS, **SHAPE, SCALE=SCALE)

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

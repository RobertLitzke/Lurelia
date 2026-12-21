"""Northern lapwing: the snowy plover (snowy_plover.py) at K, as the killdeer is,
black and white at a distance: a dark green back and wings, a black crown and a
long wispy crest swept up off the back of the head, a white face with a black
line under the eye, a broad black bib from the chin over the breast, white
below, an orange-buff undertail, long pinkish legs, a short black bill. No
sheet: built from the library entry's notes and colours.

Built through `_form.swapped` (see killdeer.py); `marks` is swapped for the
plover's list plus the crest, a pair of thin wisps tagged `head`. The library
lapwing has its own rig with the plover's bones and `fly_tip` 0.3 (the plover's
0.2): FLY_TIP 0.42 keeps the plover's 0.12 nose-down margin. The entry's
negative fourth colour value (iridescence) has no counterpart here: export.py
writes only glows above 0.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
import sanderling as sand  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3, path_frames, place, poly, skin, UP  # noqa: E402

K = 1.42  # the voxel lapwing is 0.28 m bill to tail
NAME = "lapwing"
TITLE = "Northern lapwing"
GAME_CREATURE = "lapwing"
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
REFS = {}
BONES = [(b, p, j, bl * K) for b, p, j, bl in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
FLY_TIP = 0.42
FEED = {"fly_tip": FLY_TIP, "fly_head": 0.1}
JOINTS = base.JOINTS
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

BLACK = rgb(22, 22, 24)
GREEN = rgb(56, 92, 66)
GREEN_DARK = rgb(40, 66, 50)
ORANGE = rgb(200, 120, 64)
EYE = rgb(20, 14, 10)
ACCENTS = [EYE]


def black(c):
    return mix(BLACK, rgb(44, 46, 48), 0.4 * (hash3(c * 13.0) * 0.5 + 0.5))


def back(c):
    """The orange undertail under the tail's root; the green back and wing."""
    z, y = c[2], c[1]
    if z > 0.038 and y < 0.068:
        return mix(ORANGE, rgb(176, 100, 52), 0.4 * (hash3(c * 17.0) * 0.5 + 0.5))
    if -0.042 < z < -0.020 and y > 0.092:  # green over the nape, where the plover has a white collar
        return mix(GREEN, GREEN_DARK, 0.5 * (hash3(c * 19.0) * 0.5 + 0.5))
    return None


# the black bib from the chin over the breast, the line under the eye, the crown
BIB = base.blob((0.0, 0.094, -0.060), (0.036, 0.022, 0.020), mirror=False)
CHIN = base.blob((0.0, 0.092, -0.066), (0.012, 0.010, 0.016), mirror=False)
EYE_LINE = base.blob((0.019, 0.1005, -0.053), (0.006, 0.0035, 0.012))
CROWN_CAP = base.slab((0.0, 0.132, -0.050), (0.0, 1.0, -0.35), 0.0095)


def marks():
    return ORIG_MARKS() + [("crest", "head", crest, ())]


ORIG_MARKS = base.marks
# the crest's wisps: a path from the crown's back up and back, its tip turned up
CREST = [(-0.046, 0.121), (-0.030, 0.136), (-0.016, 0.146), (-0.004, 0.158)]
CREST_TIP = (0.003, 0.170)


def crest(m, level):
    for x0, lean in ((0.0024, 1.0), (-0.0024, 1.0)) if level == 0 else ((0.0, 1.0),):
        path = [np.array([x0 * (1 + k * 0.8), y, z]) for k, (z, y) in enumerate(CREST)]
        fr = path_frames(path, flip_up=False)
        n = len(path)
        rings = [place(p, u, v, poly(3, 0.0022 * (1 - 0.5 * k / n), 0.0016 * (1 - 0.5 * k / n), math.pi / 2))
                 for k, (p, (t, u, v)) in enumerate(zip(path, fr))]
        tip = np.array([x0 * 4.0, CREST_TIP[1], CREST_TIP[0]])
        skin(m, rings, lambda c, i, j: black(c), start=path[0] - fr[0][0] * 0.004, end=tip)


COLOURS = dict(
    SAND=GREEN, SAND_DARK=GREEN_DARK, CROWN=BLACK,
    WING_COV=rgb(52, 84, 62), WING_EDGE=rgb(70, 104, 78), WING_MID=rgb(40, 62, 48),
    PRIMARY=rgb(26, 26, 28), TAIL_COL=BLACK, BILL=rgb(22, 22, 22), LEGS=rgb(176, 124, 116),
    PATCH=BLACK, BAR=rgb(36, 56, 44), UNDERWING=rgb(236, 236, 230), EYE=EYE,
)
SHAPES = dict(
    HEAD_MARKS=[(CROWN_CAP, black), (CHIN, black), (EYE_LINE, black)],
    BODY_MARKS=[(BIB, black)],
    HARLEQUIN=back,
    LEG_LEN=1.75,
    BODY=sand.BODY,
    FAR_BODY=sand.FAR_BODY,
    # a short bill
    BILL_PATH=[(-0.073, 0.1025, 0.0040, 0.0035), (-0.081, 0.1002, 0.0026, 0.0023), (-0.087, 0.0985, 0.0016, 0.0014)],
    BILL_TIP=np.array([0.0, 0.0968, -0.0915]),
    # broad, round-ended wings: the chord grown and the span a little shorter
    CHORD_K=1.9,
    SPAN_K=1.05,
    FLY_TIP=FLY_TIP,
    FLOOR=0.0,
    BONES=BONES,
    SCALE=SCALE,
    marks=marks,
)


def _derived():
    """The plover's wing table and wrist, worked out at import from its SPAN_K,
    CHORD_K and FLY_TIP, at this form's values."""
    S, sk, ck = base.SHOULDER, SHAPES["SPAN_K"], SHAPES["CHORD_K"]
    wing = [(S[0] + x * sk, S[2] + lead, S[2] + lead + (trail - lead) * ck, t) for x, lead, trail, t in base.WING_PLAN]
    return dict(WING=wing, WRIST_X=wing[base.WRIST][0], WRIST_LEAD=wing[base.WRIST][1],
                HAND_X=S[0] + 0.080 * sk, BAR_X=S[0])  # no white bar on the lapwing's wing


SHAPES.update(_derived())
NAMES = {**COLOURS, **SHAPES}
# the bones that hang on the wing (the wrist) and the fold, at this form's wing and tip
BONES = swapped(base, NAMES, lambda: [(b, p, (tuple(base.wrist(-1 if b[5] == "l" else 1)) if b.endswith("_tip") else j), bl)
                                      for b, p, j, bl in BONES])
NAMES["BONES"] = BONES
WING_FOLD = swapped(base, NAMES, base.fold_angles)
NAMES["WING_FOLD"] = WING_FOLD


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

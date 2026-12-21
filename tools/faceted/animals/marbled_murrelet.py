"""Marbled murrelet in breeding plumage: the razorbill (razorbill.py) as a form,
after the library entry's notes and colours (no sheet): mottled dark brown all
over, a paler mottled brown belly, a short thin dark bill, pale legs. At the
voxel murrelet's size (0.23 m bill to tail against the razorbill's 0.41).

Built through `_form.swapped` on razorbill.py (see puffin.py). The library
murrelet is `like: razorbill` at 0.6 and takes its rig.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import razorbill as rb  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

NAME = "marbled_murrelet"
TITLE = "Marbled murrelet"
GAME_CREATURE = "marbled_murrelet"
SCALE = 0.70
HEAD_FOCUS = tuple(np.array(rb.HEAD_FOCUS) / rb.SCALE * SCALE)
FEED = rb.FEED
REFS = {}
RANGES = rb.RANGES
TAGS = rb.TAGS
JOINTS = rb.JOINTS

BROWN = rgb(86, 66, 46)
DARK = rgb(60, 46, 34)
MOTTLE_COL = rgb(122, 96, 66)
BELLY = rgb(156, 126, 92)
BELLY_DARK = rgb(120, 96, 70)
EYE = rb.EYE
ACCENTS = [EYE]


def mottle(c):
    """Dark brown flecked paler, a facet at a time."""
    h = hash3(np.floor(np.asarray(c) * 160.0) + 0.5) * 0.5 + 0.5
    if h > 0.68:
        return mix(MOTTLE_COL, BROWN, 0.3 * (hash3(c * 17.0) * 0.5 + 0.5))
    return mix(BROWN, DARK, 0.7 * (hash3(c * 13.0) * 0.5 + 0.5))


def belly(c, seed=17.0):
    h = hash3(np.floor(np.asarray(c) * 150.0) + 0.5) * 0.5 + 0.5
    return mix(BELLY, BELLY_DARK, 0.9 if h > 0.6 else 0.2 * (hash3(c * seed) * 0.5 + 0.5))


def head_colour(c, i, j):
    return mottle(c) if hash3(c * 41.0) > 0.3 else mix(DARK, BROWN, 0.3)


def upper_colour(c, j, level):
    return mottle(c)


BILL_PATH = [  # z, y, half-width, half-depth: short and thin
    (-0.116, 0.2455, 0.0060, 0.0085),
    (-0.130, 0.2445, 0.0045, 0.0065),
    (-0.142, 0.2425, 0.0032, 0.0045),
    (-0.150, 0.2405, 0.0022, 0.0030),
    (-0.156, 0.2390, 0.0015, 0.0020),
]
BILL_TIP = np.array([0.0, 0.2370, -0.161])
BILL_BANDS = [(-9.0, rgb(28, 26, 24))]

NAMES = dict(SCALE=SCALE, head_colour=head_colour, upper_colour=upper_colour, FACE_MARKS=[], BILL_PATH=BILL_PATH,
             BILL_TIP=BILL_TIP, BILL_BANDS=BILL_BANDS, LEGS=rgb(190, 150, 110), MOTTLE=mottle, white=belly,
             BACK_COL=BROWN, BACK_SHADE=DARK, BELLY_COL=BELLY, BELLY_SHADE=BELLY_DARK,
             UNDERWING=rgb(110, 88, 64))
BONES = swapped(rb, NAMES, rb.bones)
NAMES["BONES"] = BONES
WING_FOLD = rb.WING_FOLD


def build(*a, **k):
    return swapped(rb, NAMES, rb.build, *a, **k)


def build_folded(*a, **k):
    return swapped(rb, NAMES, rb.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(rb, NAMES, rb.pose_wings, *a, **k)

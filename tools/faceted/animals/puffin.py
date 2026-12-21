"""Atlantic puffin: the razorbill (razorbill.py) as a form, after the library
entry's notes and colours (no sheet): black back and collar, a pale grey-white
face under a black crown with a dark line back from the eye, a white belly, a
tall triangular bill (grey-blue base plate, a yellow ridge, the rest orange)
and orange feet. A little smaller than the razorbill, as the voxel puffin is
(0.37 m against 0.41).

Built through `_form.swapped` on razorbill.py, whose `build` reads its tables
and parts when called. The library puffin is `like: razorbill` and takes its rig.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import razorbill as rb  # noqa: E402
import snowy_plover as plover  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb, mix, hash3  # noqa: E402

NAME = "puffin"
TITLE = "Atlantic puffin"
GAME_CREATURE = "puffin"
SCALE = 1.05
HEAD_FOCUS = tuple(np.array(rb.HEAD_FOCUS) / rb.SCALE * SCALE)
FEED = rb.FEED
REFS = {}
RANGES = rb.RANGES
TAGS = rb.TAGS
JOINTS = rb.JOINTS

FACE = rgb(232, 228, 220)
FACE_SHADE = rgb(204, 202, 198)
BILL_BASE = rgb(120, 140, 150)
BILL_STRIPE = rgb(240, 190, 40)
BILL_ORANGE = rgb(232, 90, 36)
LEGS = rgb(236, 120, 40)
EYE = rb.EYE
ACCENTS = [EYE, BILL_ORANGE, BILL_STRIPE, BILL_BASE]


def head_colour(c, i, j):
    s = (c[2] - rb.HEAD_BACK[2]) / (rb.HEAD_NOSE[2] - rb.HEAD_BACK[2])
    ry = c[1] - rb.head_at(s)[1]
    if ry > 0.013 or s < 0.10 or ry < -0.021:  # the black crown, nape and collar
        return rb.black(c, 29.0)
    return mix(FACE, FACE_SHADE, 0.6 * (hash3(c * 29.0) * 0.5 + 0.5))


# the dark line back from the eye across the pale face
EYE_LINE = plover.blob((0.024, 0.2585, -0.074), (0.008, 0.0024, 0.014))
FACE_MARKS = [(EYE_LINE, lambda c: rgb(110, 110, 114))]

BILL_PATH = [  # z, y, half-width, half-depth: tall, a triangle from the side, a ring on each band's edge
    (-0.112, 0.2445, 0.0090, 0.0255),
    (-0.121, 0.2445, 0.0084, 0.0262),
    (-0.130, 0.2435, 0.0074, 0.0240),
    (-0.142, 0.2405, 0.0058, 0.0180),
    (-0.152, 0.2370, 0.0042, 0.0115),
]
BILL_TIP = np.array([0.0, 0.2300, -0.160])
BILL_BANDS = [(-0.120, BILL_BASE), (-0.131, BILL_STRIPE), (-9.0, BILL_ORANGE)]
def harlequin(c):
    """The razorbill's black and white, with the black collar across the throat."""
    if c[1] > 0.196 and c[2] < -0.035:
        return rb.black(c)
    return HARLEQUIN0(c)


HARLEQUIN0 = rb.harlequin
# chunkier than the razorbill
# A puffin is a round barrel, not the razorbill's slim egg: the rings much
# wider, deeper over the back, and a big round head on a short neck.
def plump(r):
    z, t, b, w = r
    d = t - b
    return (z, t + 0.34 * d, max(b - 0.10 * d, 0.026), w * 1.55)


PROFILE = [plump(r) for r in rb.PROFILE]
BODY = [plump(r) for r in rb.BODY]
# the wings out on the wider body's side
SHOULDER = rb.SHOULDER + np.array([0.032, 0.0, 0.0])
WING = [(SHOULDER[0] + x * rb.SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * rb.CHORD_K, t)
        for x, lead, trail, t in rb.WING_PLAN]
WRIST_X, WRIST_LEAD = WING[rb.WRIST][0], WING[rb.WRIST][1]
HAND_X = SHOULDER[0] + 0.12
HEAD_K = {0.00: 1.50, 0.22: 1.50, 0.46: 1.40, 0.70: 1.22, 0.92: 1.05}
HEAD = [(s, (w * HEAD_K[s], a * HEAD_K[s], b * HEAD_K[s], brow)) for s, (w, a, b, brow) in rb.HEAD]

NAMES = dict(SCALE=SCALE, head_colour=head_colour, FACE_MARKS=FACE_MARKS, BILL_PATH=BILL_PATH,
             BILL_TIP=BILL_TIP, BILL_BANDS=BILL_BANDS, LEGS=LEGS, PROFILE=PROFILE, BODY=BODY, HEAD=HEAD, SHOULDER=SHOULDER, WING=WING,
             WRIST_X=WRIST_X, WRIST_LEAD=WRIST_LEAD, HAND_X=HAND_X,
             harlequin=harlequin)
BONES = swapped(rb, NAMES, rb.bones)
NAMES["BONES"] = BONES
WING_FOLD = rb.WING_FOLD


def build(*a, **k):
    return swapped(rb, NAMES, rb.build, *a, **k)


def build_folded(*a, **k):
    return swapped(rb, NAMES, rb.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(rb, NAMES, rb.pose_wings, *a, **k)

"""Arctic tern: the gull (gull.py) at the entry's 0.6, pale grey and white with a
black cap, a slim straight blood-red bill, red feet, narrower wings with grey
tips, and a deep forked tail whose outer feathers run out as streamers.

Built through `_form.swapped`: the gull's part functions look their colours
and shapes up as globals, so this sets them on the gull module for one call.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import gull as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "arctic_tern"
TITLE = "Arctic tern"
GAME_CREATURE = "arctic_tern"
SCALE = base.SCALE * 0.6  # the entry's scale
HEAD_FOCUS = tuple(v * 0.6 for v in base.HEAD_FOCUS)
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

CAP = rgb(24, 22, 26)
EYE = rgb(10, 8, 8)
ACCENTS = [EYE]
CHORD = 0.82  # the wing's chord against the gull's, about its middle

COLOURS = dict(
    WHITE=rgb(238, 238, 240), WHITE_SHADE=rgb(214, 216, 222), CREAM=rgb(222, 224, 230),
    MANTLE=rgb(184, 190, 198), MANTLE_DARK=rgb(164, 170, 180), TRAIL=rgb(232, 234, 238),
    PRIMARY=rgb(118, 122, 132), MIRROR=rgb(150, 154, 164), UNDERWING=rgb(234, 234, 238),
    UNDER_TIP=rgb(150, 154, 162), CAP=CAP, BILL=rgb(200, 40, 34), BILL_DARK=rgb(172, 30, 28),
    GONYS=None, LEGS=rgb(200, 44, 38), LID=CAP, EYE=EYE, ACCENTS=ACCENTS, HOOK=0.0,
)


def tail_end(p, w):
    """A deep fork: the outer feathers run out as streamers."""
    return 0.018 + 0.22 * (abs(p[0]) / w) ** 3


def narrow(rows):
    out = []
    for x, lead, trail, t in rows:
        mid = (lead + trail) / 2
        out.append((x, mid + (lead - mid) * CHORD, mid + (trail - mid) * CHORD, t))
    return out


SHAPES = dict(
    tail_end=tail_end,
    TAIL=[(z, y, w * 0.75, h) for z, y, w, h in base.TAIL],
    BILL_PATH=[(z, y, w * 0.62, d * 0.70) for z, y, w, d in base.BILL_PATH],
    BILL_TIP=base.BILL_TIP + (base.UP * 0.006),
    WING=narrow(base.WING),
    WRIST_LEAD=narrow(base.WING)[5][1],
    SCALE=SCALE,
)
NAMES = {**COLOURS, **SHAPES}


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)

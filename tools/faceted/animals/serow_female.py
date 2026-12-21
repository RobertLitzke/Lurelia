"""Serow (female), traced from refs/serow_female_sheet.jpg (the user's four-view sheet).

The serow's female form (library serow_female, `like` serow at 0.95). Her
sheet is drawn at the male's pixel scale and place, and her side outline
matches his to a few pixels everywhere but the neck (IoU 0.92 between the two
masks), so she is traced at his 1.5 m and nose position and takes his body,
legs, head, horns, ears, eyes and rig. What differs: she is sleeker, with no
dark mane (her crest is the coat's colour and lies 1-2 cm lower), a throat
ruff 2 cm slimmer and less shaggy, the back a centimetre lower behind the
withers, a slimmer tail, and horns a little thinner (her library notes).

Her side panel needs the male's two-part mask with the floor cut at row 485
(refs/serow_female_side_mask.png); the top mask is the clean upper
half mirrored, as his.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import serow as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "serow_female"
TITLE = "Serow (female)"
GAME_CREATURE = "serow_female"
SCALE = base.SCALE * 0.95  # the male's SCALE times the library form's `scale`
HEAD_FOCUS = tuple(v * 0.95 for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(base.REFS["side"], image="refs/serow_female_sheet.jpg",
                 mask="refs/serow_female_side_mask.png"),
    "top": dict(base.REFS["top"], image="refs/serow_female_sheet.jpg",
                mask="refs/serow_female_top_mask.png"),
}

EYE_S = base.EYE_S
EYE_UP = base.EYE_UP
HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = base.HEAD_NOSE
head_at = base.head_at

COLOURS = dict(  # her side panel: the coat a shade warmer, no dark mane, a greyer ruff
    COAT=rgb(116, 106, 100),
    COAT_TOP=rgb(122, 111, 104),
    MANE=rgb(98, 88, 82),
    FACE=rgb(118, 106, 98),
    RUFF=rgb(176, 162, 140),
)
ACCENTS = base.ACCENTS

NECK = [  # his slices, the crest 1-2 cm lower and the throat 2 cm higher
    (-0.38, 0.96, 0.47, 0.165),
    (-0.47, 0.99, 0.51, 0.15),
    (-0.54, 1.015, 0.55, 0.138),
    (-0.60, 1.04, 0.60, 0.122),
    (-0.655, 1.05, 0.665, 0.105),
]


def body_rows(k):
    """His rings, the back a centimetre lower behind the withers and the belly a little higher, widths times k."""
    return [(z, t - (0.01 if -0.45 < z < 0.2 else 0.0), b + (0.008 if -0.2 < z < 0.25 else 0.0), w * k, kk)
            for z, t, b, w, kk in base.BODY]


def legs_in(rows, k):
    """Legs set in and slimmed with a narrower body, so the shoulder and haunch masses stay inside it."""
    return [(x * k, z, y, w * (k if y > 0.45 else 1.0), f, bk) for x, z, y, w, f, bk in rows]


WIDE = 0.9  # her top panel is 8-10% narrower than his
BODY = body_rows(WIDE)
FORE = legs_in(base.FORE, 0.95)
HIND = legs_in(base.HIND, 0.95)
TAIL_W = tuple(w * 0.8 for w in base.TAIL_W)
HORN_PATH = [(x, y, z, r * 0.85) for x, y, z, r in base.HORN_PATH]

BONES = [(b, p, j, L * SCALE / base.SCALE) for b, p, j, L in base.BONES]  # blends are game metres
FEED = dict(base.FEED)

SWAP = dict(NECK=NECK, BODY=BODY, FORE=FORE, HIND=HIND, TAIL_W=TAIL_W, HORN_PATH=HORN_PATH, SHAG=0.45, MANE_K=0.3, MANE_BAND=0.5, BONES=BONES, **COLOURS)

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

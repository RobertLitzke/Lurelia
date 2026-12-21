"""Barn owl: the great horned owl (great_horned_owl.py) recoloured, with no
ear tufts and a heart-shaped face.

library/creatures/barn_owl.json is `like: great_horned_owl` at scale 0.65 and
recolours the parent's materials: white below, golden-buff above, a white
face with a thin buff-brown rim and dark eyes, its breast unbarred (`mottle`
is `body`). The colours are read from that file, so the two stay in step. The
face takes a little more than colour: HEART brings the crown's V down to the
bill and draws its edge in the rim colour, so the white disc reads as a heart.
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import great_horned_owl as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import rgb  # noqa: E402

NAME = "barn_owl"
TITLE = "Barn owl"
GAME_CREATURE = "barn_owl"
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ENTRY = json.load(open(os.path.join(ROOT, "library", "creatures", f"{GAME_CREATURE}.json")))
SCALE = base.SCALE * ENTRY["scale"]
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * ENTRY["scale"])
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD

# the library entry's material names -> the base module's colour names
NAMES = dict(body="BODY", head="HEAD", wing="WING", tail="TAIL", legs="LEGS", talons="TALONS", disc="DISC",
             ring="RING", eye="EYE", pupil="PUPIL", tufts="TUFTS", bib="BIB", mottle="MOTTLE", bars="BARS",
             beak="BEAK")
COLOURS = {NAMES[k]: rgb(*v) for k, v in ENTRY["colors"].items() if k in NAMES}
# The entry's near-white `bars`, and the white body mixed into the flight
# feathers (FEATHER_BODY), made the upper wing read pale grey. A barn owl's
# flight feathers are golden, barred with soft grey.
COLOURS["BARS"] = rgb(168, 156, 140)
SWAPS = dict(COLOURS, SCALE=SCALE, TUFTED=False, HEART=True, FEATHER_BODY=0.0)
_c = dict(vars(base), **COLOURS)
# the rim is not an accent here: it is within a shade of the wing's buff
ACCENTS = [_c["EYE"], _c["PUPIL"], _c["TALONS"], _c["BEAK"]]


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    return swapped(base, SWAPS, base.build, level, head_turn, rest, wings)


def build_folded(level=0):
    return swapped(base, SWAPS, base.build_folded, level)


def pose_wings(V, how):
    return base.pose_wings(V, how)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

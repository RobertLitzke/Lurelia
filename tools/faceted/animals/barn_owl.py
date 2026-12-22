"""Barn owl: the great horned owl (great_horned_owl.py) recoloured, with no
ear tufts and a heart-shaped face.

library/creatures/barn_owl.json is `like: great_horned_owl` at scale 0.65 and
recolours the parent's materials: white below, golden-buff above, a white
face with a thin buff-brown rim and dark eyes, its breast unbarred (`mottle`
is `body`). The colours are read from that file, so the two stay in step. The
face is its own table (FACE) on the horned owl's mesh: the disc's edges meet
the midline along a sharp ridge, and dip to a cleft at the crown, so the two
dishes make one white heart with the rim drawn all the way round it.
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
COLOURS["RING"] = rgb(168, 122, 80)  # the rim, a shade under the crown so it draws the heart
COLOURS["MOTTLE"] = rgb(122, 98, 76)  # a few dark specks on the white
COLOURS["LEGS"] = rgb(236, 224, 200)
COLOURS["BEAK"] = rgb(222, 192, 160)
FACE = dict(
    eye=(0.044, 0.513, -0.163), look=(0.32, 0.0, -1.0),
    lid=0.0205, iris=0.0180, pupil=0.0120, lid_top=(0.0165, 0.30), dish=0.010,
    edge=[(0.006, 0.505, -0.196), (0.009, 0.532, -0.194), (0.030, 0.564, -0.176), (0.060, 0.577, -0.148),
          (0.087, 0.564, -0.121), (0.103, 0.538, -0.105), (0.107, 0.508, -0.101), (0.099, 0.479, -0.108),
          (0.080, 0.455, -0.128), (0.052, 0.436, -0.158), (0.021, 0.427, -0.184), (0.006, 0.466, -0.197)],
    band=[None, (0.007, 0.549, -0.196), (0.030, 0.578, -0.174), (0.063, 0.589, -0.144), (0.095, 0.573, -0.114),
          (0.113, 0.542, -0.097), (0.117, 0.507, -0.093), (0.109, 0.473, -0.100), (0.087, 0.446, -0.121),
          (0.056, 0.425, -0.152), (0.021, 0.415, -0.180), None],
    mid=[(0.413, -0.190), (0.462, -0.203), (0.508, -0.208), (0.537, -0.200), (0.558, -0.193), (0.592, -0.160)],
)
# the breast starts lower and further back than the horned owl's, clear of the heart's point
BODY_ROWS = [(-0.066, 0.470, 0.074, 0.056, 0.080), (-0.069, 0.420, 0.128, 0.100, 0.114),
             (-0.068, 0.378, 0.164, 0.124, 0.130)] + base.BODY_ROWS[3:]
BEAK_PATH = [(-0.200, 0.492, 0.003, 0.006), (-0.205, 0.476, 0.0075, 0.011), (-0.208, 0.458, 0.0080, 0.012),
             (-0.207, 0.443, 0.0050, 0.008)]
BEAK_HOOK = np.array([0.0, 0.427, -0.207])
SWAPS = dict(COLOURS, SCALE=SCALE, TUFTED=False, FEATHER_BODY=0.0, MARKS="specks", FACE=FACE, BEAK_PATH=BEAK_PATH,
             BEAK_HOOK=BEAK_HOOK, BODY_ROWS=BODY_ROWS, BROW=COLOURS["RING"], WHISKER=COLOURS["DISC"], BRIDGE=COLOURS["DISC"],
             CHIN=COLOURS["RING"], LID=rgb(96, 66, 48))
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

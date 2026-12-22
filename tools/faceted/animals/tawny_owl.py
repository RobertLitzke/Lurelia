"""Tawny owl: the great horned owl (great_horned_owl.py) recoloured, with no
ear tufts.

library/creatures/tawny_owl.json is `like: great_horned_owl` at scale 0.7 and
recolours the parent's materials: rufous-brown, a pale-brown face with a
darker rim, dark eyes, and its front streaked with `mottle`. The colours are
read from that file, so the two stay in step. The face is its own table (FACE):
rounder, fuller discs, big dark eyes, and pale lines crossing at the bill.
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

NAME = "tawny_owl"
TITLE = "Tawny owl"
GAME_CREATURE = "tawny_owl"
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
COLOURS["MOTTLE"] = rgb(84, 52, 32)   # the breast's streaks
COLOURS["BEAK"] = rgb(204, 182, 122)  # straw-coloured
COLOURS["TUFTS"] = rgb(84, 54, 34)    # flecks the crown
BEAK_PATH = [(-0.198, 0.510, 0.004, 0.007), (-0.205, 0.492, 0.0095, 0.011), (-0.210, 0.470, 0.0105, 0.013),
             (-0.211, 0.452, 0.0070, 0.009)]
BEAK_HOOK = np.array([0.0, 0.432, -0.210])
PALE = rgb(236, 220, 192)             # the X: brows above, whiskers below
FACE = dict(
    eye=(0.051, 0.508, -0.161), look=(0.38, 0.0, -1.0),
    lid=0.0290, iris=0.0255, pupil=0.0165, lid_top=(0.0250, 0.12), dish=0.009,
    edge=[(0.010, 0.510, -0.197), (0.023, 0.537, -0.188), (0.044, 0.555, -0.170), (0.069, 0.563, -0.145),
          (0.092, 0.555, -0.117), (0.107, 0.534, -0.100), (0.112, 0.506, -0.094), (0.107, 0.478, -0.099),
          (0.091, 0.457, -0.116), (0.066, 0.446, -0.143), (0.037, 0.451, -0.171), (0.012, 0.474, -0.195)],
    band=[None, (0.010, 0.549, -0.199), (0.036, 0.572, -0.177), (0.069, 0.576, -0.144), (0.099, 0.566, -0.111),
          (0.117, 0.539, -0.092), (0.123, 0.505, -0.086), (0.117, 0.472, -0.091), (0.100, 0.446, -0.109),
          (0.070, 0.433, -0.136), (0.036, 0.432, -0.166), None],
    mid=[(0.424, -0.186), (0.470, -0.202), (0.510, -0.208), (0.538, -0.205), (0.566, -0.194), (0.592, -0.166)],
)
SKULL = [(-0.110, 0.131, 0.098, 0.084), (-0.063, 0.136, 0.098, 0.090), (-0.017, 0.125, 0.074, 0.092),
         (0.010, 0.096, 0.042, 0.084)]
SWAPS = dict(COLOURS, SCALE=SCALE, TUFTED=False, MARKS="streaks", FACE=FACE, SKULL=SKULL, BEAK_PATH=BEAK_PATH, BEAK_HOOK=BEAK_HOOK, BROW=PALE,  WHISKER=PALE,
             CHIN=COLOURS["RING"], LID=rgb(58, 38, 28))
_c = dict(vars(base), **COLOURS)
ACCENTS = [_c["EYE"], _c["PUPIL"], _c["TALONS"], _c["RING"], _c["BEAK"], _c["GLINT"]]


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

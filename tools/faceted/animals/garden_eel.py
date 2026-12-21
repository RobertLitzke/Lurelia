"""Garden eel, no sheet: built over library/creatures/garden_eel.json's voxel model, which it
matches in size and place (the tables are in that model's voxels, 0.015 m, grid 32^3,
pivot (16, 0, 16)): a thin eel standing straight up out of the sand, its head at the top
bent a little forward (-z). The voxel eel stands about a voxel off the midline; this one
stands on it.

The entry had no rig; it gets the jellies' one-bone rig (`plan` fish, a root bone alone),
so nothing poses it and every part is `body:rigid`, as before.

About 170 triangles against the voxel bake's 134 (the eels may have twice the bug rule's half): one skin of
six-point rings up from the sand, a ring on each spot band's edges so the bands are rows of faces, to a blunt head with a short snout, the spot bands where
the voxel model has them, and two small dark eyes.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _tube  # noqa: E402

NAME = "garden_eel"
TITLE = "Garden eel"
GAME_CREATURE = "garden_eel"
VOX = 0.015
SCALE = 1.0
REFS = {}

# library garden_eel.json
EEL = rgb(222, 212, 182)
SPOT = rgb(60, 52, 44)
DARK = rgb(36, 28, 24)
EYE = rgb(12, 10, 10)
ACCENTS = [EYE]

# path up the body (y, z) and its half-width there, voxels
PATH = [(0.0, 16.8, 1.9), (2.5, 16.82, 1.85), (5.0, 16.85, 1.8), (8.0, 16.9, 1.75),
        (10.5, 16.88, 1.7), (13.0, 16.85, 1.65), (16.0, 16.8, 1.6), (18.5, 16.75, 1.55),
        (21.0, 16.7, 1.5), (24.0, 16.6, 1.45), (25.5, 16.55, 1.45), (27.0, 16.45, 1.45),
        (29.2, 16.1, 1.75), (30.6, 15.1, 1.8)]
SNOUT = (0.0, 29.7, 13.2)
SHAPE = [(0.0, 1.0), (0.87, 0.5), (0.87, -0.5), (0.0, -1.0), (-0.87, -0.5), (-0.87, 0.5)]
BANDS = [(5.0, 8.0), (13.0, 16.0), (21.0, 24.0), (27.0, 29.2)]   # each between two rings
EYES = (1.6, 30.4, 15.0, 1.4)


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def body(m, level):
    pts = [(0.0, y, z) for y, z, _ in PATH]
    rings = [vox(r) for r in _tube.rings_along(pts, [(w, w) for _, _, w in PATH], SHAPE)]

    def colour(c, i, j):
        y = c[1] / VOX
        if y > 29.0 and c[2] / VOX + 16.0 < 14.4:
            return DARK        # the snout's tip
        return SPOT if any(lo <= y <= hi for lo, hi in BANDS) else EEL
    skin(m, rings, colour, start="flat", end=vox(SNOUT))


def eyes(m, level):
    x, y, z, r = EYES
    for side in (1, -1):
        V, T = _tube.pyramid((side * (x - 0.6), y, z), r, (side * (x + 0.75), y + 0.1, z - 0.4))
        m.add(vox(V), T, [EYE] * 4)


BONES = [("body", None, tuple(vox((0.0, 16.0, 16.5))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, 30.0, 15.0)))

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    for name, fn in (("body", body), ("eyes", eyes)):
        a = m.nv
        m.tag = "body:rigid"
        fn(m, level)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    V, T, C = build(0)
    print(f"{len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

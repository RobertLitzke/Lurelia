"""Firefly, no sheet: built from library/creatures/firefly.json's voxel model, which
it matches in size and place (the tables are in that model's voxels, 0.03 m, grid
32^3, pivot (16, 0, 16); the voxel firefly is drawn 16 voxels up its grid, about
0.48 m over its position, and so is this one).

24 triangles, the voxel bake's count: a small dark body of four-point rings (a
point for the head, two rings, a point at the tail) whose tail cap is the
glowing lamp, and two wing-case slivers on the back, each a flat tetrahedron.
The far level is the body alone (16 triangles): tidy.py cuts any far part over
0.75 of its near part by edge collapse, which flattened the wing cases to a
face each, so they are left out there instead.

Like the bee (bee.py), library firefly.json has a one-bone rig added for the
mesh. The firefly flies on the `flutter` circle (spawn.rs `put_circle`), and
birds.rs gives a flyer flight motors only when its rig's plan is bird or ray or
its bones spread, so the rig's plan `fish` leaves it unanimated, as before.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
from bee import ring  # noqa: E402
from _form import nearest_glow  # noqa: E402

NAME = "firefly"
TITLE = "Firefly"
GAME_CREATURE = "firefly"
VOX = 0.03
SCALE = 1.0
REFS = {}

# ------------------------------------------------------------------ colours
# library firefly.json: mothbody (36,28,24), wingcase (74,58,40), lamp
# (255,168,56) glowing 3.2
BODY_COL = rgb(36, 28, 24)
WINGCASE = rgb(74, 58, 40)
LAMP = rgb(255, 168, 56)
ACCENTS = [LAMP]
glow = nearest_glow(dict(BODY=BODY_COL, CASE=WINGCASE, LAMP=LAMP), {"LAMP": 3.2})

# ------------------------------------------------------------------ body
# (z, centre y, half-width, half-height) per ring, voxels. The voxel body runs
# z 11.6 to 16.4, the lamp 16.4 to 20.4.
HEAD = (0.0, 15.95, 11.0)
RINGS = [(13.6, 16.05, 1.25, 0.95), (16.6, 15.95, 1.4, 1.05)]
TAIL = (0.0, 15.8, 20.3)

# ------------------------------------------------------------------ wing cases
# The right one's corners: front, back, outer edge, and the top of its ridge.
CASE = [(0.35, 16.9, 12.5), (0.95, 16.8, 18.3), (1.75, 16.35, 15.4), (0.85, 17.2, 15.2)]


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def body(m, level):
    rings = [vox(ring(z, cy, rx, ry, 4)) for z, cy, rx, ry in RINGS]
    last = len(rings) - 1
    skin(m, rings, lambda c, i, j: LAMP if i == last else BODY_COL, start=vox(HEAD), end=vox(TAIL))


def wing_cases(m, level):
    for side in (1, -1):
        V = np.array([vox((side * x, y, z)) for x, y, z in CASE])
        T = [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)]
        m.add(V, T, [WINGCASE] * 4)


BONES = [("body", None, tuple(vox((0.0, 16.0, 15.5))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, 16.0, 13.0)))

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The firefly; the far level without its wing cases."""
    m = Model()
    for name, fn in (("body", body), ("wing_cases", wing_cases))[:2 if level == 0 else 1]:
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

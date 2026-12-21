"""Marsh light (a will-o'-the-wisp), no sheet: built over library/creatures/marsh_light.json's
voxel model, a glowing ball 16 voxels (0.48 m) up its 32^3 grid of 0.03 m voxels, which
it matches in size and place.

32 triangles, about the voxel bake's 30: a faceted core (an icosahedron, 20 faces) in the
entry's glowing `wisp` colour, and four thin halo points in its `halo` colour standing out
of it in a tetrahedron's directions, so it reads as a glint of light rather than a ball.
Each point is a three-sided pyramid whose base is buried in the core. The entry's `corpse`
coat recolours the whole creature, mesh included (variety.rs `Morph::wear`), so the yellow
corpse candle needs no mesh of its own.

The entry had no rig; it gets the jellies' one-bone rig (`plan` fish, a root bone alone),
which leaves its drifting as it was, and every part is `body:rigid`.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
from _form import nearest_glow  # noqa: E402

NAME = "marsh_light"
TITLE = "Marsh light"
GAME_CREATURE = "marsh_light"
SCALE = 1.0
REFS = {}

# library marsh_light.json: wisp (220,236,255) glowing 3.0, halo (150,190,235) glowing 1.4
WISP = rgb(220, 236, 255)
HALO = rgb(150, 190, 235)
ACCENTS = [WISP]   # export.py needs some colour outside the accents to cluster
glow = nearest_glow(dict(WISP=WISP, HALO=HALO), {"WISP": 3.0, "HALO": 1.4})

CENTRE = np.array([0.0, 0.48, 0.0])
CORE_R = 0.08
POINT_R = 0.13           # past the voxel halo (0.102), as a glint
POINT_BASE = 0.028       # the pyramid's base half-width, inside the core


def icosahedron(r):
    p = (1 + 5 ** 0.5) / 2
    V = np.array([(-1, p, 0), (1, p, 0), (-1, -p, 0), (1, -p, 0), (0, -1, p), (0, 1, p),
                  (0, -1, -p), (0, 1, -p), (p, 0, -1), (p, 0, 1), (-p, 0, -1), (-p, 0, 1)], float)
    V *= r / np.linalg.norm(V[0])
    T = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4),
         (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8),
         (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    return V, T


def core(m, level):
    V, T = icosahedron(CORE_R)
    m.add(V + CENTRE, T, [WISP] * len(T))


def points(m, level):
    # tetrahedron directions, turned so one points up and none straight at the ground
    dirs = np.array([(0, 1, 0), (0.943, -0.333, 0), (-0.471, -0.333, 0.816), (-0.471, -0.333, -0.816)])
    for d in dirs:
        d = d / np.linalg.norm(d)
        u = np.cross(d, [0.3, 0.2, 1.0])
        u /= np.linalg.norm(u)
        v = np.cross(d, u)
        base = CENTRE + 0.5 * CORE_R * d
        V = [base + POINT_BASE * (np.cos(t) * u + np.sin(t) * v) for t in (0.0, 2.0944, 4.1888)]
        V.append(CENTRE + POINT_R * d)
        m.add(np.array(V), [(0, 2, 1), (0, 1, 3), (1, 2, 3), (2, 0, 3)], [HALO] * 4)


BONES = [("body", None, tuple(CENTRE), 0.0)]
HEAD_FOCUS = tuple(CENTRE)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    for name, fn in (("core", core), ("points", points)):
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

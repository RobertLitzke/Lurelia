"""Banana slug, no sheet: built over library/creatures/banana_slug.json's voxel model,
which it matches in size and place (the tables are in that model's voxels, 0.0085 m,
grid 32^3, pivot (16, 0, 16)).

The entry has its own serpent rig (head, n1, b1..b8, tail in one chain, joints every
2 voxels along z at y 1.8), so like the giant millipede (giant_millipede.py) the body
is one skin tagged with the whole chain, a ring midway between each pair of joints and
one past the tail joint, so no ring gap holds two joints. snake.rs lays each bone along
the head's path, and the mesh bends with it.

About half the voxel bake's 256 triangles, as for the bugs: five-point rings (a round
back over a flat sole), the mantle a hump over b2..b3, the upper tentacles with dark
eye tips and two short lower ones. Butter yellow with a few dark blotches where the
voxel model has them, the sole pale.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "banana_slug"
TITLE = "Banana slug"
GAME_CREATURE = "banana_slug"
VOX = 0.0085
PIVOT_Z = 16.0
SCALE = 1.0
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: skin (204,180,62), dark (72,60,30), pale (196,178,110), eye (20,16,12).
SKIN = rgb(204, 180, 62)
SKIN_LIGHT = rgb(214, 192, 76)    # the mantle, a little glossier
DARK = rgb(72, 60, 30)
PALE = rgb(196, 178, 110)
EYE = rgb(20, 16, 12)
ACCENTS = [EYE, DARK]

# ------------------------------------------------------------------ rig
RIG = ["head", "n1", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "tail"]
JOINT_Z = [3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 17.0, 19.0, 21.0, 23.0]
JOINT_Y = 1.8
BLEND = 0.008

# ------------------------------------------------------------------ body
# (z, top, half-width), voxels: midway between joints, then one past the tail joint.
SOLE = 0.45
ROWS = [
    (4.0, 4.9, 2.4),
    (6.0, 5.9, 2.8),
    (8.0, 7.5, 3.05),    # the mantle rises
    (10.0, 8.3, 3.2),
    (12.0, 7.4, 3.1),    # and falls
    (14.0, 5.9, 2.95),
    (16.0, 5.5, 2.8),
    (18.0, 5.1, 2.65),
    (20.0, 4.8, 2.45),
    (22.0, 4.4, 2.2),
    (25.2, 3.3, 1.5),
]
NOSE = (0.0, 2.2, 0.7)
TAIL_TIP = (0.0, 1.4, 29.6)
MANTLE = (7.0, 13.0)

# Blotches (centre x, y, z, radius), voxels about the midline, from the voxel recolours.
BLOTCHES = [(-1.5, 7.0, 9.5, 1.9), (2.5, 6.0, 13.5, 1.8), (-0.5, 5.5, 17.5, 1.6),
            (1.5, 4.5, 21.5, 1.5), (-1.5, 4.0, 24.5, 1.3)]

# Tentacles: (base, middle, tip) per right-side tentacle, voxels; the left mirrors.
UPPER = [(1.0, 3.6, 3.2), (2.4, 6.4, 1.7), (2.95, 8.3, 1.1)]
LOWER = [(1.3, 1.9, 2.0), (2.0, 1.2, 0.8)]


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, PIVOT_Z])) * VOX


def section(z, top, w):
    h = top - SOLE
    pts = [(0.0, top, z), (w * 0.86, SOLE + 0.64 * h, z), (w, SOLE + 0.08 * h, z),
           (-w, SOLE + 0.08 * h, z), (-w * 0.86, SOLE + 0.64 * h, z)]
    return vox(pts)


def body(m, level):
    rings = [section(*r) for r in ROWS]
    sole_y = (SOLE + 0.6) * VOX

    def colour(c, i, j):
        if c[1] < sole_y:
            return PALE
        cv = c / VOX + np.array([0.0, 0.0, PIVOT_Z])
        for bx, by, bz, r in BLOTCHES:
            if (cv[0] - bx) ** 2 + ((cv[1] - by) * 0.8) ** 2 + (cv[2] - bz) ** 2 < r * r:
                return DARK
        if MANTLE[0] <= cv[2] <= MANTLE[1]:
            return SKIN_LIGHT
        return SKIN
    skin(m, rings, colour, start=vox(NOSE), end=vox(TAIL_TIP))


def tri_ring(c, r, axis):
    """Three points round `c` square to `axis`, one on top."""
    axis = np.asarray(axis, float)
    axis /= np.linalg.norm(axis)
    up = np.array([0.0, 1.0, 0.0])
    u = np.cross(up, axis)
    if np.linalg.norm(u) < 1e-6:
        u = np.array([1.0, 0.0, 0.0])
    u /= np.linalg.norm(u)
    v = np.cross(axis, u)
    return [np.asarray(c, float) + r * (np.cos(a) * v + np.sin(a) * u)
            for a in (0.0, 2.0944, 4.1888)]


def tentacles(m, level):
    for side in (1, -1):
        b, mid, tip = [np.array((side * x, y, z)) for x, y, z in UPPER]
        rings = [vox(tri_ring(b, 1.0, mid - b)), vox(tri_ring(mid, 0.75, tip - mid))]
        skin(m, rings, lambda c, i, j: EYE if i >= 1 else SKIN, end=vox(tip + (tip - mid) * 0.25))
        if level == 0:
            b, tip = [np.array((side * x, y, z)) for x, y, z in LOWER]
            skin(m, [vox(tri_ring(b, 0.85, tip - b))], lambda c, i, j: SKIN, end=vox(tip))


BONES = [(b, RIG[k - 1] if k else None, tuple(vox((0.0, JOINT_Y, JOINT_Z[k]))), BLEND if k else 0.0)
         for k, b in enumerate(RIG)]
HEAD_FOCUS = tuple(vox((0.0, 3.0, 3.0)))
CARRY = []

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The slug stretched straight, as the rig's rest pose lays it."""
    m = Model()
    for name, fn, tag in (("body", body, "+".join(RIG)), ("tentacles", tentacles, "head:rigid")):
        a = m.nv
        m.tag = tag
        fn(m, level)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

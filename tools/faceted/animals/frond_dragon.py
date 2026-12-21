"""Frond dragon (a leafy sea dragon), no sheet: built over library/creatures/frond_dragon.json's
voxel model, which it matches in size and place (the tables are in that model's voxels,
0.02 m, grid 32^3, pivot (16, 0, 16), x given about the midline).

The entry had no rig, and the game draws a mesh only for a rigged creature, so it gets the
jellies' one-bone rig (`plan` fish, a root bone alone): it swims in schools as before and
nothing poses it, so every part is `body:rigid`.

About half the voxel bake's 734 triangles, as for the bugs. The body is one skin of
five-sided rings (a sea dragon's bony plates) along a path from the tube snout through the
head, the deep chest and the tail curling up at the end, ochre with pale bands, olive
toward the tail and a gold belly. Each frond is a closed tetrahedron stalk sunk in the body
and a flat lobed leaf (a lens of 12 triangles) whose tip faces take the pale tip colour,
placed where the voxel model has them (head, back, sides and belly; the voxel's sides are
not mirrored and neither are these), plus one on the belly and one under the tail, where
the entry's notes put fronds and its voxels have none.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import kit  # noqa: E402
from kit import *  # noqa: E402,F401,F403

NAME = "frond_dragon"
TITLE = "Frond dragon"
GAME_CREATURE = "frond_dragon"
VOX = 0.02
SCALE = 1.0
REFS = {}

# ------------------------------------------------------------------ colours
# library frond_dragon.json
BODY = rgb(170, 150, 60)
GOLD = rgb(214, 170, 56)
OLIVE = rgb(110, 118, 48)
SNOUT = rgb(186, 156, 70)
LEAF = rgb(150, 160, 56)
LEAF2 = rgb(104, 126, 50)
AMBER = rgb(224, 146, 40)
EYE = rgb(30, 24, 20)
PALE = rgb(198, 176, 90)
LEAF_TIP = rgb(196, 200, 92)
AMBER_TIP = rgb(240, 190, 80)
ACCENTS = [EYE, AMBER, AMBER_TIP, LEAF_TIP]

# ------------------------------------------------------------------ body
# Path centre (y, z), half-width, half-height, voxels, snout first.
NOSE = (15.6, 0.4)
RINGS = [
    (15.6, 1.2, 1.35, 1.25),    # the snout's flared tip
    (15.95, 4.4, 0.95, 1.0),
    (16.15, 6.8, 1.35, 1.4),
    (16.5, 8.5, 2.4, 2.6),      # head
    (16.0, 10.2, 2.0, 2.3),     # neck
    (14.4, 12.0, 2.8, 4.2),     # chest
    (13.9, 15.0, 2.75, 4.0),
    (14.0, 18.5, 2.4, 3.3),
    (13.9, 21.5, 2.1, 2.7),
    (13.6, 24.0, 1.9, 2.1),
    (13.6, 26.2, 1.5, 1.6),
    (14.3, 28.6, 1.25, 1.3),
    (16.6, 30.5, 1.1, 1.1),     # the tail curls up
    (19.3, 29.4, 0.95, 0.95),
]
TAIL_TIP = (20.9, 26.4)
BANDS = [(11.0, 13.0), (15.0, 17.0), (19.0, 21.0), (23.0, 25.0), (27.0, 28.2)]

# ------------------------------------------------------------------ fronds
# (stalk base, leaf base, tip, width, colour, tip colour), voxels, x about the midline.
# Each leaf lies in the plane of its length and the z axis.
FRONDS = [
    ((0, 18.0, 7.5), (0.4, 20.0, 7.0), (0.8, 24.3, 7.6), 1.4, LEAF, LEAF_TIP),       # crown
    ((0, 17.3, 12.5), (0.3, 19.4, 12.9), (0.8, 24.3, 13.9), 1.5, LEAF, LEAF_TIP),    # back
    ((0, 17.2, 17.5), (0.3, 19.4, 17.9), (0.8, 24.3, 18.9), 1.5, AMBER, AMBER_TIP),
    ((0, 16.6, 22.0), (0.3, 19.0, 22.4), (0.8, 23.8, 23.4), 1.4, LEAF2, LEAF_TIP),
    ((2.0, 17.0, 10.0), (3.8, 18.0, 10.6), (9.0, 19.2, 12.0), 1.6, AMBER, AMBER_TIP),  # cheeks
    ((-2.0, 17.0, 10.0), (-3.8, 18.0, 10.6), (-9.0, 19.2, 12.0), 1.6, AMBER, AMBER_TIP),
    ((2.0, 11.2, 10.8), (3.6, 9.2, 12.0), (8.8, 6.7, 15.3), 2.6, LEAF2, LEAF_TIP),    # sides
    ((2.0, 11.4, 18.8), (3.6, 9.4, 20.0), (8.8, 6.9, 23.3), 2.6, LEAF2, LEAF_TIP),
    ((-2.2, 11.0, 14.8), (-3.6, 9.0, 16.0), (-8.8, 6.5, 19.3), 2.6, AMBER, AMBER_TIP),
    ((0, 11.0, 16.5), (0.0, 8.8, 17.0), (0.3, 4.8, 18.2), 1.4, LEAF, LEAF_TIP),      # belly
    ((0, 12.4, 25.8), (0.0, 10.8, 26.6), (0.3, 7.4, 28.2), 1.2, LEAF2, LEAF_TIP),    # under the tail
]
CREST = ((0, 18.2, 8.0), (0, 20.6, 10.2), 1.5)    # the small olive crest on the head
THICK = 0.25

EYES = (1.9, 17.0, 8.2, 1.45)


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def body(m, level):
    rows = RINGS
    pts = [np.array((0.0, y, z)) for y, z, _, _ in rows]
    rings = []
    for k, (y, z, w, h) in enumerate(rows):
        a = pts[max(k - 1, 0)]
        b = pts[min(k + 1, len(pts) - 1)]
        t = (b - a) / np.linalg.norm(b - a)
        n = np.array([0.0, t[2], -t[1]])
        X = np.array([1.0, 0.0, 0.0])
        c = pts[k]
        ring = [c + h * n, c + w * X + 0.25 * h * n, c + 0.62 * w * X - 0.85 * h * n,
                c - 0.62 * w * X - 0.85 * h * n, c - w * X + 0.25 * h * n]
        rings.append(vox(ring))

    def colour(cen, i, j):
        y, z = cen[1] / VOX, cen[2] / VOX + 16.0
        if z < 2.0:
            return OLIVE
        if z < 7.6:
            return SNOUT
        if y > 18.5:   # the tail's curl over the back
            return OLIVE
        for lo, hi in BANDS:
            if lo <= z <= hi:
                return PALE
        if y < 12.0 and 12.0 < z < 25.0:
            return GOLD
        return OLIVE if z > 19.0 else BODY
    fit, kit.RING_FIT = kit.RING_FIT, False   # the rings tip round the curl; keep them as made
    try:
        skin(m, rings, colour, start=vox((0.0,) + NOSE), end=vox((0.0,) + TAIL_TIP))
    finally:
        kit.RING_FIT = fit


def leaf(m, base, tip, width, col, tip_col):
    """A flat lobed leaf from `base` to `tip`, lying in the plane of its length and z."""
    base, tip = np.asarray(base, float), np.asarray(tip, float)
    d = tip - base
    L = np.linalg.norm(d)
    d /= L
    wd = np.array([0.0, 0.0, 1.0]) - d[2] * d
    if np.linalg.norm(wd) < 0.3:
        wd = np.array([1.0, 0.0, 0.0]) - d[0] * d
    wd /= np.linalg.norm(wd)
    nrm = np.cross(d, wd)
    rim = [base, base + 0.32 * L * d + 0.78 * width * wd, base + 0.7 * L * d + width * wd, tip,
           base + 0.7 * L * d - width * wd, base + 0.32 * L * d - 0.78 * width * wd]
    mid = base + 0.48 * L * d
    V = [vox(p) for p in rim] + [vox(mid + THICK * nrm), vox(mid - THICK * nrm)]
    T, C = [], []
    for i in range(6):
        a, b = i, (i + 1) % 6
        c = tip_col if 3 in (a, b) else col
        T += [(6, a, b), (7, b, a)]
        C += [c, c]
    m.add(np.array(V), T, C)


def stalk(m, a, b, col):
    """A thin closed tetrahedron from inside the body at `a` out to the leaf's base `b`."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    u = np.cross(d, [0.0, 0.0, 1.0])
    if np.linalg.norm(u) < 0.3:
        u = np.cross(d, [1.0, 0.0, 0.0])
    u /= np.linalg.norm(u)
    v = np.cross(d, u)
    r = 0.55
    V = [vox(a + r * (np.cos(t) * u + np.sin(t) * v)) for t in (0.0, 2.0944, 4.1888)] + [vox(b)]
    m.add(np.array(V), [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)], [col] * 4)


def fronds(m, level):
    for s, b, t, w, col, tcol in FRONDS:
        stalk(m, s, b, col)
        leaf(m, b, t, w, col, tcol)
    b, t, w = CREST
    leaf(m, b, t, w, OLIVE, OLIVE)


def eyes(m, level):
    x, y, z, r = EYES
    for side in (1, -1):
        c = np.array((side * x, y, z))
        V = [vox(c + (0, r, 0)), vox(c + (0, -0.8 * r, -0.8 * r)), vox(c + (0, -0.8 * r, 0.8 * r)),
             vox(c + (side * 0.9 * r, 0, 0))]
        m.add(np.array(V), [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)], [EYE] * 4)


BONES = [("body", None, tuple(vox((0.0, 14.5, 16.0))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, 16.5, 8.0)))

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The frond dragon hanging level."""
    m = Model()
    for name, fn in (("body", body), ("eyes", eyes), ("fronds", fronds)):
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
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

"""Blue darner dragonfly, no sheet: built from library/creatures/dragonfly.json's
voxel model, which it matches in size (the tables are in that model's voxels,
0.009 m, grid 32^3, pivot (16, 0, 16)).

A head that is nearly all eye (a five-sided bipyramid as wide as the voxel eyes,
its upper and side facets eye-coloured), a green thorax (a bipyramid), a long
thin abdomen of three-sided rings, pinched at each dark segment band, and four
long thin lens wings held flat out, and six thin legs bunched forward under the
thorax (near level only; the voxel model has four).

Like the bee (bee.py), library dragonfly.json has a one-bone rig added for the
mesh (insects.rs moves a dragonfly along a path with no animation), and every
part is `body:rigid`. giant_dragonfly.py, glass_dragonfly.py and meadowhawk.py
are this module through `_form.swapped`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
from bee import lens, ring, tetra  # noqa: E402

NAME = "dragonfly"
TITLE = "Blue darner dragonfly"
GAME_CREATURE = "dragonfly"
VOX = 0.009
SCALE = 1.0
REFS = {}

# ------------------------------------------------------------------ colours
# library dragonfly.json: body (60,110,190), thorax (80,140,70), eye
# (40,70,130), wing (220,226,232), dark (36,28,24)
BODY_COL = rgb(60, 110, 190)
THORAX = rgb(80, 140, 70)
EYE = rgb(40, 70, 130)
WING = rgb(220, 226, 232)
WING_UNDER = rgb(200, 206, 214)
DARK = rgb(36, 28, 24)
ACCENTS = []

# ------------------------------------------------------------------ head
# (z, centre y, half-width, half-height) of the one ring, and the points ahead
# and behind. As wide as the voxel eyes (x 13.5 to 18.5).
HEAD_RING = (11.9, 4.75, 2.45, 1.55)
HEAD_FRONT = (0.0, 4.3, 10.55)
HEAD_BACK = (0.0, 4.6, 13.1)
HEAD_SIDES, HEAD_SIDES_FAR = 5, 4

# ------------------------------------------------------------------ thorax
THORAX_RING = (14.1, 4.65, 1.75, 1.85)
THORAX_FRONT = (0.0, 4.6, 12.4)
THORAX_BACK = (0.0, 4.4, 16.3)
THORAX_SIDES, THORAX_SIDES_FAR = 5, 4

# ------------------------------------------------------------------ abdomen
# Three-sided rings (z, centre y, half-width, half-height); a gap is a segment,
# its colour by span (-1 the start cap, the last the end cap).
ABD_START = (0.0, 4.5, 15.0)
ABDOMEN = [
    (15.8, 4.5, 1.3, 1.3),
    (18.5, 4.5, 1.15, 1.15),
    (19.3, 4.5, 1.1, 1.1),     # dark band
    (22.4, 4.55, 1.0, 1.0),
    (23.2, 4.55, 0.95, 0.95),  # dark band
    (26.4, 4.6, 0.95, 0.95),
    (27.3, 4.6, 0.9, 0.9),
]
ABD_END = (0.0, 4.6, 29.5)
ABD_BANDS = ["BODY_COL", "BODY_COL", "DARK", "BODY_COL", "DARK", "BODY_COL", "DARK", "DARK"]
ABD_FAR = (0, 3, 6)
ABD_BANDS_FAR = ["BODY_COL", "BODY_COL", "BODY_COL", "DARK"]

# ------------------------------------------------------------------ wings
# The right wings' rims (x, y, z), voxels: a narrow root, the broad middle, the
# tip. Held out at the voxel wings' height (y 6.4), drooping about 5 degrees to
# the tips so a view from a little above sees the tops of both pairs (held dead
# flat, the near wings were edge-on from compare.py's 3/4 view).
FOREWING = [(0.9, 6.3, 13.3), (8.6, 5.75, 12.6), (11.0, 5.5, 13.25), (7.2, 5.85, 14.55)]
HINDWING = [(0.9, 6.3, 15.0), (8.4, 5.75, 14.7), (10.8, 5.5, 15.5), (5.8, 5.95, 17.15)]
WING_TH = 0.10


def vox(p):
    """A point (x off the midline, y and z in the voxel dragonfly's grid) to
    metres in the creature's frame."""
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def bipyramid(m, spec, front, back, n, colour):
    z, cy, rx, ry = spec
    skin(m, [vox(ring(z, cy, rx, ry, n))], colour, start=vox(front), end=vox(back))


def head(m, level):
    z, cy, rx, ry = HEAD_RING
    n = HEAD_SIDES if level == 0 else HEAD_SIDES_FAR
    hw, cyy = rx * VOX, cy * VOX

    def colour(c, i, j):
        # the compound eyes: every facet but the face's lower front
        if c[1] > cyy - 0.35 * ry * VOX or abs(c[0]) > 0.5 * hw:
            return EYE
        return BODY_COL
    bipyramid(m, HEAD_RING, HEAD_FRONT, HEAD_BACK, n, colour)


def thorax(m, level):
    n = THORAX_SIDES if level == 0 else THORAX_SIDES_FAR
    bipyramid(m, THORAX_RING, THORAX_FRONT, THORAX_BACK, n, lambda *_: THORAX)


def abdomen(m, level):
    rows = ABDOMEN if level == 0 else [ABDOMEN[i] for i in ABD_FAR]
    bands = ABD_BANDS if level == 0 else ABD_BANDS_FAR
    rings = [vox(ring(z, cy, rx, ry, 3)) for z, cy, rx, ry in rows]

    def colour(c, i, j):
        return globals()[bands[i + 1] if i >= 0 else bands[0]]
    skin(m, rings, colour, start=vox(ABD_START), end=vox(ABD_END))


def wings(m, level):
    for rim in (FOREWING, HINDWING):
        pts = rim if level == 0 else [rim[0], rim[2], rim[3]]   # far: root, tip, back edge
        for side in (1, -1):
            r = [vox((side * x, y, z)) for x, y, z in pts]
            if side < 0:
                r = r[::-1]
            lens(m, r, WING_TH * VOX, lambda c, i, j: WING if i < 0 else WING_UNDER)


# Root and tip of the right legs, bunched forward as a dragonfly carries them. The
# voxel ones reach down to y 1.2 from x 13.4 to 18.6.
LEGS = [((0.8, 3.7, 13.2), (1.9, 1.3, 11.3)),
        ((0.9, 3.6, 14.1), (2.5, 1.0, 13.2)),
        ((0.9, 3.6, 15.0), (2.6, 1.0, 15.9))]
LEG_W = 0.62


def legs(m, level):
    if level:
        return
    for root, tip in LEGS:
        for side in (1, -1):
            tetra(m, vox((side * root[0], root[1], root[2])), vox((side * tip[0], tip[1], tip[2])), LEG_W * VOX, DARK)


# ------------------------------------------------------------------ rig
BONES = [("body", None, tuple(vox((0.0, 4.5, 14.2))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, 4.7, 12.0)))   # after SCALE: forms scale it

RANGES = {}
TAGS = []
JOINTS = {}

PARTS = [("head", head), ("thorax", thorax), ("abdomen", abdomen), ("wings", wings), ("legs", legs)]


def build(level=0, head_turn=0.0, rest=False):
    """The dragonfly at rest, wings out. No head bone, so head_turn does nothing."""
    m = Model()
    for name, fn in PARTS:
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

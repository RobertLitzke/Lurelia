"""Honeybee, no sheet: built from library/creatures/bee.json's voxel model, which it
matches in size (the tables are in that model's voxels, 0.002 m, grid 32^3, pivot
(16, 0, 16), so the mesh sits where the voxel bee does).

A fuzzy faceted oval in three parts: a dark head (a five-sided bipyramid whose side
facets are the eyes), a brown thorax and a gold abdomen whose bands are whole rings
of facets (one skin, coloured by ring gap: gold, dark, gold, dark tip). Four thin
lens wings over the back, short antennae and six legs as thin tetrahedra.

The game draws a mesh only for a rigged creature (worldmodels.rs), and insects.rs
moves a bee along a path with no animation, so library bee.json has a one-bone rig
(`{"plan": "fish", "bones": [{"name": "body", "role": "root"}]}`, as the jellies)
and every part is `body:rigid`. The plan is only read when something gives the
creature an Anim (walkers, birds, swimmers); a buzzer never gets one.

bumblebee.py and glow_bee.py are this module through `_form.swapped`; dragonfly.py
and firefly.py use its pieces (`ring`, `lens`, `tetra`).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bee"
TITLE = "Honeybee"
GAME_CREATURE = "bee"
VOX = 0.002                  # the voxel bee's voxel, metres
PIVOT = np.array([16.0, 0.0, 16.0])
SCALE = 1.0                  # forms: their entry's scale over the bee's
REFS = {}

# ------------------------------------------------------------------ colours
# library bee.json: bee (214,160,50), fuzz (150,112,74), dark (36,28,24),
# wing (220,226,232), eye (16,12,12)
GOLD = rgb(214, 160, 50)
FUZZ = rgb(150, 112, 74)
DARK = rgb(36, 28, 24)
WING = rgb(220, 226, 232)
VEIN = rgb(190, 196, 204)    # the wings' lower faces, a shade under
EYE = rgb(16, 12, 12)
LEG = rgb(36, 28, 24)
HEAD_COL = rgb(36, 28, 24)
ACCENTS = [EYE]
JITTER = 0.06                # voxels: the fuzz
SHAG = 0.0                   # alternate rings pushed out and in (the bumblebee)

# ------------------------------------------------------------------ head
# A five-sided bipyramid: front point (the face), one ring, back point sunk in
# the thorax. (z, centre y, half-width, half-height) in voxels.
HEAD_RING = (11.05, 5.65, 1.6, 1.5)
HEAD_FRONT = (0.0, 5.15, 10.0)
HEAD_BACK = (0.0, 5.6, 12.4)
HEAD_SIDES, HEAD_SIDES_FAR = 5, 4

# ------------------------------------------------------------------ body
# Thorax and abdomen as one skin of five-point rings, (z, centre y, half-width,
# half-height); the start point sits inside the head. Each gap between rings
# is a band: BANDS gives its colour name per span (-1 the start cap, then the
# gaps, the last the end cap), so a band is a whole ring of facets.
BODY_START = (0.0, 5.5, 12.0)
BODY = [
    (13.7, 5.65, 1.95, 1.95),   # thorax
    (15.2, 5.5, 1.75, 1.75),    # the waist, thorax to abdomen
    (16.6, 5.45, 2.2, 2.15),    # the abdomen's front band edge
    (18.1, 5.4, 2.15, 2.1),
    (19.7, 5.3, 1.7, 1.65),
]
BODY_END = (0.0, 5.1, 22.1)     # the tip, with the sting
BANDS = ["FUZZ", "FUZZ", "GOLD", "DARK", "GOLD", "DARK"]
BODY_FAR = (0, 2, 3, 4)
BANDS_FAR = ["FUZZ", "FUZZ", "DARK", "GOLD", "DARK"]
BODY_SIDES = 5

# ------------------------------------------------------------------ wings
# Lens wings: a rim (x, y, z) in voxels for the right wing, a thickness. The
# forewings lie back over the abdomen, the hind wings under their back edge;
# both droop a little outward, so a view from beside and above sees their tops.
FOREWING = [(0.55, 7.8, 13.0), (3.4, 7.4, 14.1), (3.1, 7.45, 16.9), (1.0, 7.95, 15.9)]
HINDWING = [(0.6, 7.6, 15.7), (2.5, 7.25, 16.5), (1.5, 7.5, 18.7)]
WING_TH = 0.12

# ------------------------------------------------------------------ legs, antennae
# Each a thin tetrahedron: a small triangle at the root, a point at the tip.
LEGS = [((0.9, 4.4, 12.4), (2.6, 1.4, 11.7)),
        ((0.9, 4.3, 13.9), (2.9, 1.3, 14.3)),
        ((0.9, 4.3, 15.1), (2.6, 1.4, 16.9))]
LEG_W = 0.7
ANTENNAE = [((0.45, 6.6, 10.2), (1.5, 8.0, 8.9))]
ANT_W = 0.45


def vox(p):
    """A point (x off the midline, y and z in the voxel bee's grid) to metres
    in the creature's frame."""
    return (np.asarray(p, float) - PIVOT * np.array([0.0, 0.0, 1.0])) * VOX


def ring(z, cy, rx, ry, n, out=0.0):
    """n points round an ellipse at z, the first on top of the midline, going
    down the +x side, so skin's mirroring holds."""
    pts = []
    for q in range(n):
        a = 2 * math.pi * q / n
        k = 1.0 + out
        pts.append((rx * k * math.sin(a), cy + ry * k * math.cos(a), z))
    return np.array(pts)


def lens(m, rim, th, col):
    """A thin closed lens on a rim of points: the rim's mean pushed out either
    side along the rim's normal. col(c, i, j) or a colour."""
    rim = np.asarray(rim, float)
    mid = rim.mean(0)
    n = unit(np.cross(rim[1] - rim[0], rim[-1] - rim[0]))
    paint = col if callable(col) else (lambda c, *_: col)
    skin(m, [rim], paint, start=mid - n * th, end=mid + n * th)


def tetra(m, root, tip, w, col, up=UP):
    """A thin tetrahedron from root to tip: a small triangle about the root
    square to the run, one corner turned toward `up`."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    d = unit(tip - root)
    u = unit(np.asarray(up, float) - d * (np.asarray(up, float) @ d))
    v = np.cross(d, u)
    tri = [root + (u * math.cos(a) + v * math.sin(a)) * w * 0.5 for a in (0.0, 2.1, 4.2)]
    V = np.array(tri + [tip])
    T = [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)]
    m.add(V, T, [col] * 4)


def mirror(p):
    return (-p[0], p[1], p[2])


# ------------------------------------------------------------------ parts
def head(m, level):
    z, cy, rx, ry = HEAD_RING
    n = HEAD_SIDES if level == 0 else HEAD_SIDES_FAR
    r = vox(ring(z, cy, rx, ry, n))
    front, back = vox(HEAD_FRONT), vox(HEAD_BACK)
    hw = rx * VOX

    def colour(c, i, j):
        # the side facets ahead of the ring are the eyes
        if c[2] < r[0][2] and abs(c[0]) > 0.45 * hw:
            return EYE
        return HEAD_COL
    skin(m, [r], colour, start=front, end=back)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    bands = BANDS if level == 0 else BANDS_FAR
    rings = []
    for k, (z, cy, rx, ry) in enumerate(rows):
        out = SHAG * (1 if k % 2 else -1)
        rings.append(vox(ring(z, cy, rx, ry, BODY_SIDES, out)))

    def colour(c, i, j):
        name = bands[i + 1] if i >= 0 else bands[0]
        return globals()[name]
    skin(m, rings, colour, start=vox(BODY_START), end=vox(BODY_END), jitter=JITTER * VOX if level == 0 else 0.0, seed=7)


def wings(m, level):
    sets = [FOREWING, HINDWING]
    for rim in sets:
        pts = rim if level == 0 else rim[:3]
        for side in (1, -1):
            r = [vox((side * x, y, z)) for x, y, z in pts]
            if side < 0:
                r = r[::-1]

            def colour(c, i, j):
                return WING if i < 0 else VEIN
            lens(m, r, WING_TH * VOX, colour)


def legs(m, level):
    for root, tip in LEGS:
        for side in (1, -1):
            tetra(m, vox((side * root[0], root[1], root[2])), vox((side * tip[0], tip[1], tip[2])), LEG_W * VOX, LEG)


def antennae(m, level):
    for root, tip in ANTENNAE:
        for side in (1, -1):
            tetra(m, vox((side * root[0], root[1], root[2])), vox((side * tip[0], tip[1], tip[2])), ANT_W * VOX, DARK,
                  up=(0.0, 0.0, -1.0))


# ------------------------------------------------------------------ rig
# One bone, the root of the one-bone rig in library bee.json. Joint: the thorax.
BONES = [("body", None, tuple(vox((0.0, 5.5, 14.0))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, 5.6, 11.0)))   # compare.py's close view, after SCALE (set in build)

RANGES = {}
TAGS = []
JOINTS = {}

PARTS = [("head", head, False), ("body", body, False), ("wings", wings, False),
         ("legs", legs, True), ("antennae", antennae, True)]


def build(level=0, head_turn=0.0, rest=False):
    """The bee at rest. No head bone, so head_turn does nothing."""
    m = Model()
    for name, fn, near_only in PARTS:
        if near_only and level:
            continue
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

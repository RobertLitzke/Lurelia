"""Opal squid, no sheet: built over library/creatures/opal_squid.json's voxel model, which it
matches in size and place (the tables are in that model's voxels, 0.0175 m, grid 32^3,
pivot (16, 0, 16), x about the midline; the arms point to low z, the way it swims).

The entry had no rig; it gets the jellies' one-bone rig (`plan` fish, a root bone alone),
so it schools as before and every part is `body:rigid`.

About half the voxel bake's 576 triangles, as for the bugs: a torpedo mantle of eight-point
rings from the arm crown to a pointed tail, rounded fins along the rear third, very big
dark eyes each in a silver ring (a hexagonal disc raised in two steps), eight short arms
curving in to meet ahead of the head and two longer feeding tentacles with flat clubs.
Pearl white with the rose, violet and teal patches where the voxel model has them; those
keep the entry's -0.8 glow. The entry's `violet` coat recolours the whole creature
(variety.rs `Morph::wear`), mesh included.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _tube  # noqa: E402
from _form import nearest_glow  # noqa: E402

NAME = "opal_squid"
TITLE = "Opal squid"
GAME_CREATURE = "opal_squid"
VOX = 0.0175
SCALE = 1.0
REFS = {}

# library opal_squid.json
PEARL = rgb(236, 232, 238)
ROSE = rgb(238, 208, 220)
VIOLET = rgb(214, 208, 238)
TEAL = rgb(198, 230, 230)
FIN = rgb(214, 206, 226)
ARM = rgb(220, 176, 206)
EYE = rgb(24, 28, 40)
SILVER = rgb(226, 232, 242)
ACCENTS = [EYE, SILVER, ROSE, VIOLET, TEAL]
glow = nearest_glow(dict(PEARL=PEARL, ROSE=ROSE, VIOLET=VIOLET, TEAL=TEAL, FIN=FIN, ARM=ARM,
                         EYE=EYE, SILVER=SILVER), {"ROSE": -0.8, "VIOLET": -0.8, "TEAL": -0.8})

CY = 16.0
CROWN = (0.0, CY, 9.6)
# (z, half-width = half-height), voxels
RINGS = [(10.4, 2.3), (12.5, 3.55), (14.6, 3.0), (16.3, 3.8), (20.0, 4.1), (24.0, 3.7), (27.2, 2.7), (29.6, 1.4)]
TAIL = (0.0, CY, 31.6)
OCT = [(np.sin(a), np.cos(a)) for a in np.arange(8) * np.pi / 4]

# patches: (colour, test on x, y, z in voxels about the midline)
PATCHES = [
    (ROSE, lambda x, y, z: y > 17.0 and 17.0 <= z <= 24.0 and abs(x) < 3.0),
    (VIOLET, lambda x, y, z: y > 16.5 and 24.0 < z <= 28.5 and abs(x) < 3.0),
    (VIOLET, lambda x, y, z: x < -2.0 and 13.5 < y < 17.5 and 19.0 <= z <= 23.0),
    (TEAL, lambda x, y, z: x > 2.0 and 13.5 < y < 17.5 and 21.0 <= z <= 25.0),
]

EYE_AT = (3.3, 16.3, 12.0)      # the right eye's disc, on the head's side


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def mantle(m, level):
    rings = [vox([(r * a, CY + r * b, z) for a, b in OCT]) for z, r in RINGS]

    def colour(c, i, j):
        x, y, z = c[0] / VOX, c[1] / VOX, c[2] / VOX + 16.0
        for col, test in PATCHES:
            if test(x, y, z):
                return col
        return PEARL
    skin(m, rings, colour, start=vox(CROWN), end=vox(TAIL))


def eyes(m, level):
    hexa = [(np.cos(a), np.sin(a)) for a in np.arange(6) * np.pi / 3]
    x, y, z = EYE_AT
    for side in (1, -1):
        outer = vox([(side * x, y + 2.5 * a, z + 2.5 * b) for a, b in hexa])
        inner = vox([(side * (x + 0.7), y + 1.7 * a, z + 1.7 * b) for a, b in hexa])
        skin(m, [outer, inner], lambda c, i, j: SILVER if i == 0 else EYE,
             start=vox((side * 1.2, y, z)), end=vox((side * (x + 1.15), y, z)))


def fins(m, level):
    for side in (1, -1):
        V, T, _ = _tube.leaf((side * 2.6, CY, 25.0), (side * 9.2, CY, 25.8), 4.2, 0.35,
                             wdir=(0.0, 0.0, 1.0), lobes=(0.25, 1.0, 0.62, 0.72))
        m.add(vox(V), T, [FIN] * len(T))


def arms(m, level):
    for k in range(8):
        a = np.pi / 8 + k * np.pi / 4
        u = np.array([np.cos(a), np.sin(a), 0.0])
        root = np.array([0.0, CY, 11.0]) + 1.7 * u
        bend = np.array([0.0, CY, 8.3]) + 3.3 * u
        tip = np.array([0.0, CY, 3.6]) + 0.6 * u
        rings = [vox(_tube.tri_ring(root, 0.65, bend - root)), vox(_tube.tri_ring(bend, 0.5, tip - bend))]
        skin(m, rings, lambda c, i, j: ARM, end=vox(tip))


def tentacles(m, level):
    for side in (1, -1):
        pts = [np.array(p) * np.array([side, 1, 1]) for p in
               [(1.0, CY, 11.2), (4.4, CY + 0.5, 6.6), (5.0, CY + 0.5, 2.7), (5.1, CY + 0.5, 1.4)]]
        rs = [0.5, 0.42, 0.45, 0.85]
        rings = [vox(_tube.tri_ring(p, r, (pts[min(i + 1, 3)] - pts[max(i - 1, 0)]))) for i, (p, r) in enumerate(zip(pts, rs))]
        skin(m, rings, lambda c, i, j: ARM, end=vox(np.array((side * 5.0, CY + 0.5, 0.0))))


BONES = [("body", None, tuple(vox((0.0, CY, 18.0))), 0.0)]
HEAD_FOCUS = tuple(vox((0.0, CY, 12.0)))

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    parts = [("mantle", mantle), ("eyes", eyes), ("fins", fins), ("arms", arms)]
    if level == 0:
        parts.append(("tentacles", tentacles))
    for name, fn in parts:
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

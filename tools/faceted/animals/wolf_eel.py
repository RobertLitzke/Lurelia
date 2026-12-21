"""Wolf eel, no sheet: built over library/creatures/wolf_eel.json's voxel model, which it
matches in size and place (the tables are in that model's voxels, 0.067 m, grid 32^3,
pivot (16, 0, 16), x about the midline; the head is at low z).

The entry had no rig. It gets a fish's (the herring's): a root `body` and one `tail` bone
at mid-length, so swim.rs sweeps its back half as it does a fish's tail. The body is one
skin tagged `body+tail` with a long blend; the rest is `body:rigid`.

About 330 triangles against the voxel bake's 528 (the eels may have twice the bug rule's half): eight-point rings whose top and bottom
points run up and down into the low dorsal and anal fins along the back half, so the fins
are ridges of the body itself; a big blunt head wide at the cheeks with a jutting lower
jaw, a dark mouth line and two pale canines; gold eyes set high; round pectorals. Grey-olive
with dark spots ringed paler where the voxel model has them.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _tube  # noqa: E402

NAME = "wolf_eel"
TITLE = "Wolf eel"
GAME_CREATURE = "wolf_eel"
VOX = 0.067
SCALE = 1.0
REFS = {}

# library wolf_eel.json
BODY = rgb(118, 122, 88)
HEAD = rgb(138, 136, 104)
JAW = rgb(104, 106, 78)
FIN = rgb(112, 118, 80)
SPOT = rgb(62, 66, 46)
MOUTH = rgb(60, 40, 36)
EYE = rgb(170, 140, 50)
RING = rgb(154, 156, 122)
TOOTH = rgb(226, 220, 196)
BELLY = rgb(150, 150, 118)
ACCENTS = [EYE, TOOTH, MOUTH]

# (z, centre y, half-width, half-height, dorsal fin, anal fin), voxels
NOSE = (0.0, 5.0, -0.2)
STATIONS = [
    (1.0, 5.0, 2.8, 2.0, 0.0, 0.0),     # the lips
    (3.0, 5.7, 4.1, 3.3, 0.0, 0.0),
    (5.5, 6.6, 5.0, 4.3, 0.0, 0.0),     # the swollen head
    (7.5, 6.5, 5.5, 4.2, 0.0, 0.0),     # cheeks
    (10.0, 6.3, 4.0, 3.6, 0.2, 0.0),
    (13.0, 6.1, 3.0, 3.1, 1.2, 0.2),
    (16.5, 6.0, 2.7, 3.0, 1.3, 0.3),
    (20.0, 5.95, 2.3, 2.6, 1.4, 0.8),
    (23.5, 5.9, 1.95, 2.3, 1.3, 0.9),
    (26.5, 5.8, 1.5, 2.0, 1.2, 1.1),
    (29.0, 5.6, 1.15, 1.7, 1.1, 1.1),
    (31.0, 5.5, 0.7, 1.3, 0.9, 0.9),
]
TAIL_TIP = (0.0, 5.6, 32.2)

# dark spots (x, y, z), from the voxel recolours; a pale ring round each
SPOTS = [(-3, 7, 12), (2, 6, 14), (-3, 5, 16), (2, 6, 18), (-2, 7, 20), (1, 6, 22), (-2, 5, 24),
         (1, 6, 26), (-1, 6, 28), (0, 5, 30), (-4.5, 7, 7), (4.5, 7, 7)]


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, 16.0])) * VOX


def station_at(z):
    zs = [s[0] for s in STATIONS]
    k = int(np.clip(np.searchsorted(zs, z), 1, len(zs) - 1))
    a, b = STATIONS[k - 1], STATIONS[k]
    f = float(np.clip((z - a[0]) / (b[0] - a[0]), 0.0, 1.0))
    return [x + (y - x) * f for x, y in zip(a, b)]


# ring stations along z: the table's, with more between where the head and tail curve
RING_Z = [1.0, 2.0, 3.0, 4.2, 5.5, 7.5, 10.0, 11.5, 13.0, 14.8, 16.5, 18.3, 20.0, 21.8, 23.5, 26.5, 29.0, 31.0]


def body(m, level):
    rings = []
    for z in RING_Z:
        _, y, w, h, df, af = station_at(z)
        rings.append(vox([(0.0, y + h + df, z), (0.5 * w, y + 0.85 * h, z), (w, y + 0.2 * h, z),
                          (0.65 * w, y - 0.75 * h, z), (0.0, y - h - af, z), (-0.65 * w, y - 0.75 * h, z),
                          (-w, y + 0.2 * h, z), (-0.5 * w, y + 0.85 * h, z)]))

    def colour(c, i, j):
        x, y, z = c[0] / VOX, c[1] / VOX, c[2] / VOX + 16.0
        _, cy, w, h, df, af = station_at(z)
        if z < 2.2 and abs(y - 5.0) < 0.8:
            return MOUTH
        if (df > 0.5 and y > cy + h * 0.9) or (af > 0.5 and y < cy - h * 0.95):
            return FIN
        if z < 6.0 and y < 5.4:
            return JAW
        d = min(np.hypot(np.hypot(x - sx, y - sy), z - sz) for sx, sy, sz in SPOTS)
        if d < 1.25:
            return SPOT
        if d < 2.0:
            return RING
        if y < cy - 0.45 * h:
            return BELLY
        return HEAD if z < 9.0 else BODY
    skin(m, rings, colour, start=vox(NOSE), end=vox(TAIL_TIP))


def head_parts(m, level):
    for side in (1, -1):
        V, T = _tube.pyramid((side * 3.7, 9.0, 3.7), 1.15, (side * 4.55, 9.3, 3.5))
        m.add(vox(V), T, [EYE] * 4)
        V, T = _tube.pyramid((side * 2.3, 4.5, 1.5), 0.75, (side * 2.7, 6.9, 0.2))
        m.add(vox(V), T, [TOOTH] * 4)


def fins(m, level):
    for side in (1, -1):
        V, T, _ = _tube.leaf((side * 2.8, 5.3, 10.3), (side * 5.9, 4.7, 12.6), 1.7, 0.2, wdir=(0.0, 1.0, 0.0))
        m.add(vox(V), T, [FIN] * len(T))


BONES = [("body", None, tuple(vox((0.0, 6.0, 12.0))), 0.0),
         ("tail", "body", tuple(vox((0.0, 5.9, 20.0))), 0.35)]
HEAD_FOCUS = tuple(vox((0.0, 7.0, 4.0)))
CARRY = []

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    for name, fn, tag in (("body", body, "body+tail"), ("head", head_parts, "body:rigid"), ("fins", fins, "body:rigid")):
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
    V, T, C = build(0)
    print(f"{len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

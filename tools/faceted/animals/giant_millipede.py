"""Giant millipede of the Grimwold, no sheet: a chain of glossy black-brown
segments on orange legs, at the voxel millipede's size.

library/creatures/giant_millipede.json is `like` garter_snake -> rattlesnake at
1.2 x 0.56, so it already has the rattlesnake's serpent rig: head, n1, b1..b8,
tail in one chain (role head, spine, tail). snake.rs leads the head and lays
each bone along the path the head has been (anim/spine.rs), and the game draws
a faceted file per bone as it draws the voxel parts, so a mesh skinned to that
chain bends along its length the way the voxel millipede does. Nothing in the
library changes.

The tables are in the voxel model's voxels (0.0403 x 0.56 x 1.2 = 0.02708 m,
grid 32 x 32 x 40, pivot (16, 0, 20)) and the joints are the rig's own, so the
spine poses exactly as before. One skin of four-point rings tagged with the
whole chain, a ring midway between each pair of joints: export.py splits a
chain skin at the joints, and a ring gap holding two joints left a corner
shared by a bone and its grandchild, which cracks when the body bends. So the
near and far levels have the same rings; the far one has three-point rings.

Each gap is a segment, its back in one of two glossy dark tones. The section
is a diamond: the back from the top to a flange low on each side, the flange
pushed out and down at every other ring so the body's edge zigzags, and under
it the leg fringe: of each gap's two lower triangles the one standing on the
belly line is orange (a bunch of legs), the one hanging from the flange dark.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "giant_millipede"
TITLE = "Giant millipede"
GAME_CREATURE = "giant_millipede"
VOX = 0.0403 * 0.56 * 1.2
PIVOT_Z = 20.0
SCALE = 1.0
REFS = {}

# ------------------------------------------------------------------ colours
# The entry: skin (44,32,26), "glossy black-brown segments on orange legs".
SKIN = rgb(44, 32, 26)
SKIN_LIGHT = rgb(64, 46, 34)     # every other segment, the gloss
HEAD_COL = rgb(32, 24, 20)
UNDER = rgb(34, 24, 20)
LEG = rgb(206, 112, 40)
ACCENTS = [LEG]

# ------------------------------------------------------------------ rig
# The rattlesnake's joints (library/creatures/rattlesnake.json), voxels: all on
# x 16, y 2.01, from the head back.
RIG = ["head", "n1", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "tail"]
JOINT_Z = [5.484, 7.717, 9.95, 12.184, 14.417, 16.65, 18.883, 21.117, 23.35, 25.583, 27.816]
JOINT_Y = 2.01
BLEND = 0.03                       # metres; each ring rides on the bone behind it anyway

# ------------------------------------------------------------------ body
# Ring stations: one before n1 (in the head), then one midway between each
# pair of joints, and one past the tail joint. (z, top, flange half-width,
# flange height, belly height), voxels.
NOSE = (0.0, 1.7, 1.6)
TAIL_TIP = (0.0, 1.6, 31.9)
SECTION = dict(top=3.75, flange=1.75, flange_y=1.75, belly=0.55)


def stations():
    zs = [4.0] + [(a + b) / 2 for a, b in zip(JOINT_Z[1:], JOINT_Z[2:])] + [JOINT_Z[-1] + 1.12]
    rows = []
    for k, z in enumerate(zs):
        # taper toward the head and the tail
        t = 1.0
        if k == 0:
            t = 0.82
        elif k == len(zs) - 1:
            t = 0.8
        elif k == len(zs) - 2:
            t = 0.92
        out = 1.12 if k % 2 == 0 else 0.96   # the flange's zigzag
        rows.append((z, SECTION["top"] * (0.85 + 0.15 * t), SECTION["flange"] * t * out,
                     SECTION["flange_y"] - (0.25 if k % 2 == 0 else 0.0), SECTION["belly"]))
    return rows


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, PIVOT_Z])) * VOX


def section(z, top, fw, fy, belly, n):
    if n == 4:
        pts = [(0.0, top, z), (fw, fy, z), (0.0, belly, z), (-fw, fy, z)]
    else:   # far: the back and a flat belly between the flanges
        pts = [(0.0, top, z), (fw, (fy + belly) / 2, z), (-fw, (fy + belly) / 2, z)]
    return vox(pts)


def body(m, level):
    rows = stations()
    n = 4 if level == 0 else 3
    rings = [section(*r, n) for r in rows]
    last = len(rows) - 1
    fy = SECTION["flange_y"] * VOX
    belly = SECTION["belly"] * VOX

    def colour(c, i, j):
        if i < 0:
            return HEAD_COL
        if c[1] < fy - 0.05 * VOX:
            # under the flange: the triangle standing on the belly line is a
            # bunch of orange legs, the one hanging from the flange is dark
            if n == 3:
                return mix(UNDER, LEG, 0.5)
            return LEG if c[1] < (2 * belly + fy) / 3 + 0.12 * VOX else UNDER
        if i == last:
            return SKIN
        return SKIN_LIGHT if i % 2 else SKIN
    skin(m, rings, colour, start=vox(NOSE), end=vox(TAIL_TIP))


BONES = [(b, RIG[k - 1] if k else None, tuple(vox((0.0, JOINT_Y, JOINT_Z[k]))), BLEND if k else 0.0)
         for k, b in enumerate(RIG)]
HEAD_FOCUS = tuple(vox((0.0, 2.2, 5.0)))
CARRY = []

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The millipede stretched straight, as the rig's rest pose lays it."""
    m = Model()
    a = m.nv
    m.tag = "+".join(RIG)
    body(m, level)
    RANGES["body"] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

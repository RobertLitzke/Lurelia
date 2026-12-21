"""Owl butterfly (Caligo), no sheet: built on _butterfly.py from the voxel
owl_butterfly's ops, at its size and place in its grid.

Above, blue-grey panels inside broad brown borders, a pale dusty patch near
the forewing's tip. Below, mottled bark browns, and on each hindwing the big
eyespot: a black disc with a white glint inside a gold ring. The eyespot is facets round extra points (a pupil fan of five and a
ring of five). One bone per wing (the library rig).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

import math  # noqa: E402

NAME = "owl_butterfly"
TITLE = "Owl butterfly"
GAME_CREATURE = "owl_butterfly"
REFS = {}

BROWN = rgb(84, 60, 44)
BLUE = rgb(92, 110, 142)
BLUELITE = rgb(112, 132, 164)
DUST = rgb(176, 164, 124)
DARK = rgb(38, 28, 26)
TAN = rgb(134, 98, 60)
BARK = rgb(96, 66, 40)
BARK_LITE = rgb(176, 138, 90)
RING_LITE = rgb(196, 160, 100)
BLACK = rgb(18, 12, 12)
GOLD = rgb(240, 192, 48)
WHITE = rgb(244, 238, 220)
BODY = rgb(58, 42, 32)
EYE = rgb(130, 86, 44)
ACCENTS = [EYE, GOLD, WHITE, BLACK]
HEAD_AT = (30.0, 15.6, 11.4)
SPOT = (41.6, 29.6)   # the hindwing eyespot's centre (right wing)
R1, R2 = 1.4, 3.0     # the glint's fan and the black disc, voxels; the gold ring lies outside it


def ring_pts(c, r, n, phase):
    return [(c[0] + r * math.cos(phase + 2 * math.pi * k / n), c[1] + r * math.sin(phase + 2 * math.pi * k / n))
            for k in range(n)]


def mottle(c):
    h = math.sin(c[0] * 12.9898 + c[1] * 78.233) * 43758.5453
    h -= math.floor(h)
    return TAN if h < 0.3 else (BARK_LITE if h > 0.85 else BARK)


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if top:
            if band:
                return DARK if u > 51.0 else BROWN
            if u > 47.0 and z < 17.0:
                return DUST
            return BLUELITE if (40.0 < u < 45.0 and 15.0 < z < 19.0) else BLUE
        return BARK_LITE if band else mottle(c)
    d = math.hypot(u - SPOT[0], z - SPOT[1])
    if top:
        if band:
            return DARK if z > 33.5 else BROWN
        return BLUE
    if band:
        return BARK_LITE
    if d < R1:
        if level == 0 and u < SPOT[0] - 0.2 and z < SPOT[1] - 0.2:
            return WHITE
        return BLACK
    if d < R2 + 0.2:
        return BLACK
    if d < R2 + 1.9:
        return GOLD
    return RING_LITE if d < R2 + 2.8 else mottle(c)


S = fly.Fly(
    VOX=0.005, PIVOT=(30.0, 0.0, 22.0),
    SIDES=6, SIDES_FAR=6,
    BODY=[(11.0, 15.7, 2.0, 1.6), (13.2, 15.5, 1.6, 1.6), (16.4, 15.5, 2.5, 2.4), (20.5, 15.3, 1.8, 1.7),
          (25.5, 15.1, 1.7, 1.6), (29.5, 15.1, 1.1, 1.0)],
    BODY_FAR=(0, 2, 4, 5),
    NOSE=(30.0, 15.6, 9.8), TAIL=(30.0, 15.1, 31.3),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(9.8, 12.1), EYE_HW=2.0, EYE_Y0=15.3,
    ANTENNA=[(30.8, 16.3, 10.44), (34.4, 18.6, 2.6)],
    ANT_W=0.9, ANT_CLUB=2.0, ANT_CLUB_AT=0.82, ANT_TH=0.5, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=15.3, th=0.55, inset=0.84, inset_far=0.82,
            rim=[(31.0, 13.0), (36.0, 11.0), (42.0, 10.0), (48.0, 10.8), (52.0, 12.5), (54.0, 15.0), (54.0, 19.5),
                 (52.5, 21.8), (48.0, 23.4), (40.0, 23.6), (31.2, 23.0)],
            rim_far=[(31.0, 13.0), (42.0, 10.0), (52.0, 12.5), (54.0, 17.0), (52.0, 22.0), (40.0, 23.6), (31.2, 23.0)],
        ),
        "hind": dict(
            y=14.7, th=0.55, inset=0.86, inset_far=0.84, centre=(42.0, 29.5),
            rim=[(31.0, 22.6), (40.0, 22.7), (46.0, 23.2), (50.0, 25.2), (51.3, 28.5), (50.6, 31.8), (47.5, 34.8),
                 (42.0, 36.0), (36.5, 35.0), (32.5, 29.5)],
            extra=[SPOT] + ring_pts(SPOT, R1, 5, 0.3) + ring_pts(SPOT, R2, 5, 0.3 + math.pi / 5),
            rim_far=[(31.0, 22.6), (46.0, 23.2), (51.3, 28.5), (49.5, 33.6), (42.0, 36.0), (35.0, 33.5), (32.0, 27.0)],
            extra_far=[SPOT],
        ),
    },
    JOINT_R=(31.5, 15.0, 18.0),
    BODY_JOINT=(30.0, 15.5, 16.4),
    wing_colour=wing_colour,
)

TAGS = []
JOINTS = {}
BONES = [("body", None, tuple(S.rel(S.BODY_JOINT) * S.VOX), 0.0),
         ("wing_l", "body", tuple(S.rel(S.JOINT_R) * S.VOX * np.array([-1, 1, 1])), 0.0),
         ("wing_r", "body", tuple(S.rel(S.JOINT_R) * S.VOX), 0.0)]
HEAD_FOCUS = tuple(S.rel(HEAD_AT) * S.VOX)


def build(level=0, head_turn=0.0, rest=False):
    V, T, C, tags, joints = fly.build(S, level)
    TAGS[:] = tags
    JOINTS.clear()
    JOINTS.update(joints)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

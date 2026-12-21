"""Sulphur butterfly (Phoebis), no sheet: built on _butterfly.py from the voxel
sulphur_butterfly's ops, at its size and place in its grid.

Lemon yellow above, the male's orange flush over the outer forewing and a dark
edge at its tip, orange at the hindwing's outer edge; below, pale yellow-green
with a dark spot on the forewing. One bone per wing (the library rig).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "sulphur_butterfly"
TITLE = "Sulphur butterfly"
GAME_CREATURE = "sulphur_butterfly"
REFS = {}

YELLOW = rgb(250, 226, 52)
ORANGE = rgb(250, 156, 36)
EDGE = rgb(150, 98, 38)
PALE = rgb(226, 228, 130)
PALE_F = rgb(212, 224, 116)
PALE_H = rgb(236, 232, 150)
SILVER = rgb(226, 232, 226)
SPOT = rgb(168, 84, 62)
BODY = rgb(96, 86, 50)
EYE = rgb(60, 90, 70)
ACCENTS = [EYE, ORANGE, SPOT]
HEAD_AT = (23.0, 15.6, 10.8)
SPOTS = {"fore": (31.5, 18.25), "hind": (31.0, 24.6)}


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if top:
            if band and (u > 38.0 or (z < 11.6 and u > 33.0)):
                return EDGE
            return ORANGE if u > 33.0 else YELLOW
        sx, sz = SPOTS["fore"]
        if level == 0 and (u - sx) ** 2 + (z - sz) ** 2 < 0.25:
            return SPOT  # the one face inside the three spot points
        if band:
            return PALE_H
        return PALE_F if u > 34.0 else PALE
    if top:
        return ORANGE if (band and u > 35.5) else YELLOW
    return PALE_H if band else PALE


S = fly.Fly(
    VOX=0.0035, PIVOT=(23.0, 0.0, 20.0),
    SIDES=6, SIDES_FAR=4,
    BODY=[(10.6, 15.7, 1.9, 1.4), (15.0, 15.5, 1.9, 1.85), (19.0, 15.2, 1.25, 1.2), (25.0, 15.1, 0.95, 0.9)],
    BODY_FAR=(0, 1, 2, 3),
    NOSE=(23.0, 15.6, 9.4), TAIL=(23.0, 15.1, 27.7),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(9.5, 11.4), EYE_HW=1.9, EYE_Y0=15.3,
    ANTENNA=[(23.8, 16.3, 10.02), (27.4, 18.3, 1.2)],
    ANT_W=0.8, ANT_CLUB=1.8, ANT_CLUB_AT=0.84, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=15.3, th=0.5, inset=0.82, inset_far=0.8,
            rim=[(24.6, 12.4), (29.0, 10.9), (34.0, 10.0), (38.5, 10.8), (41.2, 13.0), (41.2, 16.6), (39.4, 19.4),
                 (36.2, 21.2), (24.6, 20.8)],
            extra=[(30.4, 17.6), (32.6, 17.7), (31.5, 19.4)],
            rim_far=[(24.6, 12.4), (34.0, 10.0), (41.2, 13.0), (40.4, 18.0), (36.2, 21.2), (24.6, 20.8)],
        ),
        "hind": dict(
            y=14.7, th=0.5, inset=0.80, inset_far=0.78,
            rim=[(24.6, 20.0), (31.0, 20.4), (36.8, 20.9), (38.4, 24.0), (38.0, 26.8), (35.5, 29.0), (30.5, 29.6),
                 (26.0, 25.8)],
            rim_far=[(24.6, 20.0), (36.8, 20.9), (38.4, 25.4), (35.5, 29.0), (30.5, 29.6), (26.0, 25.8)],
        ),
    },
    JOINT_R=(24.5, 15.0, 16.0),
    BODY_JOINT=(23.0, 15.5, 15.0),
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

"""Glasswing (Greta oto), no sheet: built on _butterfly.py from the voxel
glasswing's ops, at its size and place in its grid.

Clear wings between a dark brown border, a white bar near the forewing's tip,
orange at the forewing's front edge and the hindwing's outer edge. The game has
no transparency for meshes, so the clear panels are the pale glassy blue-grey
older builds draw them. One bone per wing (the library rig).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "glasswing"
TITLE = "Glasswing"
GAME_CREATURE = "glasswing"
REFS = {}

GLASS = rgb(188, 208, 222)
BORDER = rgb(66, 42, 30)
WHITE = rgb(250, 250, 244)
ORANGE = rgb(210, 116, 48)
BODY = rgb(50, 34, 26)
EYE = rgb(150, 108, 64)
ACCENTS = [EYE, WHITE, ORANGE]
HEAD_AT = (24.0, 15.5, 12.5)


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if band:
            return ORANGE if (z < 13.6 and 27.5 < u < 37.0) else BORDER
        return WHITE if u > 37.6 else GLASS
    if band:
        return ORANGE if (u > 33.0 and z > 25.5) else BORDER
    return GLASS


S = fly.Fly(
    VOX=0.0028, PIVOT=(24.0, 0.0, 20.0),
    SIDES=6, SIDES_FAR=4,
    BODY=[(12.3, 15.6, 1.8, 1.35), (16.4, 15.4, 1.7, 1.65), (20.0, 15.1, 1.15, 1.1), (25.0, 15.0, 0.85, 0.8)],
    BODY_FAR=(0, 1, 2, 3),
    NOSE=(24.0, 15.5, 11.2), TAIL=(24.0, 15.0, 27.4),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(11.2, 13.0), EYE_HW=1.8, EYE_Y0=15.2,
    ANTENNA=[(24.8, 16.2, 11.78), (28.2, 18.0, 3.4)],
    ANT_W=0.8, ANT_CLUB=1.7, ANT_CLUB_AT=0.84, ANT_TH=0.4, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=15.3, th=0.45, inset=0.80, inset_far=0.78,
            rim=[(25.0, 13.8), (32.0, 12.4), (39.0, 12.0), (43.6, 14.2), (43.8, 18.0), (40.0, 20.8), (25.2, 20.0)],
            rim_far=[(25.0, 13.8), (39.0, 12.0), (43.8, 16.0), (40.0, 20.8), (25.2, 20.0)],
        ),
        "hind": dict(
            y=14.7, th=0.45, inset=0.78,
            rim=[(25.2, 20.3), (33.0, 20.4), (37.2, 22.5), (38.2, 25.5), (36.2, 28.6), (30.0, 28.6), (26.4, 25.5)],
            rim_far=[(25.2, 20.3), (37.2, 22.5), (37.4, 27.0), (30.0, 28.6), (26.4, 25.5)],
        ),
    },
    JOINT_R=(25.5, 15.0, 17.0),
    BODY_JOINT=(24.0, 15.4, 16.4),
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

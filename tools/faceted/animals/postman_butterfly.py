"""Postman butterfly (Heliconius melpomene), no sheet: built on _butterfly.py
from the voxel postman_butterfly's own ops, at its size and place in its grid.

Black wings; across each forewing a broad crimson band (red above, a duller
red below); below, a yellow bar along the front of the hindwing, red rays at
the hindwing's base and white spots toward the forewing's tip (the entry's
colours and its voxel layout). Clubbed antennae. One bone per wing, as the
library rig has it (body, wing_l, wing_r; plan bird).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "postman_butterfly"
TITLE = "Postman butterfly"
GAME_CREATURE = "postman_butterfly"
REFS = {}

BLACK = rgb(20, 17, 24)
RED = rgb(214, 24, 40)
RED_U = rgb(190, 46, 48)
YELLOW = rgb(238, 206, 56)
WHITE = rgb(238, 234, 218)
BODY = rgb(26, 20, 22)
EYE = rgb(150, 105, 56)
ACCENTS = [EYE, RED, YELLOW]

BAND = (35.0, 41.0)  # the forewing's red band, x on the right wing


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if BAND[0] < u < BAND[1]:
            return RED if top else RED_U
        if not top and u > 43.0 and 14.0 < z < 20.5:
            return WHITE
        return BLACK
    if not top:
        if z < 24.2:
            return YELLOW
        if u < 31.8:
            return RED_U
    return BLACK


S = fly.Fly(
    VOX=0.003, PIVOT=(26.0, 0.0, 20.0),
    SIDES=6, SIDES_FAR=4,
    # (z, y centre, half-width, half-height): head with the eyes, neck,
    # thorax, abdomen
    BODY=[(12.0, 15.7, 1.9, 1.45), (14.2, 15.5, 1.4, 1.4), (17.0, 15.5, 1.95, 1.9),
          (21.0, 15.2, 1.3, 1.25), (28.0, 15.1, 1.0, 0.95)],
    BODY_FAR=(0, 2, 3, 4),
    NOSE=(26.0, 15.6, 10.8), TAIL=(26.0, 15.1, 32.0),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(10.9, 12.9), EYE_HW=1.9, EYE_Y0=15.3,
    ANTENNA=[(26.8, 16.3, 11.56), (30.8, 18.3, 1.5)],
    ANT_W=0.8, ANT_CLUB=1.9, ANT_CLUB_AT=0.84, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=15.3, th=0.5,
            rim=[(27.0, 14.6), (30.0, 13.0), (35.0, 12.0), (41.0, 12.0), (45.3, 13.2), (47.2, 15.5),
                 (47.2, 19.8), (45.6, 22.0), (40.5, 22.4), (35.0, 22.4), (27.0, 21.6)],
            extra=[(35.0, 17.2), (41.0, 17.0)],
            rim_far=[(27.0, 14.6), (35.0, 12.0), (41.0, 12.0), (47.2, 15.5), (47.2, 19.8), (40.5, 22.4),
                     (35.0, 22.4), (27.0, 21.6)],
            extra_far=[(35.0, 17.2), (41.0, 17.0)],
        ),
        "hind": dict(
            y=14.7, th=0.5,
            rim=[(27.0, 21.5), (33.0, 21.4), (39.5, 21.8), (41.5, 23.8), (42.2, 26.0), (41.2, 28.6),
                 (38.5, 30.8), (33.5, 31.0), (30.0, 29.6), (28.0, 27.0), (27.2, 24.5)],
            extra=[(31.6, 24.6), (36.5, 24.8), (40.4, 24.5)],
            rim_far=[(27.0, 21.5), (39.5, 21.8), (42.2, 26.0), (38.5, 30.8), (33.5, 31.0), (28.0, 27.0),
                     (27.2, 24.5)],
            extra_far=[(34.5, 25.5)],
        ),
    },
    JOINT_R=(27.5, 15.0, 18.0),  # the library rig's wing_r
    BODY_JOINT=(26.0, 15.5, 17.0),
    wing_colour=wing_colour,
)

TAGS = []
JOINTS = {}
BONES = [("body", None, tuple(S.rel(S.BODY_JOINT) * S.VOX), 0.0),
         ("wing_l", "body", tuple(S.rel(S.JOINT_R) * S.VOX * np.array([-1, 1, 1])), 0.0),
         ("wing_r", "body", tuple(S.rel(S.JOINT_R) * S.VOX), 0.0)]
HEAD_FOCUS = tuple(S.rel((26.0, 15.6, 12.0)) * S.VOX)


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

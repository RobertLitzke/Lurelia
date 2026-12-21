"""Blue morpho, no sheet: built on _butterfly.py from the voxel morpho's ops,
at its size and place in its grid.

Metallic blue above inside black borders; brown below with a dark spot on each
wing (the entry's colours; its blue's glow, 0.35, goes on through `glow`).
Clubbed antennae. The library entry had no rig, and the game draws a mesh only
for a rigged creature (worldmodels.rs), so it was given the other butterflies'
rig (body, wing_l, wing_r; plan bird) with joints at its voxel wings' roots,
and its voxel ops were tagged with their parts.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

from _form import nearest_glow  # noqa: E402

NAME = "morpho"
TITLE = "Blue morpho"
GAME_CREATURE = "morpho"
REFS = {}

BLUE = rgb(18, 70, 245)
EDGE = rgb(14, 14, 22)
UNDER = rgb(104, 70, 44)
SPOT = rgb(44, 28, 20)
BODY = rgb(40, 28, 22)
EYE = rgb(150, 120, 60)
ACCENTS = [EYE, BLUE]
HEAD_AT = (16.0, 17.7, 10.0)
SPOTS = {"fore": (25.95, 13.28), "hind": (21.8, 19.4)}
glow = nearest_glow({"blue": BLUE, "edge": EDGE, "under": UNDER, "spot": SPOT, "body": BODY, "eye": EYE}, {"blue": 0.35})


def wing_colour(wing, c, band, top, level):
    u, z = c
    if top:
        return EDGE if band else BLUE
    sx, sz = SPOTS[wing]
    if not band and level == 0 and (u - sx) ** 2 + (z - sz) ** 2 < 1.5 ** 2:
        return SPOT
    return UNDER


S = fly.Fly(
    VOX=0.006, PIVOT=(16.0, 0.0, 16.0),
    SIDES=4, SIDES_FAR=4,
    BODY=[(9.6, 17.8, 1.9, 1.5), (12.4, 17.6, 1.4, 1.8), (16.0, 17.5, 1.1, 1.5), (20.5, 17.5, 0.8, 1.0)],
    BODY_FAR=(0, 1, 3),
    NOSE=(16.0, 17.7, 8.5), TAIL=(16.0, 17.5, 22.6),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(8.4, 10.3), EYE_HW=1.9, EYE_Y0=17.4,
    ANTENNA=[(16.7, 18.7, 9.0), (18.9, 19.9, 2.9)],
    ANT_W=0.8, ANT_CLUB=1.9, ANT_CLUB_AT=0.8, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=17.2, th=0.4, inset=0.78, inset_far=0.76,
            rim=[(16.8, 11.4), (24.0, 10.2), (28.4, 10.0), (30.2, 12.2), (25.6, 17.6), (17.0, 17.2)],
            rim_far=[(16.8, 11.4), (28.4, 10.0), (30.2, 12.2), (25.6, 17.6), (17.0, 17.2)],
        ),
        "hind": dict(
            y=16.8, th=0.4, inset=0.76,
            rim=[(17.0, 16.6), (24.0, 17.0), (25.4, 20.4), (22.2, 23.6), (17.4, 22.0)],
            rim_far=[(17.0, 16.6), (24.0, 17.0), (25.4, 20.4), (22.2, 23.6), (17.4, 22.0)],
        ),
    },
    JOINT_R=(17.5, 17.0, 15.5),  # library/creatures/morpho.json's new rig
    BODY_JOINT=(16.0, 17.6, 12.4),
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

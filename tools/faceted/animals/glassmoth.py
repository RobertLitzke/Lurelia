"""Glassmoth, no sheet: built on _butterfly.py from the voxel glassmoth's ops,
at its size and place in its grid.

A furry violet body, feathered antennae, and four glowing wings in the entry's
`wing` colour with its glow (1.8, through `glow`, as the rime wolf). The
lantern coat recolours it in game as it does the voxel moth: the coat is a fit
from the entry's two colours, so the mesh keeps to them. Apollo and icewing
(`like` glassmoth) are forms of this module (apollo.py, icewing.py).

The library entry had no rig, and the game draws a mesh only for a rigged
creature (worldmodels.rs), so it was given the other butterflies' rig (body,
wing_l, wing_r; plan bird) with joints at its voxel wings' roots, and its
voxel ops were tagged with their parts. 81 triangles near, as the voxel moth.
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

NAME = "glassmoth"
TITLE = "Glassmoth"
GAME_CREATURE = "glassmoth"
REFS = {}

BODY = rgb(60, 40, 90)       # mothbody
WING = rgb(170, 120, 255)    # glows 1.8 (the entry's fourth value)
EYE = BODY * 0.55
ACCENTS = [EYE]
HEAD_AT = (16.0, 16.2, 13.0)
WING_GLOW = 1.8
glow = nearest_glow({"body": BODY, "wing": WING, "eye": EYE}, {"wing": WING_GLOW})


def wing_colour(wing, c, band, top, level):
    u, z = c
    # the faces at the root a little darker, toward the body, so the glowing
    # panels read as wings on a furry moth
    return WING * (0.86 if u < 18.2 else 1.0) * (1.0 if top else 0.92)


S = fly.Fly(
    VOX=0.025, PIVOT=(16.0, 0.0, 16.0),
    SIDES=4, SIDES_FAR=4,
    BODY=[(13.0, 16.2, 1.1, 1.0), (15.0, 16.1, 1.0, 0.95), (17.6, 16.0, 0.85, 0.85)],
    BODY_FAR=(0, 2),
    NOSE=(16.0, 16.2, 11.9), TAIL=(16.0, 16.0, 19.6),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(11.9, 13.6), EYE_HW=1.1, EYE_Y0=16.0,
    ANTENNA=[(16.4, 16.9, 12.4), (18.8, 18.8, 10.0)],
    ANT_W=0.3, ANT_CLUB=1.0, ANT_CLUB_AT=0.5, ANT_TH=0.2, ANT_KIND="feather", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=16.6, th=0.3, centre=(19.6, 14.8),
            rim=[(16.6, 13.4), (20.0, 12.8), (23.2, 13.6), (22.6, 16.2), (16.7, 16.8)],
            rim_far=[(16.6, 13.4), (23.2, 13.6), (22.6, 16.2), (16.7, 16.8)], extra_far=[],
        ),
        "hind": dict(
            y=16.4, th=0.3, centre=(19.0, 18.2),
            rim=[(16.6, 16.4), (20.2, 16.5), (22.2, 17.8), (20.6, 20.1), (16.8, 19.6)],
            rim_far=[(16.6, 16.4), (22.2, 17.8), (20.6, 20.1), (16.8, 19.6)], extra_far=[],
        ),
    },
    JOINT_R=(17.0, 16.5, 16.0),  # library/creatures/glassmoth.json's new rig
    BODY_JOINT=(16.0, 16.0, 16.0),
    wing_colour=wing_colour,
)
for w in S.WINGS.values():
    w.setdefault("extra", [w["centre"]])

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

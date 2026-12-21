"""King swallowtail (Heraclides thoas), no sheet: built on _butterfly.py from the
voxel king_swallowtail's ops, at its size and place in its grid.

Black wings above, crossed by a broad yellow band that runs from the middle of
the forewing's front edge back to the hindwing's root; a yellow spot near the
forewing's back corner and a row of them along the hindwing's margin; an
orange spot low on the hindwing's inner edge; a tail behind each hindwing,
yellow at the tip. Below, cream in the band's place, sand elsewhere, with a
brown bar along the band's outer edge and brown at the forewing's tip (the
entry's colours and its voxel layout). Clubbed antennae. One bone per wing,
as the library rig has it (body, wing_l, wing_r; plan bird).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "king_swallowtail"
TITLE = "King swallowtail"
GAME_CREATURE = "king_swallowtail"
SCALE = 1.0  # built at the voxel model's size (VOX below)
REFS = {}

BLACK = rgb(22, 18, 16)
YELLOW = rgb(250, 214, 36)
ORANGE = rgb(236, 112, 28)
CREAM = rgb(238, 214, 120)
SAND = rgb(214, 176, 84)
BROWN = rgb(88, 56, 30)
BODY = rgb(34, 26, 18)
EYE = rgb(70, 46, 26)
ACCENTS = [YELLOW, ORANGE]

HEAD_AT = (20.0, 17.7, 10.6)
# the yellow band: s, the signed distance across a line from the forewing's
# front edge (29.5, 6) back to the hindwing's root, between BAND[0] and BAND[1]
BAND = (-2.4, 1.2)
# margin spots (u, z): faces centred within SPOT_R of one are yellow
SPOTS = [(32.7, 13.4), (31.0, 16.4), (31.6, 19.3), (30.2, 21.4), (28.2, 22.5)]
SPOT_R = 0.95
ORANGE_AT = (21.9, 21.6)


def band_s(u, z):
    return (u - 29.5) * 0.838 + (z - 6.0) * 0.546


def near(u, z, pts, r):
    return any((u - a) ** 2 + (z - b) ** 2 < r * r for a, b in pts)


def wing_colour(wing, c, band, top, level):
    u, z = c
    s = band_s(u, z)
    if wing == "hind" and z > 24.6:
        return YELLOW if top and z > 27.0 else (CREAM if not top else BLACK)  # the tail, yellow-tipped
    if wing == "hind" and (u - ORANGE_AT[0]) ** 2 + (z - ORANGE_AT[1]) ** 2 < 1.3 ** 2:
        return ORANGE
    if top:
        if BAND[0] < s < BAND[1] and not (wing == "hind" and z > 20.0):
            return YELLOW
        if level == 0 and near(u, z, SPOTS, SPOT_R):
            return YELLOW
        return BLACK
    if BAND[0] < s < BAND[1]:
        return CREAM
    if BAND[1] <= s < 3.2 or (wing == "fore" and u > 34.0):
        return BROWN
    if level == 0 and near(u, z, SPOTS, SPOT_R):
        return CREAM
    return SAND


S = fly.Fly(
    VOX=0.009, PIVOT=(20.0, 0.0, 20.0),
    SIDES=4, SIDES_FAR=4,
    # (z, y centre, half-width, half-height): head with the eyes, thorax,
    # abdomen (the voxel ellipsoids)
    BODY=[(10.2, 17.8, 1.9, 1.5), (13.0, 17.6, 1.4, 1.8), (16.6, 17.5, 1.1, 1.5), (20.4, 17.5, 0.8, 1.0)],
    BODY_FAR=(0, 1, 3),
    NOSE=(20.0, 17.7, 9.1), TAIL=(20.0, 17.5, 22.5),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(9.0, 10.9), EYE_HW=1.9, EYE_Y0=17.4,
    ANTENNA=[(20.7, 18.7, 9.6), (22.9, 19.9, 3.5)],
    ANT_W=0.8, ANT_CLUB=1.9, ANT_CLUB_AT=0.82, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=17.25, th=0.5,
            rim=[(21.4, 9.6), (22.2, 8.0), (24.0, 6.9), (27.0, 6.0), (33.0, 6.0), (35.2, 7.4), (36.0, 9.2),
                 (35.6, 11.4), (34.2, 13.0), (31.8, 14.6), (21.4, 14.4)],
            extra=[(29.0, 9.0), (26.7, 12.5), (25.0, 8.5), (22.7, 12.0),  # the band's edges
                   (33.6, 12.0), (31.4, 13.3), (32.6, 10.6)],
            rim_far=[(21.4, 9.6), (24.0, 6.9), (27.0, 6.0), (33.0, 6.0), (36.0, 9.2), (34.2, 13.0),
                     (31.8, 14.6), (21.4, 14.4)],
            extra_far=[(29.0, 9.0), (25.0, 8.5), (25.4, 12.6)],
        ),
        "hind": dict(
            y=16.75, th=0.5,
            rim=[(21.4, 14.0), (31.0, 14.4), (31.6, 16.2), (32.2, 18.2), (32.0, 20.4), (30.4, 21.8),
                 (28.6, 22.8), (26.8, 23.2), (26.2, 25.0), (26.0, 29.6), (25.0, 30.0), (24.0, 29.4),
                 (24.0, 24.0), (22.4, 23.0), (21.4, 21.6)],
            extra=[(24.4, 16.0), (22.6, 19.0),  # the band's outer edge
                   (29.6, 16.6), (30.2, 19.4), (29.0, 21.0), (27.2, 21.6),  # in from the margin spots
                   (22.9, 21.3), (25.0, 24.8)],
            rim_far=[(21.4, 14.0), (31.0, 14.4), (32.2, 18.2), (30.4, 21.8), (26.8, 23.2), (26.0, 29.6),
                     (24.0, 29.4), (24.0, 24.0), (21.4, 21.6)],
            extra_far=[(24.4, 16.0), (27.0, 19.6)],
        ),
    },
    JOINT_R=(21.5, 17.0, 14.5),  # the library rig's wing_r
    BODY_JOINT=(20.0, 17.6, 13.0),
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

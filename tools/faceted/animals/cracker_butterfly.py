"""Cracker butterfly (Hamadryas), no sheet: built on _butterfly.py from the voxel
cracker_butterfly's ops, at its size and place in its grid.

Above, the wings are mottled grey, white and pale blue like lichen on bark:
a white band along the forewing's front, broad at the root and narrowing out
to the tip, dark blotches across the forewing's middle, a pale blue bar and
a white inner margin on the hindwing, a ringed eyespot in its middle and two
small ringed eyespots on its lower margin. Below, bark brown with a paler
cross of lighter bark and darker patches, the marginal eyespots showing
through (the entry's colours and its voxel layout). Clubbed antennae. One bone
per wing, as the library rig has it (body, wing_l, wing_r; plan bird).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import hash3, rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "cracker_butterfly"
TITLE = "Cracker butterfly"
GAME_CREATURE = "cracker_butterfly"
SCALE = 1.0  # built at the voxel model's size (VOX below)
REFS = {}

ASH = rgb(132, 134, 138)
ASH_L = rgb(160, 162, 166)  # the mottle's lighter grey, between ash and white
WHITE = rgb(226, 226, 222)
PBLUE = rgb(150, 176, 200)
DARK = rgb(54, 52, 56)
RING = rgb(222, 210, 186)
SPOT = rgb(40, 34, 38)
BARK = rgb(118, 106, 94)
BARK_P = rgb(168, 160, 146)
BARK_D = rgb(78, 68, 60)
BODY = rgb(70, 62, 58)
EYE = rgb(40, 34, 34)
ACCENTS = [SPOT, RING, PBLUE]

HEAD_AT = (22.0, 17.7, 10.6)
# hindwing eyespots (u, z, radius of the dark centre): one in the middle of
# the wing, two on its lower margin
EYESPOTS = [(34.2, 18.9, 1.0), (27.6, 22.9, 0.75), (30.6, 22.6, 0.75)]
# the forewing's dark blotches above (u, z, radius)
BLOTS = [(31.4, 7.9, 1.5), (34.6, 10.3, 1.7), (29.8, 13.0, 1.6)]


def spot_pts(u, z, r):
    """Three points round a spot's centre, so one face is the dark centre."""
    return [(u - r, z - 0.55 * r), (u + r, z - 0.55 * r), (u, z + r)]


def eyespot(u, z):
    """'spot', 'ring' or None for a face centred at (u, z)."""
    for su, sz, r in EYESPOTS:
        d2 = (u - su) ** 2 + (z - sz) ** 2
        if d2 < (0.55 * r) ** 2 * 1.6:
            return "spot"
        if d2 < (1.9 * r) ** 2:
            return "ring"
    return None


def mottle(u, z, top):
    h = hash3(np.array([u * 0.61, z * 0.73, 3.0 if top else -3.0]))
    return h


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if top:
            # the white band: broad at the root, narrowing out along the front
            if z - 4.0 < max(1.7, 5.6 - 0.6 * (u - 24.0)):
                return WHITE
            if u < 25.4 and 8.0 < z < 11.0:
                return PBLUE
            for bu, bz, r in BLOTS:
                if (u - bu) ** 2 + (z - bz) ** 2 < r * r:
                    return DARK
            if u > 40.2:
                return DARK
            return ASH_L if mottle(u, z, top) > 0.45 else ASH
        # below: lighter bark across the middle, darker at the tip and the back
        if u > 38.6 or (z > 12.6 and u < 29.0):
            return BARK_D
        if ((u - 31.0) / 5.5) ** 2 + ((z - 8.6) / 3.4) ** 2 < 1.0:
            return BARK_P
        return BARK
    e = eyespot(u, z) if level == 0 else None
    if e == "spot":
        return SPOT
    if top:
        if e == "ring":
            return RING
        if u < 24.9:
            return WHITE  # the inner margin
        if z > 23.6:
            return DARK  # the lower edge
        if 17.6 < z < 19.6 and u < 31.6:
            return PBLUE
        if 19.8 < z < 22.0 and u < 34.0:
            return WHITE
        return ASH_L if mottle(u, z, top) > 0.5 else ASH
    if e == "ring":
        return RING
    if 15.8 < z < 20.4 and 27.5 < u < 34.5:
        return BARK_D
    if u < 25.0 or z > 23.4:
        return BARK_P
    return BARK


S = fly.Fly(
    VOX=0.004, PIVOT=(22.0, 0.0, 20.0),
    SIDES=4, SIDES_FAR=4,
    # (z, y centre, half-width, half-height): head with the eyes, thorax,
    # abdomen (the voxel ellipsoids)
    BODY=[(10.2, 17.8, 1.9, 1.5), (13.0, 17.6, 1.4, 1.8), (16.6, 17.5, 1.1, 1.5), (20.4, 17.5, 0.8, 1.0)],
    BODY_FAR=(0, 1, 3),
    NOSE=(22.0, 17.7, 9.1), TAIL=(22.0, 17.5, 22.5),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(9.0, 10.9), EYE_HW=1.9, EYE_Y0=17.4,
    ANTENNA=[(22.7, 18.7, 9.6), (24.9, 19.9, 3.5)],
    ANT_W=0.8, ANT_CLUB=1.9, ANT_CLUB_AT=0.82, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=17.25, th=0.5,
            rim=[(23.4, 8.4), (24.4, 6.6), (26.2, 5.0), (29.0, 4.0), (35.0, 3.9), (38.6, 4.7), (40.6, 6.4),
                 (41.3, 8.6), (41.1, 11.8), (39.8, 13.9), (37.4, 14.9), (30.0, 14.6), (23.4, 14.4)],
            extra=[(26.2, 8.6), (29.6, 6.6), (33.4, 5.9),  # the white band's inner edge
                   (31.4, 9.4), (34.6, 8.6), (36.4, 11.2), (33.0, 11.6), (28.6, 12.0)],
            rim_far=[(23.4, 8.4), (26.2, 5.0), (35.0, 3.9), (40.6, 6.4), (41.2, 10.2), (39.8, 13.9),
                     (37.4, 14.9), (23.4, 14.4)],
            extra_far=[(28.0, 7.6), (33.0, 9.6), (28.6, 12.0)],
        ),
        "hind": dict(
            y=16.75, th=0.5,
            rim=[(23.4, 14.2), (30.0, 14.3), (36.6, 14.6), (37.6, 16.6), (37.7, 19.8), (36.6, 21.9),
                 (34.4, 23.6), (31.0, 25.0), (27.0, 25.0), (24.4, 24.0), (23.4, 22.4)],
            extra=[p for e in EYESPOTS for p in spot_pts(*e)]
            + [(24.9, 17.4), (24.9, 21.0), (31.6, 17.6), (31.6, 19.6), (28.0, 19.8), (33.6, 21.4)],
            rim_far=[(23.4, 14.2), (36.6, 14.6), (37.7, 19.8), (34.4, 23.6), (31.0, 25.0), (27.0, 25.0),
                     (23.4, 22.4)],
            extra_far=[(28.0, 18.6), (33.0, 20.4)],
        ),
    },
    JOINT_R=(23.5, 17.0, 14.5),  # the library rig's wing_r
    BODY_JOINT=(22.0, 17.6, 13.0),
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

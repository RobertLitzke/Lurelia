"""Giant morpho, no sheet: the blue morpho (morpho.py) at about 1 m across the
wings, built on _butterfly.py from the voxel giant_morpho's ops, at its size
and place in its grid.

It is morpho.py's look on the giant's own outline (its voxel wings are not the
morpho's scaled up: a forewing raked forward with a long outer margin, a
rounder hindwing): metallic blue above inside a black border round the whole
forewing and the hindwing's outer margin, lighter blue sheen on some faces;
brown below with a pale border, a pale-centred dark eyespot on each wing. Its
colours are morpho.py's plus the entry's second shades (blue2, edge2, pale,
spot2); both blues glow 0.35 as the entry has them. Clubbed antennae. One bone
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
import morpho  # noqa: E402
from _form import nearest_glow  # noqa: E402

NAME = "giant_morpho"
TITLE = "Giant morpho"
GAME_CREATURE = "giant_morpho"
SCALE = 1.0  # built at the voxel model's size (VOX below)
REFS = {}

BLUE, EDGE, UNDER, SPOT, BODY, EYE = morpho.BLUE, morpho.EDGE, morpho.UNDER, morpho.SPOT, morpho.BODY, morpho.EYE
BLUE2 = rgb(40, 120, 255)
EDGE2 = rgb(70, 74, 96)
UNDER2 = rgb(124, 84, 52)
PALE = rgb(170, 136, 100)
SPOT2 = rgb(200, 170, 110)
ACCENTS = [EYE, BLUE, SPOT2]
glow = nearest_glow({"blue": BLUE, "blue2": BLUE2, "edge": EDGE, "edge2": EDGE2, "under": UNDER,
                     "under2": UNDER2, "pale": PALE, "spot": SPOT, "spot2": SPOT2, "body": BODY, "eye": EYE},
                    {"blue": 0.35, "blue2": 0.35})

HEAD_AT = (30.0, 17.7, 15.6)
# the underside's eyespots (u, z, r): a pale centre face in a dark ring
EYESPOTS = {"fore": (37.2, 16.0, 1.4), "hind": (37.4, 26.8, 1.5)}


def spot_pts(u, z, r):
    return [(u - r, z - 0.55 * r), (u + r, z - 0.55 * r), (u, z + r)]


def wing_colour(wing, c, band, top, level):
    u, z = c
    h = hash3(np.array([u * 0.53, z * 0.71, 5.0 if top else -5.0]))
    # the forewing's back edge and root carry no border: the blue (brown
    # below) runs on into the hindwing's
    inner = wing == "fore" and (u < 32.6 or (z > 19.0 and u < 47.5))
    if top:
        if band and not inner and (wing == "fore" or u > 41.0 or z > 31.0):
            # the black border, with the grey-blue submarginal marks on the
            # outer margins
            return EDGE2 if (h > 0.55 and u > 44.0) else EDGE
        return BLUE2 if h > 0.72 else BLUE
    su, sz, r = EYESPOTS[wing]
    d2 = (u - su) ** 2 + (z - sz) ** 2
    if not band and level == 0:
        if d2 < (0.62 * r) ** 2:
            return SPOT2
        if d2 < (2.2 * r) ** 2:
            return SPOT
    if band:
        return PALE if (u > 40.0 or z > 30.0) and not inner else UNDER
    return UNDER2 if h > 0.45 else UNDER


S = fly.Fly(
    VOX=0.02, PIVOT=(30.0, 0.0, 23.0),
    SIDES=4, SIDES_FAR=4,
    # (z, y centre, half-width, half-height): head with the eyes, thorax,
    # abdomen (the voxel ellipsoids, the butterflies' own)
    BODY=[(15.2, 17.8, 1.9, 1.5), (18.0, 17.6, 1.4, 1.8), (21.6, 17.5, 1.1, 1.5), (25.4, 17.5, 0.8, 1.0)],
    BODY_FAR=(0, 1, 3),
    NOSE=(30.0, 17.7, 14.1), TAIL=(30.0, 17.5, 27.5),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(14.0, 15.9), EYE_HW=1.9, EYE_Y0=17.4,
    ANTENNA=[(30.7, 18.7, 14.6), (32.9, 19.9, 8.5)],
    ANT_W=0.8, ANT_CLUB=1.9, ANT_CLUB_AT=0.8, ANT_TH=0.45, ANT_KIND="club", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=17.25, th=0.4, inset=0.80, inset_far=0.78,
            rim=[(31.4, 13.4), (33.6, 10.6), (36.0, 8.6), (39.0, 7.0), (42.0, 6.0), (48.6, 6.0), (51.4, 7.2),
                 (53.4, 9.0), (54.6, 11.6), (55.0, 13.4), (54.2, 15.4), (53.2, 17.6), (51.4, 19.2),
                 (49.0, 20.4), (31.4, 20.6)],
            centre=(43.0, 13.4),
            extra=spot_pts(*EYESPOTS["fore"]),
            rim_far=[(31.4, 13.4), (36.0, 8.6), (42.0, 6.0), (48.6, 6.0), (53.4, 9.0), (55.0, 13.4),
                     (53.2, 17.6), (49.0, 20.4), (31.4, 20.6)],
        ),
        "hind": dict(
            y=16.75, th=0.4, inset=0.80, inset_far=0.78,
            rim=[(31.4, 20.2), (47.0, 20.4), (48.4, 21.8), (49.2, 23.4), (50.0, 26.0), (49.4, 28.6),
                 (48.4, 30.6), (46.6, 32.0), (43.2, 33.6), (36.0, 33.8), (33.2, 32.6), (31.4, 30.6)],
            centre=(39.6, 26.6),
            extra=spot_pts(*EYESPOTS["hind"]),
            rim_far=[(31.4, 20.2), (47.0, 20.4), (49.2, 23.4), (49.4, 28.6), (46.6, 32.0), (43.2, 33.6),
                     (36.0, 33.8), (31.4, 30.6)],
        ),
    },
    JOINT_R=(31.5, 17.0, 19.5),  # the library rig's wing_r
    BODY_JOINT=(30.0, 17.6, 18.0),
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

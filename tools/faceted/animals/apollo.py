"""Apollo butterfly, a form of the glassmoth module (library apollo is `like`
glassmoth at scale 1.2, so the same grid at a 0.03 m voxel).

Chalk-white wings with a grey glassy margin at the forewing's tip, a black
spot on each forewing and a red spot on each hindwing, a dark furry body and
clubbed antennae (the entry's notes and colours). No glow: the entry's wing
colour has no fourth value. Built through _form.swapped with its own tables.
"""
import copy
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _form  # noqa: E402
import glassmoth as base  # noqa: E402

NAME = "apollo"
TITLE = "Apollo butterfly"
GAME_CREATURE = "apollo"
REFS = {}

BODY = rgb(40, 38, 40)
WHITE = rgb(242, 240, 232)
GREY = rgb(178, 178, 176)
BLACK = rgb(28, 26, 28)
RED = rgb(200, 34, 36)
EYE = BODY * 0.6
ACCENTS = [BLACK, RED]
SPOT_F = (20.3, 14.5)
SPOT_H = (19.3, 17.9)


def wing_colour(wing, c, band, top, level):
    u, z = c
    if wing == "fore":
        if u > 21.9:
            return GREY
        if level == 0 and (u - SPOT_F[0]) ** 2 + (z - SPOT_F[1]) ** 2 < 1.3 ** 2:
            return BLACK
        return WHITE
    if level == 0 and (u - SPOT_H[0]) ** 2 + (z - SPOT_H[1]) ** 2 < 1.2 ** 2:
        return RED
    return WHITE


S = copy.copy(base.S)
S.VOX = 0.03
S.BODY_COL, S.EYE, S.ANT_COL = BODY, EYE, BODY
S.ANT_KIND, S.ANT_W, S.ANT_CLUB, S.ANT_CLUB_AT, S.ANT_TH = "club", 0.3, 0.7, 0.8, 0.18
S.ANTENNA = [(16.4, 16.9, 12.4), (18.2, 18.2, 10.4)]
S.WINGS = {
    "fore": dict(
        y=16.6, th=0.3,
        rim=[(16.6, 13.4), (19.8, 12.8), (23.0, 13.4), (22.8, 15.6), (20.2, 16.6), (16.7, 16.8)],
        extra=[SPOT_F],
        rim_far=[(16.6, 13.4), (23.0, 13.4), (22.8, 15.6), (16.7, 16.8)], extra_far=[],
    ),
    "hind": dict(
        y=16.4, th=0.3,
        rim=[(16.6, 16.4), (20.2, 16.5), (22.2, 17.8), (20.6, 20.1), (16.8, 19.6)],
        extra=[SPOT_H],
        rim_far=[(16.6, 16.4), (22.2, 17.8), (20.6, 20.1), (16.8, 19.6)], extra_far=[],
    ),
}
S.wing_colour = wing_colour

TAGS = []
JOINTS = {}
BONES = [(b, p, tuple(np.array(j) * S.VOX / base.S.VOX), L) for b, p, j, L in base.BONES]
HEAD_FOCUS = tuple(S.rel(base.HEAD_AT) * S.VOX)


def build(level=0, head_turn=0.0, rest=False):
    V, T, C = _form.swapped(base, {"S": S}, base.build, level)
    TAGS[:] = base.TAGS
    JOINTS.clear()
    JOINTS.update(base.JOINTS)
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

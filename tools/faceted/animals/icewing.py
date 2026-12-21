"""Icewing, a form of the glassmoth module (library icewing is `like`
glassmoth, the same grid and voxel).

A moth with clear blue wings like slivers of ice: the forewings drawn longer
and pointed, every wing's facets in two icy blues, the paler ones lit, all
glowing faintly (the entry's 1.0); a slate-blue body and feathered antennae.
Built through _form.swapped with its own tables.
"""
import copy
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb, hash3  # noqa: E402
import _form  # noqa: E402
from _form import nearest_glow  # noqa: E402
import glassmoth as base  # noqa: E402

NAME = "icewing"
TITLE = "Icewing"
GAME_CREATURE = "icewing"
REFS = {}

BODY = rgb(70, 92, 132)
WING = rgb(150, 210, 255)
PALE = rgb(206, 236, 255)
EYE = BODY * 0.55
ACCENTS = [EYE]
glow = nearest_glow({"body": BODY, "wing": WING, "pale": PALE, "eye": EYE}, {"wing": 1.0, "pale": 1.0})


def wing_colour(wing, c, band, top, level):
    h = hash3(np.array([c[0], c[1], 1.0]) * 2.37)
    return PALE if h > 0.15 else WING


S = copy.copy(base.S)
S.BODY_COL, S.EYE, S.ANT_COL = BODY, EYE, BODY
S.WINGS = {
    "fore": dict(
        y=16.6, th=0.3, centre=(19.4, 14.6),
        rim=[(16.6, 13.4), (20.4, 12.6), (22.9, 13.0), (21.6, 15.4), (16.7, 16.6)],
        extra=[(19.4, 14.6)],
        rim_far=[(16.6, 13.4), (22.9, 13.0), (21.6, 15.4), (16.7, 16.6)], extra_far=[],
    ),
    "hind": dict(
        y=16.4, th=0.3, centre=(18.8, 18.0),
        rim=[(16.6, 16.2), (20.6, 16.6), (21.8, 18.4), (19.0, 20.2), (16.8, 19.4)],
        extra=[(18.8, 18.0)],
        rim_far=[(16.6, 16.2), (21.8, 18.4), (19.0, 20.2), (16.8, 19.4)], extra_far=[],
    ),
}
S.wing_colour = wing_colour

TAGS = []
JOINTS = {}
BONES = base.BONES
HEAD_FOCUS = base.HEAD_FOCUS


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

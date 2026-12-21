"""White witch (Thysania agrippina), no sheet: built on _butterfly.py from the
voxel white_witch_moth's ops, at its size and place in its grid.

Very broad flat wings, pale grey-white, crossed by fine dark zigzag lines (two
across each forewing, one across each hindwing, lined up so they run on
across both wings when spread), greyer at the outer edges and with a dark mark
at each forewing tip; the underside the same in the entry's warmer second
shades. A pale furry body and thin feathered antennae, as a moth's. One bone
per wing, as the library rig has it (body, wing_l, wing_r; plan bird).

A zigzag line is two rows of points a little apart, each row zigzagging; the
thin strip of faces between them is painted dark (faces whose centre lies
within ZIG_W of the strip's middle line).
"""
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
sys.path.insert(0, HERE)
from kit import rgb  # noqa: E402
import _butterfly as fly  # noqa: E402

NAME = "white_witch_moth"
TITLE = "White witch moth"
GAME_CREATURE = "white_witch_moth"
SCALE = 1.0  # built at the voxel model's size (VOX below)
REFS = {}

PALE = rgb(222, 220, 212)
GREY = rgb(176, 172, 166)
ZIG = rgb(88, 84, 84)
PALE2 = rgb(206, 198, 184)
GREY2 = rgb(160, 150, 138)
ZIG2 = rgb(104, 94, 86)
BODY = rgb(190, 184, 174)
EYE = rgb(30, 26, 26)
ACCENTS = [ZIG, EYE]

HEAD_AT = (20.0, 17.7, 9.2)
# zigzag lines, (start, end) in (u, z) on the right wing, and how many teeth
# (each tooth costs about 32 triangles near; these fit the budget of 330)
LINES = {
    "fore": [((31.4, 4.6), (28.6, 13.8), 2), ((25.6, 5.4), (24.2, 13.8), 1)],
    "hind": [((29.2, 14.8), (26.4, 22.6), 2)],
}
TOOTH = 0.55   # each row's zig, either side of the line
GAP = 0.75     # between the two rows
ZIG_W = 0.34
TIP = (35.0, 7.2, 1.9)  # the dark mark at the forewing's tip (u, z, radius)


def _frame(a, b):
    a, b = np.array(a, float), np.array(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    n = np.array([d[1], -d[0]])
    if n[0] < 0:  # the second row lies outward
        n = -n
    return a, b, d, n


def zig_rows(a, b, k):
    """The two rows of points for a zigzag line with k teeth."""
    a, b, d, n = _frame(a, b)
    pts = []
    for i in range(2 * k + 1):
        p = a + (b - a) * i / (2 * k) + n * TOOTH * (1 if i % 2 else -1)
        pts += [tuple(p), tuple(p + n * GAP)]
    return pts


def zig_mid(a, b, k):
    a, b, d, n = _frame(a, b)
    return [a + (b - a) * i / (2 * k) + n * (TOOTH * (1 if i % 2 else -1) + GAP / 2) for i in range(2 * k + 1)]


MIDS = {w: [zig_mid(*ln) for ln in lines] for w, lines in LINES.items()}


def seg_dist(p, a, b):
    ab = b - a
    t = min(max((p - a) @ ab / (ab @ ab), 0.0), 1.0)
    return float(np.linalg.norm(p - (a + ab * t)))


def on_line(wing, u, z):
    p = np.array([u, z])
    for mid in MIDS[wing]:
        if min(seg_dist(p, mid[i], mid[i + 1]) for i in range(len(mid) - 1)) < ZIG_W:
            return True
    return False


def wing_colour(wing, c, band, top, level):
    u, z = c
    pale, grey, zig = (PALE, GREY, ZIG) if top else (PALE2, GREY2, ZIG2)
    if level == 0 and on_line(wing, u, z):
        return zig
    if wing == "fore" and math.hypot(u - TIP[0], z - TIP[1]) < TIP[2]:
        return zig
    # greyer toward the outer edge
    out = u - 21.0 + (0.6 * (z - 14.0) if wing == "hind" else 0.0)
    if (wing == "fore" and out > 12.8) or (wing == "hind" and out > 13.0):
        return grey
    return pale


FORE_RIM = [(21.4, 8.6), (22.2, 6.6), (23.6, 5.4), (25.6, 4.6), (28.0, 4.0), (31.2, 4.0), (33.6, 4.8),
            (35.2, 6.4), (36.0, 8.4), (35.6, 11.2), (34.4, 13.0), (32.2, 14.4), (21.4, 14.2)]
HIND_RIM = [(21.4, 14.0), (31.6, 14.4), (33.0, 16.0), (33.2, 19.4), (32.4, 21.2), (30.8, 22.6), (28.0, 23.0),
            (23.4, 23.0), (21.4, 21.6)]


def _inside(rim, p, margin=0.25):
    if not fly.inside(rim, p):
        return False
    q = np.array(p)
    r = [np.array(x) for x in rim]
    return min(seg_dist(q, r[i], r[(i + 1) % len(r)]) for i in range(len(r))) > margin


def extras(wing, rim):
    pts = []
    for ln in LINES[wing]:
        pts += [p for p in zig_rows(*ln) if _inside(rim, p)]
    return pts


S = fly.Fly(
    VOX=0.016, PIVOT=(20.0, 0.0, 19.0),
    SIDES=4, SIDES_FAR=4,
    # (z, y centre, half-width, half-height): head with the eyes, thorax,
    # abdomen (the voxel ellipsoids, 1.15 of the butterflies')
    BODY=[(8.8, 17.8, 2.2, 1.75), (12.0, 17.6, 1.6, 2.07), (16.0, 17.5, 1.26, 1.72), (20.6, 17.5, 0.9, 1.1)],
    BODY_FAR=(0, 1, 3),
    NOSE=(20.0, 17.7, 7.6), TAIL=(20.0, 17.5, 22.8),
    BODY_COL=BODY, EYE=EYE, EYE_Z=(7.4, 9.3), EYE_HW=2.2, EYE_Y0=17.4,
    ANTENNA=[(20.8, 18.7, 8.1), (23.6, 20.0, 2.2)],
    ANT_W=0.3, ANT_CLUB=1.0, ANT_CLUB_AT=0.5, ANT_TH=0.2, ANT_KIND="feather", ANT_KIND_FAR="plain", ANT_COL=BODY,
    WINGS={
        "fore": dict(
            y=17.25, th=0.5,
            rim=FORE_RIM,
            extra=extras("fore", FORE_RIM),
            rim_far=[(21.4, 8.6), (23.6, 5.4), (28.0, 4.0), (33.6, 4.8), (36.0, 8.4), (34.4, 13.0),
                     (32.2, 14.4), (21.4, 14.2)],
            extra_far=[(27.0, 9.0), (31.8, 9.4)],
        ),
        "hind": dict(
            y=16.75, th=0.5,
            rim=HIND_RIM,
            extra=extras("hind", HIND_RIM),
            rim_far=[(21.4, 14.0), (31.6, 14.4), (33.2, 19.4), (30.8, 22.6), (23.4, 23.0), (21.4, 21.6)],
            extra_far=[(27.0, 18.4)],
        ),
    },
    JOINT_R=(21.5, 17.0, 13.5),  # the library rig's wing_r
    BODY_JOINT=(20.0, 17.6, 12.0),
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

"""Giant octopus, no sheet: built over library/creatures/giant_octopus.json's voxel
model, which it matches in size and place (the tables are in that model's voxels,
0.05 m, grid 66 x 32 x 66, pivot (33, 0, 33), head toward -z).

The entry's rig (plan "octopus") is a root `body` and eight arms, each a chain
armK_0 -> armK_1 -> armK_2 -> armK_3. The game lays each chain along a curling
path (anim/spine.rs `pose_limb`) and draws the mesh per bone, so each arm is one
skin tagged with its whole chain, as the giant millipede's body is: rings placed so
no ring gap holds two joints (a corner shared by a bone and its grandchild cracks
when the chain bends). The arm's root ring is sunk inside the web, behind armK_0's
joint, so it stays with the body and the arm stretches out of the web as it lifts.

Mantle and head are one skin over the union of the voxel model's two ellipsoids,
the web a flat dome under them, both on `body`. Eyes sit on raised dark turrets,
gold with a horizontal bar pupil. Arms are plain six-sided rings tapering to a
fine tip that curls up and in; suckers are pale facets along the underside. Brick
red, mottled dark on top, pale beneath.
"""
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "giant_octopus"
TITLE = "Giant octopus"
GAME_CREATURE = "giant_octopus"
VOX = 0.05
PIVOT = np.array([33.0, 0.0, 33.0])
SCALE = 1.0
REFS = {}
ORGANIC = 1.0

# ------------------------------------------------------------------ colours
# The entry: skin (150,56,40), dark (104,36,28), pale (196,120,96),
# sucker (222,182,156), eye (210,176,96).
SKIN = rgb(150, 56, 40)
DARK = rgb(104, 36, 28)
PALE = rgb(196, 120, 96)
MOTTLE = mix(SKIN, DARK, 0.5)
SUCKER = rgb(222, 182, 156)
EYE = rgb(210, 176, 96)
PUPIL = rgb(30, 18, 14)
SURROUND = rgb(84, 30, 24)
ACCENTS = [EYE, PUPIL, SUCKER]

# ------------------------------------------------------------------ body
# The voxel model's ellipsoids (centre, radius), voxels.
WEB = ((33.0, 3.4, 33.0), (8.6, 3.4, 8.6))
HEAD = ((33.0, 6.8, 29.8), (6.6, 5.2, 5.6))
MANTLE = ((33.0, 12.2, 38.4), (7.6, 8.2, 10.2))
# Mottling from the voxel recolours: (lo, hi) boxes, voxels.
DARK_BOX = [((29, 16, 33), (34, 21, 40)), ((35, 11, 40), (40, 16, 46)), ((27, 13, 36), (31, 17, 42))]
PALE_BOX = [((33, 19, 37), (37, 22, 42)), ((29, 9, 44), (37, 11, 48))]   # not the brow patch: it read as a beak
UNDER_Y = 1.6   # below this (voxels) the underside is pale

# ------------------------------------------------------------------ arms
# Stations along each arm, (s along the arm from the centre, lateral l toward the
# side the voxel tip veers, centre height y, radius), voxels. The joints lie at
# s 5.5, 12.3, 19.1 and 26.0: the root ring is inside the web behind armK_0's
# joint, and every gap after holds one joint at most.
ARM = [
    (2.6, 0.0, 2.4, 3.0),     # root, sunk in the web
    (7.0, 0.0, 2.5, 2.9),     # just past arm_0's joint, at the web's edge
    (10.6, 0.0, 2.37, 2.72),
    (14.0, 0.0, 2.13, 2.45),  # arm_1's joint behind it
    (17.4, 0.0, 1.89, 2.17),
    (20.8, 0.0, 1.65, 1.9),   # arm_2's
    (24.2, -0.1, 1.39, 1.6),
    (28.0, -0.4, 1.09, 1.25), # arm_3's
    (31.6, -1.6, 0.72, 0.78),
    (33.0, -2.8, 1.2, 0.52),  # the tip curls up
    (32.6, -3.3, 2.0, 0.4),   # and back over
]
ARM_TIP = (31.9, -3.3, 2.4)
ARM_FAR = [0, 1, 2, 3, 5, 7, 8, 10]   # the joints keep a ring either side; the far gaps each hold one
FLAT = 1.0     # arm height over width
SIDES = (6, 4)

# Eye turret: rings (x out from the midline, y, z, radius), the last the eye's rim.
TURRET = [(4.0, 8.6, 29.0, 2.6), (6.8, 9.6, 28.5, 2.5), (8.0, 10.1, 28.2, 2.0)]
EYE_TIP = (8.6, 10.3, 28.0)

with open(os.path.join(os.path.dirname(__file__), "..", "..", "..", "library", "creatures",
                       "giant_octopus.json"), encoding="utf-8") as _f:
    _ENTRY = json.load(_f)
RIG_BONES = _ENTRY["rig"]["bones"]
VOX_JOINT = {b["name"]: np.array(b["joint"], float) for b in RIG_BONES}
# each arm's last voxel point, for which way its tip veers
_TIPS = {}
for _op in _ENTRY["ops"]:
    if _op.get("part", "").endswith("_3"):
        _TIPS[_op["part"][:-2]] = np.array(_op["points"][-1], float)


def vox(p):
    return (np.asarray(p, float) - PIVOT) * VOX


def unvox(p):
    return np.asarray(p, float) / VOX + PIVOT


def in_box(c, boxes):
    return any(all(lo[i] <= c[i] <= hi[i] for i in range(3)) for lo, hi in boxes)


def body_colour(cen, i, j):
    c = unvox(cen)
    if c[1] < UNDER_Y:
        return PALE
    if in_box(c, PALE_BOX):
        return PALE
    if in_box(c, DARK_BOX):
        return MOTTLE      # the voxel model's few dark patches, softened: a random
    return SKIN            # mottle on a third of the faces read as splotchy


def far_root(oy, dx, dy, ey, a, b):
    """Distance along (dx, dy) from (0, oy) to the far side of the ellipse at (0, ey)."""
    A = dx * dx / (a * a) + dy * dy / (b * b)
    B = 2 * (oy - ey) * dy / (b * b)
    C = (oy - ey) ** 2 / (b * b) - 1
    disc = B * B - 4 * A * C
    if disc < 0:
        return 0.0
    return max(0.0, (-B + math.sqrt(disc)) / (2 * A))


def mantle(m, level):
    """Head and mantle as one skin over the union of their ellipsoids."""
    n = 12 if level == 0 else 8
    zs = [25.0, 26.6, 28.6, 31.0, 34.0, 37.4, 40.8, 44.2, 47.0] if level == 0 else \
         [25.4, 28.6, 32.5, 37.4, 42.5, 46.6]
    rings = []
    for z in zs:
        ells = []
        for (cx, cy, cz), (rx, ry, rz) in (HEAD, MANTLE):
            t = (z - cz) / rz
            if abs(t) < 1:
                s = math.sqrt(1 - t * t)
                ells.append((cy, rx * s, ry * s))
        top = max(cy + b for cy, a, b in ells)
        bot = max(min(cy - b for cy, a, b in ells), 2.5)
        oy = (top + bot) / 2
        ring = []
        for k in range(n):
            th = 2 * math.pi * k / n
            dx, dy = math.sin(th), math.cos(th)
            r = max(far_root(oy, dx, dy, ey, a, b) for ey, a, b in ells)
            if dy < 0:
                r = min(r, (oy - bot) / -dy)
            ring.append((r * dx if k not in (0, n // 2) else 0.0, oy + r * dy, z))
        rings.append(vox([(33 + x, y, z) for x, y, z in ring]))
    skin(m, rings, body_colour, start=vox((33, 7.0, 24.2)), end=vox((33, 11.4, 48.6)),
         organic=ORGANIC if level == 0 else 0.0)


def web(m, level):
    (cx, cy, cz), (rx, ry, rz) = WEB
    n = 12 if level == 0 else 8
    ts = [-0.88, -0.6, -0.28, 0.06, 0.4, 0.7, 0.92] if level == 0 else [-0.8, -0.3, 0.3, 0.8]
    rings = []
    for t in ts:
        s = math.sqrt(1 - t * t)
        ring = []
        for k in range(n):
            th = 2 * math.pi * k / n
            x = rx * s * math.sin(th) if k not in (0, n // 2) else 0.0
            ring.append((cx + x, cy + ry * s * math.cos(th), cz + t * rz))
        rings.append(vox(ring))
    skin(m, rings, body_colour, start=vox((cx, cy, cz - rz)), end=vox((cx, cy, cz + rz)),
         organic=0.5 if level == 0 else 0.0)


def arm_frame(k):
    """The arm's direction d and lateral e (toward its tip's veer), in the xz plane."""
    j3 = VOX_JOINT[f"arm{k}_3"]
    d = j3 - PIVOT
    d[1] = 0.0
    d = unit(d)
    e = np.array([d[2], 0.0, -d[0]])
    tip = _TIPS[f"arm{k}"] - PIVOT
    if tip @ e > 0:
        e = -e     # l < 0 in the tables veers toward the tip
    return d, e


def arm(m, level, k):
    d, e = arm_frame(k)
    rows = ARM if level == 0 else [ARM[i] for i in ARM_FAR]
    sides = SIDES[level]
    centres = [PIVOT + s * d + l * e + np.array([0.0, y, 0.0]) for s, l, y, _ in rows]
    tip = PIVOT + ARM_TIP[0] * d + ARM_TIP[1] * e + np.array([0.0, ARM_TIP[2], 0.0])
    path = centres + [tip]
    rings = []
    for i, (row, c) in enumerate(zip(rows, centres)):
        t = unit(path[i + 1] - path[max(i - 1, 0)])
        u = unit(np.cross(UP, t))
        if u @ e < 0:
            u = -u
        v = np.cross(t, u)
        if v[1] < 0:
            v = -v
        r = row[3]
        pts = poly(sides, r, r * FLAT)
        rings.append(vox(place(c, u, v, pts)))
    last = len(rows) - 1
    bottom = {6: (4,), 4: (2, 3)}[sides]
    lower = {6: (3, 5), 4: ()}[sides]

    def colour(cen, i, j):
        if i < 0 or i >= last - 1:
            return mix(SKIN, PALE, 0.25)
        if j in bottom:
            return SUCKER
        if j in lower:
            return PALE
        return SKIN
    skin(m, rings, colour, start="flat", end=vox(tip))


def turret(m, level):
    """A dark-rimmed turret out of the head's side, a gold eye on it and, at the near
    level, a horizontal bar pupil: an inner ring squashed flat, capped dark."""
    sides = 6 if level == 0 else 4
    for side in (1, -1):
        cs = [np.array((33 + side * x, y, z)) for x, y, z, _ in TURRET]
        tip = np.array((33 + side * EYE_TIP[0], EYE_TIP[1], EYE_TIP[2]))
        t = unit(tip - cs[0])
        u = unit(np.cross(UP, t))
        v = np.cross(t, u)
        pts = poly(sides, 1.0, 1.0, math.pi / sides)
        rings = [vox(place(c, u, v, [(x * r, y * r) for x, y in pts])) for c, (_, _, _, r) in zip(cs, TURRET)]
        if level == 0:
            r = TURRET[-1][3]
            c = cs[-1] + t * (0.75 * (tip - cs[-1]) @ t)
            rings.append(vox(place(c, u, v, [(x * r * 0.7, y * r * 0.2) for x, y in pts])))
        n = len(rings)

        def colour(cen, i, j, n=n):
            if i <= len(TURRET) - 3:
                return SKIN
            if i == len(TURRET) - 2:
                return SURROUND
            if i == len(TURRET) - 1 and n > len(TURRET):
                return EYE
            return PUPIL if n > len(TURRET) else EYE
        skin(m, rings, colour, end=vox(tip))


BONES = [("body", None, tuple(vox(VOX_JOINT["body"])), 0.0)]
for _b in RIG_BONES[1:]:
    BONES.append((_b["name"], _b["parent"], tuple(vox(_b["joint"])), 0.15 if _b["name"].endswith("_0") else 0.12))
HEAD_FOCUS = tuple(vox((33.0, 9.0, 28.6)))
CARRY = []

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The octopus lying flat, arms laid straight out as the rig's rest pose has them."""
    m = Model()
    for name, fn in (("mantle", mantle), ("web", web), ("eyes", turret)):
        a = m.nv
        m.tag = "body"
        fn(m, level)
        RANGES[name] = (a, m.nv)
    for k in range(8):
        a = m.nv
        m.tag = "+".join(f"arm{k}_{i}" for i in range(4))
        arm(m, level, k)
        RANGES[f"arm{k}"] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")

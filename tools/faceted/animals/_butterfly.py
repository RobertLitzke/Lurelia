"""Shared builder for the butterflies and moths (glassmoth, apollo, icewing,
morpho, postman_butterfly, glasswing, sulphur_butterfly, owl_butterfly).

Each species module gives its tables in the voxel creature's own grid units,
as its library ops have them (x across, y up, z from the head back), with
`PIVOT` the grid's bottom centre and `VOX` the voxel size; the builder turns
them into metres in the mesh frame, (p - PIVOT) * VOX, which is the frame
facets.rs binds a mesh in (anim/facets.rs `bind`: p / voxel + pivot). So the
mesh sits exactly where the voxel creature does, at its height in the grid,
and the rig's `floor` (its lowest voxel) still fits.

Parts, all thin and closed:
- the body, one skin from the head to the tip of the abdomen, its head's
  sides painted as the eyes;
- antennae, thin lens strips with a club tip (butterflies) or a feathered
  kite (moths);
- wings, thin lens plates, a forewing and a hindwing a side, each tagged
  rigid to its wing bone. A plate is a rim (on the wing plane), an optional
  inner ring inset from it (the faces between are the border band) and extra
  points (spot centres, band edges); its top and bottom are the same
  triangulation with the inner points lifted and dropped by half the
  thickness, so the upper side and the underside each take their own
  pattern, face by face. The forewing lies a little above the hindwing where
  they overlap.

The wing tables are for the right wing (+x, the bone `wing_r`); the left is
its mirror.
"""
import math

import numpy as np
from scipy.spatial import Delaunay

from kit import Model, hash3, skin, unit, UP  # noqa: F401


def ring(z, yc, hw, hh, sides):
    if sides == 6:
        half = [(0.0, hh), (hw * 0.87, hh * 0.5), (hw * 0.87, -hh * 0.5), (0.0, -hh)]
    else:
        half = [(0.0, hh), (hw, 0.0), (0.0, -hh)]
    pts = list(half) + [(-x, y) for x, y in reversed(half[1:-1])]
    return np.array([(x, yc + y, z) for x, y in pts])


def inside(poly, p):
    """Point in polygon (even-odd)."""
    x, y = p
    n = len(poly)
    c = False
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        if (y1 > y) != (y2 > y) and x < (x2 - x1) * (y - y1) / (y2 - y1) + x1:
            c = not c
    return c


class Fly:
    """One species' tables (voxel units, absolute grid coordinates)."""

    def __init__(self, **k):
        self.__dict__.update(k)

    # grid -> relative voxel units (x about the midline, z about the pivot)
    def rel(self, p):
        p = np.asarray(p, float)
        return p - np.array(self.PIVOT, float)


def body(m, S, level):
    rows = S.BODY if level == 0 else [S.BODY[i] for i in S.BODY_FAR]
    sides = S.SIDES if level == 0 else S.SIDES_FAR
    rings = [ring(S.rel((0, 0, z))[2], yc, hw, hh, sides) for z, yc, hw, hh in rows]
    nose, tail = S.rel(S.NOSE), S.rel(S.TAIL)
    ez0, ez1 = (S.rel((0, 0, S.EYE_Z[0]))[2], S.rel((0, 0, S.EYE_Z[1]))[2])

    def col(c, i, j):
        x, y, z = c
        if ez0 <= z <= ez1 and abs(x) > 0.25 * S.EYE_HW and y > S.EYE_Y0 - 1e-6:
            return S.EYE
        return S.body_colour(c) if hasattr(S, "body_colour") else S.BODY_COL
    skin(m, rings, col, start=nose, end=tail)


def antenna(m, S, side, level):
    path = [S.rel(p) * np.array([side, 1.0, 1.0]) for p in S.ANTENNA]
    root, tip = path[0], path[-1]
    d = unit(tip - root)
    L = float(np.linalg.norm(tip - root))
    across = unit(np.cross(d, UP))
    n = unit(np.cross(across, d))
    if n @ UP < 0:
        n = -n
    w, club, th = S.ANT_W, S.ANT_CLUB, S.ANT_TH
    kind = S.ANT_KIND if level == 0 else S.ANT_KIND_FAR
    if kind == "club":
        a = root + d * L * S.ANT_CLUB_AT
        rim = [root + across * w * 0.5, a + across * club * 0.5, tip, a - across * club * 0.5, root - across * w * 0.5]
        mid = root + d * L * 0.6
    elif kind == "feather":
        a = root + d * L * 0.5
        rim = [root, a + across * club * 0.5, tip, a - across * club * 0.5]
        mid = a
    else:
        rim = [root + across * w * 0.5, tip, root - across * w * 0.5]
        mid = root + d * L * 0.4
    c = S.ANT_COL
    skin(m, [np.array(rim)], lambda *_: c, start=mid - n * th, end=mid + n * th)


def plate(m, S, wing, side, level):
    W = S.WINGS[wing]
    rim = np.array(W["rim"] if level == 0 or "rim_far" not in W else W["rim_far"], float)
    px, pz = S.PIVOT[0], S.PIVOT[2]
    y0 = W["y"]
    th = W["th"]
    inset = W.get("inset") if level == 0 else W.get("inset_far")
    cen = np.array(W.get("centre", rim.mean(0)), float)
    extra = [np.array(e, float) for e in (W.get("extra", []) if level == 0 else W.get("extra_far", [cen]))]
    n = len(rim)
    pts2 = [p for p in rim]
    lift = [0.0] * n
    tris = []
    if inset:
        inner = [cen + (p - cen) * inset for p in rim]
        pts2 += inner
        lift += [0.7] * n
        for j in range(n):
            a0, a1, b0, b1 = j, (j + 1) % n, n + j, n + (j + 1) % n
            # the shorter diagonal
            if np.linalg.norm(rim[j] - inner[(j + 1) % n]) < np.linalg.norm(rim[(j + 1) % n] - inner[j]):
                tris += [(a0, a1, b1), (a0, b1, b0)]
            else:
                tris += [(a0, a1, b0), (a1, b1, b0)]
        base = n
        poly = inner
    else:
        base = 0
        poly = list(rim)
    k0 = len(pts2)
    pts2 += extra
    lift += [1.0] * len(extra)
    idx = list(range(base, base + len(poly))) + list(range(k0, len(pts2)))
    P = np.array([pts2[i] for i in idx])
    dt = Delaunay(P)
    for s in dt.simplices:
        c = P[s].mean(0)
        if inside(poly, c):
            tris.append(tuple(idx[i] for i in s))
    # one winding for every face of the top: Delaunay's simplices come either
    # way round (Model.add turns the closed plate outward as a whole)
    def area(t):
        (a, b), (c, d), (e, f) = (pts2[i] for i in t)
        return (c - a) * (f - b) - (d - b) * (e - a)
    tris = [t if area(t) < 0 else (t[0], t[2], t[1]) for t in tris]
    # 3D: rim shared, inner points doubled (top up, bottom down)
    npt = len(pts2)
    V = []
    for i, (u, z) in enumerate(pts2):
        V.append(((u - px) * side, y0 + th * 0.5 * lift[i], z - pz))
    for i, (u, z) in enumerate(pts2):
        V.append(((u - px) * side, y0 - th * 0.5 * lift[i], z - pz))
    T, C = [], []
    rimset = set(range(n))
    for t in tris:
        c2 = np.mean([pts2[i] for i in t], axis=0)
        band = any(i in rimset for i in t) and inset is not None
        for top in (True, False):
            tt = t if top else tuple((i if i in rimset else i + npt) for i in t[::-1])
            col = np.asarray(S.wing_colour(wing, c2, band, top, level), float)
            tone = 1.0 + 0.035 * hash3(np.array([c2[0], c2[1] * 1.3, 2.0 if top else -2.0]) * 0.71)
            T.append(tt)
            C.append(np.clip(col * tone, 0, 1))
    V = np.array(V, float)
    # keep only the vertices used (rim points are shared by both sides)
    used = sorted({i for t in T for i in t})
    remap = {o: k for k, o in enumerate(used)}
    m.add(V[used], [tuple(remap[i] for i in t) for t in T], C)


def build(S, level=0):
    """(V metres, T, C, tags, joints) for species tables S."""
    m = Model()
    m.tag = "body"
    body(m, S, level)
    for side in (1, -1):
        antenna(m, S, side, level)
    for side, bone in ((1, "wing_r"), (-1, "wing_l")):
        m.tag = bone + ":rigid"
        for wing in S.WINGS:
            plate(m, S, wing, side, level)
    V, T, C = m.arrays()
    k = S.VOX
    joints = {"body": S.rel(S.BODY_JOINT) * k,
              "wing_r": S.rel(S.JOINT_R) * k,
              "wing_l": S.rel(S.JOINT_R) * np.array([-1.0, 1.0, 1.0]) * k}
    return V * k, T, C, list(m.tags), joints


BONES = [("body", None, (0, 0, 0), 0.0), ("wing_l", "body", (0, 0, 0), 0.0), ("wing_r", "body", (0, 0, 0), 0.0)]

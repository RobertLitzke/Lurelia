"""The whitetails' head, ears, throat and tail (deer.py, deer_female.py and, through her, the fawn).

Read off the sheets' side and front panels point by point (2026-12-21, the second
pass on them): the face in upright slices with a flat crown, the eyes on its
corners in a pale ring, a white band round a black nose pad, and ears whose cream
hollows open forward and out. The forms built on the two (mule deer, mossback,
lechwe, unicorn) recolour the face's own shades through `coat`.
"""
import math
import sys

import numpy as np

import kit
from _form import swapped
from kit import *  # noqa: F401,F403

EYE_RING = rgb(226, 206, 176)
BRIDGE = rgb(140, 104, 76)
CROWN = rgb(150, 98, 60)


def coat(plain_head, crown, bridge, eye_ring):
    """A module's `head` with the face's own shades (this file's, not the module's) changed."""
    names = dict(CROWN=crown, BRIDGE=bridge, EYE_RING=eye_ring)
    return lambda m, level: swapped(sys.modules[__name__], names, plain_head, m, level)


def slice_half(z, top, bot, corner, side, cheek, jaw):
    """Half an upright slice of the face: the flat top's corner, the side at the
    eye's height, the cheek and the jaw, each (x, y)."""
    return [(0.0, top), corner, side, cheek, jaw, (0.0, bot)]


def head(m, level, rows, tip, eye, eye_r, look, face, muzzle, white, pad, keep_far, sides=6):
    """rows: slices from the poll to the nose pad's front, as `slice_half`'s arguments."""
    if level:
        rows = [rows[i] for i in keep_far]
    rings = [np.array([(x, y, r[0]) for x, y in full_ring(slice_half(*r))]) for r in rows]
    n, k = len(rows), len(rings[0])
    zs = [r[0] for r in rows]
    band, front = zs[-3], zs[-2]  # where the white band and the pad start

    def col(c, i, j):
        q = min(j, k - 1 - j)  # 0 the top, 1 corner to side, 2 side to cheek, 3 cheek to jaw, 4 under
        if i >= n - 2:
            return pad if q <= 2 else white
        if i == n - 3:  # the band behind the nose, whitest low on the lips
            return (mix(white, BRIDGE, 0.6), mix(white, face, 0.35), white, white, white)[q]
        if q == 4:
            return mix(face, white, smooth(zs[0], band, c[2]) * 0.6 + 0.4)
        if q == 0:
            return mix(CROWN, BRIDGE, smooth(eye[2] + 0.02, band, c[2]))
        if q == 1:
            return mix(face, muzzle, smooth(eye[2], band, c[2]))
        return mix(face, muzzle, 0.6 * smooth(eye[2], band, c[2]))

    fit, kit.RING_FIT = kit.RING_FIT, False  # the corners are the shape
    skin(m, rings, col, start="flat", end=tip, jitter=0.0, seed=2, organic=0.0)
    kit.RING_FIT = fit

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    for side in (-1, 1):
        s3 = np.array([side, 1.0, 1.0])
        o = unit(np.array(look) * s3)
        c, nrm = surface_hit(HV, HT, np.array(eye) * s3 + np.array([side * 0.5, 0, 0]), np.array([-side, 0, 0.0]))
        o = unit(0.3 * o + nrm)  # nearly flush: turned further forward it stood off the head's side
        tt = np.array([0.0, -0.25, -1.0])
        tt = unit(tt - o * (tt @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        q = sides if level == 0 else 4
        ring = [(math.cos(a) * eye_r, math.sin(a) * eye_r * 0.60) for a in (2 * math.pi * i / q for i in range(q))]
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, [(x * 1.35, y * 1.55) for x, y in ring], lift=0.001, depth=0.0)
        lid = np.array([ball + tt * x + vv * y for x, y in ring])
        skin(m, [outer, lid], lambda *_: EYE_RING)
        skin(m, [lid], lambda *_: rgb(16, 13, 12), end=ball + o * 0.008)


def ear(m, level, side, base, tip, width, back, inside, rim):
    """A leaf: narrow at the root, widest a third of the way up, its hollow opening
    forward and out."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = np.array(base) * s3, np.array(tip) * s3
    L = np.linalg.norm(tip - base)
    axis = (tip - base) / L
    face = np.array([0.45 * side, 0.0, -1.0])
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    rows = [(-0.22, 0.30, 0.30), (0.06, 0.62, 0.42), (0.40, 1.0, 0.42), (0.76, 0.66, 0.26)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, d in rows:
        c = base + axis * L * s
        w, d = w * width, d * width
        rings.append(np.array([c + across * w, c - face * d * 0.55, c - across * w, c - face * d * 1.25]))

    def col(c, i, j):
        if j in (0, 1):
            return mix(back, rim, 0.6) if i >= len(rows) - 1 else inside if i >= 0 else back
        return mix(back, rim, 0.55 * smooth(0.55, 1.0, (c - base) @ axis / L))

    fit, kit.RING_FIT = kit.RING_FIT, False
    skin(m, rings, col, start="flat", end=tip)
    kit.RING_FIT = fit
    return base


def tail(m, level, path, widths, brown, white):
    """A broad flat tail hanging against the rump: brown outside, white beneath
    and at the tip."""
    path = [np.array(p) for p in path]
    rings = []
    for i, (p, w) in enumerate(zip(path, widths)):
        a, b = path[max(i - 1, 0)], path[min(i + 1, len(path) - 1)]
        out = unit(np.cross(unit(b - a), np.array([1.0, 0, 0])))  # away from the rump
        if out[2] < 0:
            out = -out
        rings.append(np.array([p + X * w, p + X * w * 0.5 + out * w * 0.45, p - X * w * 0.5 + out * w * 0.45, p - X * w, p - out * w * 0.3]))
    end = path[-1] + (path[-1] - path[-2]) * 0.6
    fit, kit.RING_FIT = kit.RING_FIT, False
    skin(m, rings, lambda c, i, j: brown if j in (0, 1, 2) and i < len(path) - 1 else white, start="flat", end=end)
    kit.RING_FIT = fit

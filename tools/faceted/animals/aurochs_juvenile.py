"""Aurochs calf: the cow (aurochs_female.py) as a calf, with no sheet of its own.

library/creatures/aurochs_juvenile.json is the cow's body without her horns,
drawn at a juvenile's 0.62 in game, so the calf is built at the cow's size
(her SCALE), as the elk and bison calves are, then 1.1x so it stands near the
voxel calf's height. Through `_form.swapped` on the
bull's module (aurochs.py), with the cow's colours and tables as the start:

- no horns, as the voxel calf;
- a short, round head: the muzzle shorter, the crown and jaw deeper, broad
  across the brow, with big round eyes (a calf's, 1.4x the cow's) and
  bigger ears;
- a slimmer body set higher on the legs (the belly lifted), no dewlap;
- a lighter red-brown coat, the dorsal stripe and muzzle ring kept.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import aurochs as base  # noqa: E402
import aurochs_female as cow  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, full_ring, mix, path_frames, place, rgb, seat_eye, skin, surface_hit, unit  # noqa: E402

NAME = "aurochs_juvenile"
TITLE = "Aurochs calf"
GAME_CREATURE = "aurochs_juvenile"
GROW = 1.10  # the voxel calf is the cow's model and stands as tall: 1.1x the faceted cow, 1.17x the voxel length
SCALE = cow.SCALE * GROW
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

WIDTH = 0.90  # against the cow, across

COAT = rgb(128, 78, 48)
COAT_TOP = rgb(146, 92, 58)
COLOURS = dict(cow.COLOURS,
               COAT=COAT,
               COAT_TOP=COAT_TOP,
               COAT_LOW=rgb(94, 58, 38),
               SHOULDER=rgb(140, 86, 54),
               STRIPE=mix(COAT_TOP, rgb(200, 166, 120), 0.45),
               FORELOCK=rgb(168, 118, 78),
               FACE=rgb(110, 66, 44),
               LEG=rgb(100, 62, 42),
               EAR_IN=rgb(84, 52, 38))
ACCENTS = cow.ACCENTS

# the belly lifted between the legs (a leggy calf), the brisket left where the shoulder masses need it
BODY = [(z, top - 0.04, bot + 0.08 * float(np.interp(z, [-1.0, -0.62, -0.3, 0.6, 1.05], [0.0, 0.2, 1.0, 1.0, 0.4])),
         w * WIDTH, keel) for z, top, bot, w, keel in cow.BODY]
NECK = [  # no dewlap: a slim neck running into the back of the head
    (-0.92, 1.62, 0.88, 0.25),
    (-1.05, 1.60, 0.94, 0.22),
    (-1.15, 1.58, 1.00, 0.19),
    (-1.26, 1.55, 1.06, 0.17),
]
def _leg_rows(rows):
    # the shoulder and haunch masses well inside the calf's slimmer body; the shanks a little thinner
    out = []
    for i, (x, z, y, w, f, b) in enumerate(rows):
        kw, kf = (0.84, 0.86) if i <= 2 else (0.95, 0.95)
        out.append((x * WIDTH, z, y, w * kw, f * kf, b * kf))
    return out


FORE = _leg_rows(cow.FORE)
HIND = _leg_rows(cow.HIND)

# ------------------------------------------------------------------ head: short and round
HEAD_BACK = np.array([0.0, 1.31, -1.26])
HEAD_NOSE = np.array([0.0, 1.10, -1.655])  # the muzzle 8 cm shorter than the cow's


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD = [  # s: half-width, above the axis, below it, brow, jaw
    (-0.05, (0.19, 0.27, 0.27, 0.92, 0.88)),
    (0.16, (0.20, 0.285, 0.29, 0.98, 0.94)),   # the eyes, a broad crown
    (0.36, (0.185, 0.25, 0.26, 0.96, 0.90)),
    (0.56, (0.155, 0.19, 0.21, 0.92, 0.90)),
    (0.74, (0.135, 0.13, 0.165, 0.92, 0.90)),
    (0.88, (0.125, 0.08, 0.125, 0.95, 0.88)),
    (0.97, (0.11, 0.04, 0.08, 0.95, 0.85)),
]
EYE_S = 0.16
EYE_R = (0.052, 0.040)  # the almond's half length and half height: the cow's are 0.040, 0.026


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return base.NOSE
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.80:
            return base.NOSE if side_j <= 1 and s >= 0.9 else base.MUZZLE
        if s < 0.06 and side_j <= 1:
            return mix(base.FACE, base.FORELOCK, 0.7)
        return base.FACE

    skin(m, rings, col, start=head_at(-0.15), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.0, seed=2,
         organic=0.6 * base.ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 4
    rx, ry = EYE_R
    for side in (-1, 1):
        # a calf's eye sits lower on the face than the cow's (0.40 of the height above the axis)
        c0 = head_at(EYE_S) + v * (0.40 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        look = unit(u * side * 0.75 - t * 0.25 + v * 0.05)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.12 * max(0.0, x)  # round, hardly pinched toward the nose
            ring.append((x * rx, y * ry))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: base.FACE * 0.7)
        skin(m, [lid], lambda *_: base.EYE, end=ball)


def ear(m, level, side):
    """The cow's spoon ear, larger, out and a little back from the back of the skull."""
    sx = -side
    bse = np.array([sx * 0.15, 1.43, -1.24])
    tip = np.array([sx * 0.46, 1.43, -1.11])
    axis = unit(tip - bse)
    face = unit(np.array([0.2 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - bse)
    rows = [(-0.25, 0.03, 0.022), (0.15, 0.062, 0.028), (0.45, 0.085, 0.028), (0.75, 0.072, 0.022),
            (0.98, 0.018, 0.012)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = bse + axis * L * s - UP * 0.03 * max(s, 0.0) ** 2
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - bse) @ axis / L
        return base.EAR_IN if j == 1 and 0.08 < f < 0.92 else base.FACE

    skin(m, rings, col, start="flat", end=bse + axis * L * 1.02 - UP * 0.03)


def no_horns(m, level, side):
    """The voxel calf has none."""


BONES = [(b, p, (j[0] * WIDTH, j[1], j[2]) if (j is not None and b.startswith("leg")) else j, bl * GROW)
         for b, p, j, bl in cow.BONES]
HEAD_FOCUS = tuple(np.array([0.0, 1.30, -1.42]) * SCALE)

SHAPES = dict(SCALE=SCALE, BODY=BODY, NECK=NECK, FORE=FORE, HIND=HIND, HEAD=HEAD, HEAD_BACK=HEAD_BACK,
              HEAD_NOSE=HEAD_NOSE, EYE_S=EYE_S, head=head, ear=ear, horns=no_horns, BONES=BONES)
NAMES = {**COLOURS, **SHAPES}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    return swapped(base, NAMES, base.build, level, head_turn, shape, rest, scale)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

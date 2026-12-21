"""Wild boar piglet: the boar (boar.py) as a striped piglet, with no sheet of its own.

library/creatures/boar_juvenile.json is `like` boar with no scale: the voxel
piglet is the boar's model in the piglet's colours, drawn at a juvenile's 0.62
in game. So it is built at the boar's size, on the boar's rig and graze
numbers, and through `_form.swapped` changes only:

- the coat: red-brown with cream stripes running the length of the body (the
  entry's colours), no dark bristly crest yet. Each stripe is a span of the
  body's rings: the boar's section is resampled along its outline with a
  point on every stripe edge, and the faces are coloured by span, which costs
  only the extra ring points (a stripe narrower than the faces under it would
  smear into the coat);
- a rounder body with no bristle ridge on the spine;
- a rounder crown and deeper jowls and bigger, rounder eyes (1.4x the boar's);
- no tusks.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import boar as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, full_ring, mix, path_frames, place, rgb, seat_eye, skin, smooth, surface_hit, unit  # noqa: E402

NAME = "boar_juvenile"
TITLE = "Wild boar piglet"
GAME_CREATURE = "boar_juvenile"
SCALE = base.SCALE
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
BONES = base.BONES
FEED = base.FEED
HEAD_FOCUS = base.HEAD_FOCUS

# library/creatures/boar_juvenile.json: coat 132,88,54; belly 150,108,70; mane 118,80,50; stripe 214,184,134
COAT = rgb(132, 88, 54)
STRIPE = rgb(214, 184, 134)
DORSAL = rgb(104, 70, 44)  # the dark line down the spine, between the top stripes
COLOURS = dict(
    COAT=COAT,
    COAT_TOP=rgb(138, 92, 57),
    COAT_LOW=rgb(116, 78, 48),
    BELLY=rgb(150, 108, 70),
    CREST=rgb(118, 80, 50),
    SHOULDER=COAT,
    FACE=rgb(126, 84, 52),
    BROW=rgb(134, 90, 56),
    CHEEK=rgb(170, 132, 92),
    SNOUT=rgb(120, 82, 52),
    JAW=rgb(100, 68, 44),
    PAD_SIDE=rgb(134, 92, 74),
    LEG=rgb(108, 72, 46),
    EAR_IN=rgb(92, 60, 42),
    TUFT=rgb(92, 62, 40),
)
ACCENTS = [base.PAD, base.EYE, base.HOOF, STRIPE]

# ------------------------------------------------------------------ body: round, striped

# (z, top, bottom, half-width, keel, crest): the boar's, rounder and with no bristle ridge
BODY = []
for z, top, bot, w, keel, crest in base.BODY:
    hump = float(np.interp(z, [-0.52, -0.33, -0.12, 0.1], [0.03, 0.04, 0.02, 0.0]))
    BODY.append((z, top - hump, bot + 0.01, w * 1.05, min(keel + 0.10, 0.66), 0.0))

NECK = [(z, top - 0.04, bot + 0.01, w) for z, top, bot, w in base.NECK]
# the shoulder and haunch masses kept inside the rounder body, so the stripes run over them
FORE = [(x * 0.96, z, y, w * 0.88, f * 0.92, b * 0.92) if i <= 2 else (x, z, y, w, f, b)
        for i, (x, z, y, w, f, b) in enumerate(base.FORE)]
HIND = [(x * 0.96, z, y, w * 0.88, f * 0.92, b * 0.92) if i <= 2 else (x, z, y, w, f, b)
        for i, (x, z, y, w, f, b) in enumerate(base.HIND)]

# where each stripe edge falls along the half-outline, spine (0) to belly (1); the spans
# between alternate: 0 the dark spine line, then cream and coat, then the belly
EDGES_NEAR = [0.0, 0.07, 0.12, 0.20, 0.25, 0.33, 0.38, 0.47, 0.52, 0.66, 0.83, 1.0]
SPANS_NEAR = ["dorsal", "stripe", "coat", "stripe", "coat", "stripe", "coat", "stripe", "low", "belly", "belly"]
EDGES_FAR = [0.0, 0.09, 0.17, 0.29, 0.37, 0.50, 0.66, 1.0]
SPANS_FAR = ["dorsal", "stripe", "coat", "stripe", "coat", "low", "belly"]
STRIPE_Z = (-0.40, 0.55)  # the stripes run from behind the shoulder's front to the rump

_plain_section = base.section


def section(top, bot, w, keel, crest, level):
    """The boar's half-outline resampled with a point on every stripe edge."""
    P = np.array(_plain_section(top, bot, w, keel, crest, 0), float)
    d = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    d /= d[-1]
    fr = EDGES_NEAR if level == 0 else EDGES_FAR
    return [(float(np.interp(f, d, P[:, 0])), float(np.interp(f, d, P[:, 1]))) for f in fr]


def body_colour(c, i=None, j=None):
    """By span round the ring; legs (which call with the point alone) take the coat by height."""
    plain = mix(COLOURS["COAT_LOW"], COAT, smooth(0.40, 0.62, c[1]))
    plain = mix(plain, COLOURS["BELLY"], smooth(0.40, 0.33, c[1]))
    if j is None or i is None or i < 0:
        return plain
    spans = SPANS_NEAR if len(BODY_LEVEL) and BODY_LEVEL[0] == 0 else SPANS_FAR
    k = 2 * (len(spans) + 1) - 2
    side_j = min(j, k - 1 - j)
    kind = spans[min(side_j, len(spans) - 1)]
    along = smooth(STRIPE_Z[0] - 0.08, STRIPE_Z[0], c[2]) * smooth(STRIPE_Z[1] + 0.06, STRIPE_Z[1], c[2])
    if kind == "stripe":
        return mix(plain, STRIPE, along)
    if kind == "dorsal":
        return mix(plain, DORSAL, 0.8)
    if kind == "low":
        return COLOURS["COAT_LOW"]
    if kind == "belly":
        return COLOURS["BELLY"]
    return COAT


BODY_LEVEL = []
_plain_body = base.body


def body(m, level):
    BODY_LEVEL[:] = [level]
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, cr, level))])
             for z, top, bot, w, k, cr in rows]
    skin(m, rings, body_colour, start=(0, 0.66, -0.56), end=(0, 0.60, 0.61), jitter=0.006 if level == 0 else 0.004,
         organic=base.ORGANIC)


# ------------------------------------------------------------------ head: short snout, round crown

HEAD_BACK = np.array([0.0, 0.70, -0.58])
HEAD_NOSE = np.array([0.0, 0.51, -0.925])  # the snout hardly shorter than the boar's: the head is the bigger part of a piglet, and the nose must reach the ground when it roots


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD = [  # s: half-width, above the axis, below it, brow, jaw
    (-0.12, (0.15, 0.18, 0.22, 0.92, 0.80)),
    (0.05, (0.16, 0.185, 0.25, 0.96, 0.82)),
    (0.22, (0.15, 0.15, 0.21, 0.98, 0.82)),   # the eyes, a rounded crown
    (0.40, (0.12, 0.105, 0.18, 0.95, 0.82)),
    (0.60, (0.09, 0.075, 0.14, 0.94, 0.86)),
    (0.80, (0.076, 0.048, 0.10, 0.96, 0.90)),
    (0.93, (0.074, 0.044, 0.078, 0.98, 0.95)),  # the nose disc's rim
]
EYE_S = 0.17
EYE_R = (0.035, 0.025)  # the boar's 0.025, 0.016 times 1.4 and rounder


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return base.PAD
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.9:
            return base.PAD_SIDE
        if side_j >= 5:
            return base.JAW
        if side_j == 4 and 0.0 <= s < 0.5:
            return base.CHEEK
        if s >= 0.55:
            return base.SNOUT
        if side_j <= 1:
            return base.BROW if s > 0.1 else mix(base.FACE, base.CREST, 0.5)
        return base.FACE

    skin(m, rings, col, start=head_at(-0.25), end=head_at(1.0) + fr[-1][0] * 0.004, jitter=0.0, seed=2,
         organic=0.6 * base.ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 4
    rx, ry = EYE_R
    for side in (-1, 1):
        c0 = head_at(EYE_S) + v * 0.062
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.8 - t * 0.3 + v * 0.05)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.12 * max(0.0, x)
            ring.append((x * rx, y * ry))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        skin(m, [outer, lid], lambda *_: base.FACE * 0.6)
        skin(m, [lid], lambda *_: base.EYE, end=ball)


def no_tusk(m, level, side):
    """A piglet has none showing."""


SHAPES = dict(BODY=BODY, NECK=NECK, FORE=FORE, HIND=HIND, section=section, body_colour=body_colour, body=body, HEAD=HEAD,
              HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, head_at=head_at, EYE_S=EYE_S, head=head, tusk=no_tusk)
NAMES = {**COLOURS, **SHAPES}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    return swapped(base, NAMES, base.build, level, head_turn, shape, rest, scale)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

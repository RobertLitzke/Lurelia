"""Resplendent quetzal: the starling (starling.py) reshaped and recoloured
through `_form.swapped`, with no sheet (2026-12-18: proceed without studies).

The starling's perching body, wings, folded twins and legs, painted emerald
green with a crimson belly, a short yellow bill, dark flight feathers under
long green coverts and a white undertail. Added: a rounded helmet crest over
the crown (a thin lens in upright slices, tagged `head`), and two long green
streamers, thin strips from the top of the tail that run on down its slope
and flatten out behind, on the library rig's two tail bones (`tail+tail2`).

At the starling's traced size: 0.90 m bill tip to streamer tips, the voxel
quetzal's 0.91 m.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import starling as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, path_frames, place, rgb, skin  # noqa: E402

NAME = "quetzal"
TITLE = "Resplendent quetzal"
GAME_CREATURE = "quetzal"
SCALE = 1.0
FLOOR = 0.0748 / SCALE  # the voxel quetzal's lowest voxel

GREEN = rgb(36, 176, 96)
GREEN_DARK = rgb(24, 120, 70)
GREEN_LIGHT = rgb(70, 206, 116)
TEAL = rgb(30, 150, 120)
GOLD = rgb(120, 180, 60)
CRIMSON = rgb(190, 24, 40)
CRIMSON_DARK = rgb(150, 18, 32)
PRIMARY = rgb(22, 44, 52)
WHITE = rgb(236, 236, 228)
EYE = base.EYE
ACCENTS = [EYE, CRIMSON]


def coat(c, seed=23.0, spots=0.0):
    h = hash3(np.asarray(c) * seed) * 0.5 + 0.5
    if h < 0.35:
        return GREEN
    if h < 0.60:
        return mix(GREEN, GREEN_DARK, 0.6)
    if h < 0.80:
        return mix(GREEN, TEAL, 0.6)
    if h < 0.92:
        return mix(GREEN, GREEN_LIGHT, 0.7)
    return mix(GREEN, GOLD, 0.5)


def belly_y(z):
    """The crimson's top edge, from the lower breast back to the vent."""
    return float(np.interp(z, [-0.08, -0.05, 0.00, 0.06, 0.14], [0.118, 0.140, 0.132, 0.118, 0.100]))


def body_colour(c, i, j):
    if c[1] < belly_y(c[2]) and c[2] > -0.09:
        return mix(CRIMSON, CRIMSON_DARK, 0.4 * (hash3(np.asarray(c) * 19.0) * 0.5 + 0.5))
    return coat(c, 23.0)


def head_colour(c, i, j):
    return coat(c, 29.0)


def upper_colour(c, f):
    x = abs(c[0])
    if x < base.HAND_X and f < 0.6:
        return coat(c, 17.0)
    return mix(PRIMARY, GREEN_DARK, 0.25 * (hash3(np.asarray(c) * 13.0) * 0.5 + 0.5))


def lower_colour(c):
    return mix(PRIMARY, rgb(60, 70, 72), 0.4 * (hash3(np.asarray(c) * 13.0) * 0.5 + 0.5))


def folded_colour(c, outer, j, n):
    if not outer:
        return PRIMARY
    if c[2] > 0.085 and j >= n - 2:  # the dark primaries' tips under the coverts
        return PRIMARY
    return coat(c, 11.0)


def tail_colour(c, *_):
    zs = [t[0] for t in base.TAIL]
    under = c[1] < float(np.interp(c[2], zs, [t[1] for t in base.TAIL])) - 0.001
    if under:  # the white undertail, barred a little
        return WHITE if (c[2] * 60.0) % 1.0 > 0.25 else rgb(60, 60, 64)
    return coat(c, 29.0)


# The helmet crest: upright slices z, bottom, top, half-width over the crown.
CREST = [
    (-0.140, 0.244, 0.262, 0.006),
    (-0.126, 0.252, 0.284, 0.010),
    (-0.106, 0.260, 0.298, 0.012),
    (-0.086, 0.260, 0.300, 0.012),
    (-0.066, 0.250, 0.288, 0.010),
    (-0.050, 0.238, 0.268, 0.006),
]


def crest(m, level):
    rows = CREST if level == 0 else [CREST[i] for i in (0, 2, 4, 5)]
    rings = []
    for z, bot, top, w in rows:
        d = top - bot
        half = [(0, top), (w, top - 0.30 * d), (w * 0.9, bot + 0.25 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, lambda c, *_: coat(c, 37.0), start=np.array([0.0, 0.250, -0.150]),
         end=np.array([0.0, 0.250, -0.040]))


# The bill: short, yellow, half hidden in the face's feathers.
BILL_PATH = [
    (-0.140, 0.236, 0.016, 0.014),
    (-0.150, 0.235, 0.012, 0.011),
    (-0.160, 0.233, 0.008, 0.008),
    (-0.168, 0.231, 0.005, 0.005),
]
BILL_TIP = np.array([0.0, 0.228, -0.177])

# Two streamers, the upper tail coverts: z, y along each, half-width, half-thickness.
STREAM = [
    (0.080, 0.116, 0.012, 0.003),
    (0.200, 0.072, 0.019, 0.0025),
    (0.320, 0.036, 0.022, 0.002),
    (0.450, 0.010, 0.021, 0.002),
    (0.580, -0.010, 0.017, 0.0015),
]
STREAM_TIP = (0.700, -0.024)
STREAM_X = 0.013
TAIL2_Z = 0.320


def streamers(m, level):
    rows = STREAM if level == 0 else [STREAM[i] for i in (0, 2, 4)]
    for side in (-1, 1):
        path = [np.array([side * STREAM_X, y, z]) for z, y, *_ in rows]
        fr = path_frames(path, flip_up=False)
        rings = [place(p, u, v, full_ring([(0, h), (w, 0.0), (0, -h)])) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
        skin(m, rings, lambda c, *_: coat(c, 41.0), start="flat",
             end=np.array([side * STREAM_X, STREAM_TIP[1], STREAM_TIP[0]]))


_BASE_MARKS = base.marks


def _far(fn):
    """A part at the far level's rows at both levels, to stay near the voxel quetzal's count."""
    return lambda m, level, *a: fn(m, 1, *a)


def marks():
    parts = []
    for name, tag, fn, args in _BASE_MARKS():
        if name.startswith(("wing", "leg")):
            fn = _far(fn)
        parts.append((name, tag, fn, args))
    return parts + [("crest", "head", crest, ()), ("streamers", "tail+tail2", streamers, ())]


BONES = list(base.BONES)
BONES.insert(7, ("tail2", "tail", (0.0, float(np.interp(TAIL2_Z, [r[0] for r in STREAM], [r[1] for r in STREAM])), TAIL2_Z),
                 0.04))

NAMES = dict(
    SCALE=SCALE, FLOOR=FLOOR, BONES=BONES, marks=marks, coat=coat, body_colour=body_colour,
    head_colour=head_colour, upper_colour=upper_colour, lower_colour=lower_colour, folded_colour=folded_colour,
    tail_colour=tail_colour, BILL_PATH=BILL_PATH, BILL_TIP=BILL_TIP,
    BILL=rgb(232, 196, 48), BILL_BASE=rgb(210, 170, 40), LEGS=rgb(150, 80, 70), CLAW=rgb(60, 40, 36),
    IRIS=rgb(30, 22, 20), LORE=GREEN_DARK, WING_DARK=PRIMARY, WING_BROWN=PRIMARY, EDGE=GREEN_DARK,
    UNDERWING=rgb(60, 70, 72), TAIL_COL=GREEN,
)
FEED = base.FEED
WING_FOLD = base.WING_FOLD
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, FLOOR, 0.0])
HEAD_FOCUS = (0.0, 0.25 + FLOOR, -0.10)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def build(*a, **k):
    return swapped(base, NAMES, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, NAMES, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, NAMES, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

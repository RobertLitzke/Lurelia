"""Downy woodpecker (the library's `woodpecker`, the base of every woodpecker):
the pileated woodpecker (pileated_woodpecker.py) reshaped and recoloured
through `_form.swapped`, with no sheet (2026-12-18: proceed without studies).

The pileated is built in its clinging frame on the starling's rig, which the
library woodpecker takes through `like: starling`; every woodpecker after it
is `like: woodpecker`. A downy is black above with a white stripe down the
back, white below, black wings spotted white, a white face with a black stripe
back from the eye and a black moustache, a black crown with a small red patch
on the nape (no crest: the pileated's crest is cut down to a low cap), and a
black tail with white outer feathers.

Size: the voxel woodpecker is the voxel starling at 1.05 (0.43 m long). The
form is built at K of the pileated's scale; K is picked so the rest pose's
length is about 0.9 of the voxel creature's, as near the voxel as the
pileated's 0.68 allows the cling geometry to stay sensible.

woodpecker.rs puts every woodpecker's pivot 0.13 m from the bark, whatever its
size (`spot`: trunk radius + 0.03 + 0.1). The pileated is placed so its bill
just reaches the bark from there; scaled by K its bill would stop 0.13 (1 - K)
m short, so the whole mesh and its joints are moved that much toward the trunk
(-z). A shift of mesh and joints together commutes with every bone turn about
those joints, so the poses are unchanged.

The machinery here (`Form`) is shared by acorn_woodpecker.py and
northern_flicker.py.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import pileated_woodpecker as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb  # noqa: E402

TRUNK = 0.13  # woodpecker.rs: the pivot's distance from the bark, game metres


def tone(c, seed):
    return hash3(np.asarray(c, float) * seed) * 0.5 + 0.5


# The spine in the sheet's upright frame: z of the body's midline at height y,
# so a point is on the belly (toward the trunk) when its z is less.
_ZL = np.linspace(base.BODY[0][0], base.BODY[-1][0], 24)
_SP = np.array([base.l2s(base.spine_at(z)) for z in _ZL])
_ORD = np.argsort(_SP[:, 1])


def front(s):
    """True on the belly side of the body (sheet frame point s)."""
    return s[2] < float(np.interp(s[1], _SP[_ORD, 1], _SP[_ORD, 2]))


def body_width_at(s):
    zl = base.s2l(np.asarray(s, float))[2]
    return float(np.interp(zl, [r[0] for r in base.BODY], [r[3] for r in base.BODY]))


# A low cap in place of the pileated's crest: the same path, a fifth of its height.
CAP = [
    (-0.040, 0.350, 0.010, 0.004, 0.004),
    (-0.020, 0.355, 0.018, 0.008, 0.008),
    (0.002, 0.352, 0.020, 0.010, 0.012),
    (0.016, 0.348, 0.015, 0.008, 0.010),
    (0.024, 0.345, 0.009, 0.005, 0.006),
]
CAP_TIP = np.array([0.0, 0.343, 0.030])


class Form:
    """A pileated form at K of its scale: swaps `names` on pileated_woodpecker,
    moves the mesh toward the trunk, and gives the module attributes the tools read."""

    def __init__(self, K, vox_floor, names):
        self.K = K
        self.SCALE = base.SCALE * K
        self.dz = -TRUNK * (1.0 - K)  # game metres, toward the trunk
        self.names = dict(names, SCALE=self.SCALE, FLOOR=vox_floor / self.SCALE)
        self.BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
        self.names["BONES"] = base.BONES  # joints in traced metres are unchanged

    def build(self, *a, **k):
        V, T, C = swapped(base, self.names, base.build, *a, **k)
        V = V + np.array([0.0, 0.0, self.dz])
        for b in base.JOINTS:
            base.JOINTS[b] = base.JOINTS[b] + np.array([0.0, 0.0, self.dz])
        return V, T, C

    def build_folded(self, *a, **k):
        V, T, C, tags = swapped(base, self.names, base.build_folded, *a, **k)
        return V + np.array([0.0, 0.0, self.dz]), T, C, tags

    def head_at(self, s):
        return base.head_at(s) + np.array([0.0, 0.0, self.dz / self.SCALE])

    def export(self, g):
        """Set the module attributes the tools read on module `g`."""
        g.SCALE = self.SCALE
        g.BONES = self.BONES
        g.build, g.build_folded, g.head_at = self.build, self.build_folded, self.head_at
        g.HEAD_FOCUS = tuple(np.array(base.head_at(0.6)) * self.SCALE + np.array([0.0, 0.0, self.dz]))
        g.RANGES, g.TAGS, g.JOINTS = base.RANGES, base.TAGS, base.JOINTS
        g.FEED, g.WING_FOLD = base.FEED, base.WING_FOLD
        g.HEAD_BACK, g.HEAD_NOSE, g.EYE_S, g.EYE_UP = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP


# ---------------------------------------------------------------- the downy's colours
NAME = "woodpecker"
TITLE = "Downy woodpecker"
GAME_CREATURE = "woodpecker"
BLACK = rgb(28, 28, 32)
INK = rgb(46, 46, 52)
WHITE = rgb(240, 236, 228)
SHADE = rgb(214, 210, 202)
RED = rgb(206, 50, 40)
EYE = base.EYE
ACCENTS = [EYE, RED]


def black(c, seed=23.0):
    return mix(BLACK, INK, 0.6 * tone(c, seed))


def white(c, seed=23.0):
    return mix(WHITE, SHADE, 0.5 * tone(c, seed))


def body_colour(c, i=0, j=0):
    s = base.l2s(np.asarray(c, float))
    if front(s):
        return white(c)
    if abs(c[0]) < 0.30 * body_width_at(s) and s[1] < 0.300:  # the white stripe down the back
        return white(c, 19.0)
    if s[1] > 0.255 and s[2] < 0.012 and abs(c[0]) > 0.6 * body_width_at(s):  # the white neck side
        return white(c, 17.0)
    return black(c)


def head_colour(c, *_):
    z, y, ax = c[2], c[1], abs(c[0])
    if y > base.crest_line(z) + 0.002:
        return RED if z > 0.002 else black(c, 29.0)
    if z > base.STRIPE_FROM and base.stripe_bot(z) < y < base.crest_line(z) - base.SUPER:  # the eye stripe
        return black(c, 29.0)
    if y > base.white_bot(z):
        return white(c, 29.0)
    if z < base.MOUS_END and y > base.mous_bot(z) and ax > 0.0085:  # the moustache
        return black(c, 31.0)
    if z < -0.030:
        return white(c, 31.0)
    return black(c, 31.0)


def crest_colour(c, *_):
    return RED if c[2] > 0.006 else black(c, 17.0)


def spotted(c, f, seed=13.0):
    return white(c, seed) if f > 0.25 and tone(c, seed) > 0.76 else black(c, seed)


def upper_colour(c, f):
    return spotted(c, f)


def lower_colour(c, f=0.0):
    return mix(SHADE, INK, 0.3 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return BLACK
    if c[2] < -0.020 and j < n - 1:  # the coverts
        return black(c, 17.0)
    return spotted(c, 0.5, 11.0)


def tail_colour(c, *_):
    zs = [t[0] for t in base.TAIL]
    w = float(np.interp(c[2], zs, [t[2] for t in base.TAIL]))
    if abs(c[0]) > 0.55 * w and c[2] > 0.070:  # the white outer feathers
        return white(c, 29.0)
    return black(c, 29.0)


NAMES = dict(
    body_colour=body_colour, head_colour=head_colour, crest_colour=crest_colour, upper_colour=upper_colour,
    lower_colour=lower_colour, folded_colour=folded_colour, tail_colour=tail_colour, CREST=CAP, CREST_TIP=CAP_TIP,
    BILL=rgb(70, 70, 74), BILL_LIT=rgb(120, 120, 124), BILL_DARK=rgb(40, 40, 44), LEGS=rgb(70, 70, 74),
    LID=rgb(40, 38, 40),
)
FORM = Form(0.63, 11 * 0.0075 * 1.05, NAMES)
FORM.export(sys.modules[__name__])


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)  # noqa: F821
        print(f"level {lv}: {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")

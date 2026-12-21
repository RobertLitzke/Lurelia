"""Aurochs cow: the bull (aurochs.py) as a cow, with no sheet of her own.

Built the way bison_female.py is from bison.py: in the bull's traced units,
so the legs, head axis, rig and graze numbers carry over, and SCALE puts her
at 0.88 of him (library/creatures/aurochs_female.json, `scale` 0.88).
Through `_form.swapped` she changes only:

- a lighter build: body, neck and legs narrower (WIDTH), a lower withers with
  less shoulder mass, a small dewlap;
- a finer, narrower head;
- smaller, thinner lyre horns: out, then up, the tips turning in;
- a red-brown coat. Aurochs cows were reddish brown where bulls were black,
  with a fainter dorsal stripe and the same pale muzzle ring. Her library
  entry has no colours of its own and inherits the bull's dark ones; the
  coat here follows the real cow.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import aurochs as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

NAME = "aurochs_female"
TITLE = "Aurochs cow"
GAME_CREATURE = "aurochs_female"
K = 0.88  # the entry's scale against the bull
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

WIDTH = 0.88  # her body, neck and legs against his, across
HEAD_W = 0.90

COAT = rgb(108, 62, 40)
COAT_TOP = rgb(126, 76, 48)
COLOURS = dict(
    COAT=COAT,
    COAT_TOP=COAT_TOP,
    COAT_LOW=rgb(78, 46, 31),
    SHOULDER=rgb(120, 72, 46),
    STRIPE=mix(COAT_TOP, rgb(196, 160, 112), 0.55),  # fainter than the bull's
    FORELOCK=rgb(170, 122, 80),
    FACE=rgb(92, 54, 36),
    LEG=rgb(86, 52, 36),
    EAR_IN=rgb(74, 44, 32),
    TUFT=rgb(46, 32, 26),
    HORN=rgb(222, 210, 180),
)
ACCENTS = [base.MUZZLE, base.NOSE, base.EYE, base.HOOF, base.HORN_TIP]

# z, top, bottom, half-width, keel: the bull's, narrower, the withers lower and the shoulder less heavy
BODY = []
for z, top, bot, w, keel in base.BODY:
    drop = 0.07 * float(np.interp(z, [-1.0, -0.88, -0.55, -0.12, 0.3], [0.6, 1.0, 1.0, 0.5, 0.0]))
    BODY.append((z, top - drop, bot + 0.02, w * WIDTH * (0.96 if z < -0.3 else 1.0), keel))

# a lighter neck and a small dewlap, the crest running from her lower withers
NECK = [
    (-0.92, 1.70, 0.76, 0.31),
    (-1.05, 1.67, 0.86, 0.27),
    (-1.15, 1.66, 0.95, 0.23),
    (-1.26, 1.62, 1.01, 0.19),
]

HEAD = [(s, (w * HEAD_W, a * 0.97, b * 0.95, brow, jaw)) for s, (w, a, b, brow, jaw) in base.HEAD]


def _leg_rows(rows, k_w):
    out = []
    for i, (x, z, y, w, f, b) in enumerate(rows):
        top = 1.0 if i <= 2 else 0.0  # the shoulder and haunch masses slimmer still
        kk = k_w * (0.92 if top else 1.0)
        out.append((x * WIDTH, z, y - (0.04 if i == 0 else 0.0), w * kk, f * kk, b * kk))
    return out


FORE = _leg_rows(base.FORE, 0.92)
HIND = _leg_rows(base.HIND, 0.92)


def horns(m, level, side):
    """Lyre horns: out from the poll, a little forward, then up, the tips turning in."""
    s = np.array([side, 1.0, 1.0])
    beam = [(0.11, 1.58, -1.30), (0.22, 1.62, -1.34), (0.32, 1.68, -1.39), (0.385, 1.77, -1.43),
            (0.40, 1.87, -1.45), (0.37, 1.95, -1.44), (0.31, 2.00, -1.41)]
    sizes = [(0.046, 0.046), (0.041, 0.041), (0.035, 0.035), (0.029, 0.029), (0.023, 0.023), (0.017, 0.017),
             (0.010, 0.010)]
    if level:
        keep = (0, 2, 4, 6)
        beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    base.blade(m, [s * np.array(p) for p in beam], sizes, 6 if level == 0 else 4, 0.035, base.HORN, base.HORN_TIP)


def _bones():
    out = []
    for b, p, j, bl in base.BONES:
        if j is not None and b.startswith("leg"):
            j = (j[0] * WIDTH, j[1], j[2])
        out.append((b, p, j, bl * K))  # export.py reads a blend as game metres on the scaled model
    return out


BONES = _bones()

SHAPES = dict(SCALE=SCALE, BODY=BODY, NECK=NECK, HEAD=HEAD, FORE=FORE, HIND=HIND, horns=horns, BONES=BONES)
NAMES = {**COLOURS, **SHAPES}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    return swapped(base, NAMES, base.build, level, head_turn, shape, rest, scale)


HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

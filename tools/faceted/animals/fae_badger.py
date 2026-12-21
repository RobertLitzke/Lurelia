"""Fae badger: the badger (badger.py) in the faerie wood's colours, with
toadstools on its back, at 1.15 of it, as library/creatures/fae_badger.json is
`like: badger` at `scale` 1.15.

The same mesh, rig and tables. The entry's colours: coat 96,110,78 and belly
70,80,58 (the badger entry's are 128,124,118 and 84,80,76), so the coat and
belly shades move by that ratio, the grey gone moss-green; the face stripes
take the entry's white, 206,240,196, glowing 1.3 at dusk (`nearest_glow`, so
the shaded cheek glows with them); the black stays. Three small toadstools
ride on the back where the voxel form's cap boxes are, each a five-sided cone
of a cap in the entry's `cap` colour (190,240,170, glow 1.4) over a three-sided
stem sunk into the coat, seated with `surface_hit` and tagged `body`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import badger as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import Model, rgb, skin, surface_hit, unit  # noqa: E402

NAME = "fae_badger"
TITLE = "Fae badger"
GAME_CREATURE = "fae_badger"
K = 1.15  # the library entry's scale over the badger
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the badger's sheet: overlay.py shows how far this one departs from it
# joints scale in build(); blends are read as game metres on the scaled model, so they scale here
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
# views.py's eye.png
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

COAT_K = np.array((96, 110, 78), float) / np.array((128, 124, 118), float)
BELLY_K = np.array((70, 80, 58), float) / np.array((84, 80, 76), float)
COLOURS = {n: np.clip(getattr(base, n) * COAT_K, 0, 1) for n in ("COAT", "COAT_BACK", "COAT_LIGHT", "TAIL_COL")}
COLOURS["BELLY"] = np.clip(base.BELLY * BELLY_K, 0, 1)
COLOURS["WHITE"] = rgb(206, 240, 196)
COLOURS["WHITE_SHADE"] = rgb(176, 210, 166)

CAP = rgb(190, 240, 170)
GILL = rgb(150, 196, 136)  # the stem and the cap's underside
ACCENTS = [base.NOSE, base.LID, base.EYE, COLOURS["WHITE"], base.CLAW, base.BLACK, CAP]

_named = {n: getattr(base, n) for n in ("COAT", "COAT_BACK", "COAT_LIGHT", "BELLY", "LEG", "PAW", "CLAW", "WHITE",
                                        "WHITE_SHADE", "BLACK", "EAR_IN", "NOSE", "LID", "EYE", "TAIL_COL")}
_named.update({"F_" + n: c for n, c in COLOURS.items()})
_named.update(CAP=CAP, GILL=GILL)
glow = nearest_glow(_named, {"F_WHITE": 1.3, "F_WHITE_SHADE": 1.3, "CAP": 1.4, "GILL": 0.5})

# where the toadstools grow (traced x, z, from the voxel form's cap boxes) and how big each is
TOADSTOOLS = [((-0.045, -0.055), 1.0), ((0.080, 0.070), 0.75), ((0.010, 0.190), 0.85)]
CAP_R = 0.048   # metres in the game, at size 1
CAP_H = 0.034
STEM_H = 0.032


def toadstool(m, at, n, k):
    """A cone of a cap over a stem, seated at `at` on the back (normal n)."""
    r, h, sh = CAP_R * k, CAP_H * k, STEM_H * k
    up = unit(n * 0.4 + np.array([0.0, 1.0, 0.0]))
    a = unit(np.cross(up, np.array([0.0, 0.0, 1.0])))
    b = np.cross(up, a)
    rim_c = at + up * sh
    ring = np.array([rim_c + (a * math.cos(t) + b * math.sin(t)) * r - up * 0.15 * h
                     for t in (2 * math.pi * q / 5 + 0.4 for q in range(5))])
    skin(m, [ring], lambda c, *_: CAP if (c - rim_c) @ up > -0.05 * h else GILL, start=rim_c - up * 0.2 * h,
         end=rim_c + up * h)
    stem = np.array([at + up * (sh * 0.9) + (a * math.cos(t) + b * math.sin(t)) * r * 0.30
                     for t in (2 * math.pi * q / 3 for q in range(3))])
    skin(m, [stem], lambda *_: GILL, start=at - up * 0.012 * k, end="flat")


def build(level=0, head_turn=22.0, rest=False):
    V, T, C = swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)
    C = np.asarray(C, float)
    a0, a1 = RANGES["body"]
    back = np.all((T >= a0) & (T < a1), axis=1)
    m = Model()
    for (x, z), k in TOADSTOOLS:
        p = np.array([x, 1.0, z]) * SCALE
        hit, n = surface_hit(V, T[back], p, np.array([0.0, -1.0, 0.0]))
        if hit is not None:
            toadstool(m, hit - n * 0.003, n, k * K)
    MV, MT, MC = m.arrays()
    RANGES["toadstools"] = (len(V), len(V) + len(MV))
    TAGS.extend(["body"] * len(MV))
    return np.vstack([V, MV]), np.vstack([T, MT + len(V)]), np.vstack([C, MC])


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Moss tortoise: a form of the land tortoise (tortoise.py), with no sheet of its own.

library/creatures/moss_tortoise.json is `like: tortoise` at `scale` 1.5, the
faerie wood's tortoise: big and ancient, its shell (110,100,66) grown over
with moss (74,116,50) and small pale mushrooms (190,240,170) that glow at
dusk (glow 1.4). So this is the tortoise's code and rig at 1.5:

- the shell's colours moved by the ratio of the entry's shell to the
  tortoise entry's, an olive-grey;
- moss painted by place over the upper shell, in patches that run down
  further in some places than others, in three greens;
- four small mushrooms seated on the moss with `surface_hit` (a five-sided
  cone of a cap over a three-sided stem sunk into the shell, 16 triangles
  each near), the cap in the entry's glowing colour and the stem and gills a
  paler, dimmer green.

Everything else (head, legs, eyes, joints, the graze) is the tortoise's.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import tortoise as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import Model, hash3, mix, rgb, skin, surface_hit, unit  # noqa: E402

NAME = "moss_tortoise"
TITLE = "Moss tortoise"
GAME_CREATURE = "moss_tortoise"
K = 1.5  # the library entry's scale over the tortoise
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the tortoise's sheet: overlay.py shows how far this one departs from it
# joints scale in build(); blends are in the game's metres, so they scale here
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
# views.py's eye.png
EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE, base.head_at

SHELL_K = np.array((110, 100, 66), float) / np.array((128, 96, 60), float)
COLOURS = {n: np.clip(getattr(base, n) * SHELL_K, 0, 1) for n in ("SHELL", "GOLD", "OLIVE", "UMBER", "MARGIN")}

MOSS = rgb(74, 116, 50)
MOSS_DARK = rgb(56, 90, 40)
MOSS_LIGHT = rgb(98, 138, 62)
CAP = rgb(190, 240, 170)
GILL = rgb(150, 196, 136)  # the stem and the cap's underside
ACCENTS = [base.EYE, base.CLAW, CAP, GILL]

_named = {n: getattr(base, n) for n in ("SHELL", "GOLD", "OLIVE", "UMBER", "MARGIN", "RIM_UNDER", "BRIDGE", "PLASTRON",
                                        "SKIN", "SKIN_LIGHT", "SKIN_DARK", "SCALE_COL", "FOOT", "CLAW", "BEAK", "EYE")}
_named.update({"S_" + n: c for n, c in COLOURS.items()})
_named.update(MOSS=MOSS, MOSS_DARK=MOSS_DARK, MOSS_LIGHT=MOSS_LIGHT, CAP=CAP, GILL=GILL)
glow = nearest_glow(_named, {"CAP": 1.4, "GILL": 0.6})

# where the mushrooms grow (traced x, z) and how big each is
MUSHROOMS = [((0.11, -0.13), 1.0), ((-0.18, 0.05), 0.8), ((0.05, 0.25), 1.15), ((-0.07, -0.33), 0.7)]
CAP_R = 0.040   # metres in the game, at size 1
CAP_H = 0.026
STEM_H = 0.024


def mossy(c, level=1):
    """How mossy the shell is at c (traced metres): 0 bare, 1 moss."""
    x, y, z = c
    rim = base.rim_y(z) + base.band_h(z)
    top = base.dome_y(0.0, z)
    # 0 at the marginals' top, 1 on the ridge; at the near level measured on
    # the dome under the face, so the faces sunk along a costal's seam take the
    # moss round them
    if level == 0 and y > rim and abs(x) < base.plan_hw(z):
        y = max(y, base.dome_y(x, z))
    up = (y - rim) / max(top - rim, 1e-3)
    edge = 0.44 + 0.22 * hash3(np.array([0.0, 2.3 * x, 3.1 * z]) * 2.0)  # patches reach down unevenly
    return 1.0 if up > edge else 0.0


def mushroom(m, level, at, n, k):
    """A cone of a cap over a stem, seated at `at` on the shell (normal n)."""
    r, h, sh = CAP_R * k, CAP_H * k, STEM_H * k
    up = unit(n * 0.5 + np.array([0.0, 1.0, 0.0]))
    a = unit(np.cross(up, np.array([0.0, 0.0, 1.0])))
    b = np.cross(up, a)
    rim_c = at + up * sh
    sides = 5 if level == 0 else 4
    ring = np.array([rim_c + (a * math.cos(t) + b * math.sin(t)) * r - up * 0.15 * h
                     for t in (2 * math.pi * q / sides + 0.4 for q in range(sides))])
    skin(m, [ring], lambda c, *_: CAP if (c - rim_c) @ up > -0.05 * h else GILL, start=rim_c - up * 0.2 * h,
         end=rim_c + up * h)
    if level == 0:
        stem = np.array([at + up * (sh * 0.9) + (a * math.cos(t) + b * math.sin(t)) * r * 0.28
                         for t in (2 * math.pi * q / 3 for q in range(3))])
        skin(m, [stem], lambda *_: GILL, start=at - up * 0.01 * k, end="flat")


def build(level=0, head_turn=20.0, rest=False):
    V, T, C = swapped(base, dict(COLOURS, SCALE=SCALE), base.build, level, head_turn, rest)
    C = np.array(C, float)
    a0, a1 = RANGES["carapace"]
    shell = np.all((T >= a0) & (T < a1), axis=1)
    for i in np.flatnonzero(shell):
        c = V[T[i]].mean(0) / SCALE
        if mossy(c, level):
            h = hash3(c * 13.7)
            col = MOSS_DARK if h < -0.35 else MOSS_LIGHT if h > 0.45 else MOSS
            C[i] = np.clip(col * (1 + 0.06 * hash3(c * 3.3)), 0, 1)
    # the mushrooms, on the moss, rigid with the body
    m = Model()
    for (x, z), k in MUSHROOMS:
        p = np.array([x, 2.0, z]) * SCALE
        hit, n = surface_hit(V, T[shell], p, np.array([0.0, -1.0, 0.0]))
        if hit is not None:
            mushroom(m, level, hit - n * 0.004, n, k)
    MV, MT, MC = m.arrays()
    RANGES["mushrooms"] = (len(V), len(V) + len(MV))
    TAGS.extend(["body"] * len(MV))
    return np.vstack([V, MV]), np.vstack([T, MT + len(V)]), np.vstack([C, MC])


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

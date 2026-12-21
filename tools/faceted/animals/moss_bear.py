"""Moss bear: the bear (bear.py) as the faerie wood's bear, no sheet.

library/creatures/moss_bear.json is `like: bear` at scale 1.15, so this is the
bear's mesh, rig and tables through `_form.swapped`, at the bear's SCALE times
1.15. The coat goes green-brown; the bear's back sheen (COAT_LIGHT) and hump
take the moss colour, and the body paints a ragged mantle of moss over the
back on top of that. Small flat tufts of moss stand on the back, and four pale
mushrooms grow out of it (the entry's `cap`, glowing 1.4, as its voxel boxes).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bear as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import hash3, mix, rgb, skin, smooth, surface_hit, unit  # noqa: E402

NAME = "moss_bear"
TITLE = "Moss bear"
GAME_CREATURE = "moss_bear"
SIZE = 1.15  # the entry's scale against the bear's
SCALE = base.SCALE * SIZE
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * SIZE)
REFS = {}
BONES = base.BONES
FEED = {"feed_head": -0.3, "feed_crouch": 0.1}  # the bigger head on the bear's neck: lower than the bear
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS

# library/creatures/moss_bear.json: bear 110,100,66; moss 74,116,50; cap 190,240,170 glowing 1.4
BEAR = rgb(110, 100, 66)
MOSS = rgb(74, 116, 50)
MOSS_LIGHT = rgb(100, 142, 66)
CAP = rgb(190, 240, 170)
STALK = rgb(150, 160, 120)
COLOURS = dict(
    COAT=BEAR, COAT_LIGHT=mix(BEAR, MOSS, 0.7), HUMP=MOSS, DARK=rgb(72, 64, 42), BELLY=rgb(66, 58, 40),
    FACE=rgb(112, 100, 68), MUZZLE=rgb(156, 140, 102), EAR_IN=rgb(58, 52, 36), PAW=rgb(62, 54, 38),
    CLAW=rgb(176, 166, 136),
)
ACCENTS = base.ACCENTS + [CAP]
glow = nearest_glow({**COLOURS, "MOSS": MOSS, "MOSS_LIGHT": MOSS_LIGHT, "CAP": CAP, "STALK": STALK,
                     "NOSE": base.NOSE, "LID": base.LID, "EYE": base.EYE}, dict(CAP=1.4))

_bear_colour = base.body_colour
_bear_body = base.body


def body_colour(c, *a):
    """The bear's colours, then a ragged mantle of moss over the back."""
    col = _bear_colour(c, *a)
    x, y, z = c
    mantle = smooth(0.92, 1.04, y) * smooth(-0.62, -0.48, z) * smooth(0.70, 0.58, z)
    rag = hash3(np.asarray(c) * 9.0)
    return mix(col, MOSS_LIGHT if rag > 0.7 else MOSS, mantle * (0.65 + 0.35 * rag))


# (x, z) on the back in the bear's traced metres; a tuft's radius
TUFTS = [(0.10, -0.36, 0.07), (-0.14, -0.22, 0.06), (0.05, -0.02, 0.08), (-0.08, 0.16, 0.06), (0.15, 0.30, 0.055),
         (-0.02, 0.44, 0.065), (0.20, -0.08, 0.05), (-0.20, 0.36, 0.05)]
# (x, z, cap radius, height) for the mushrooms: one on the shoulders, three down the back
CAPS = [(-0.06, -0.30, 0.080, 0.095), (0.12, 0.05, 0.064, 0.080), (-0.12, 0.30, 0.072, 0.090), (0.04, 0.52, 0.058, 0.072)]


def frame(n):
    a = unit(np.cross(n, np.array([0.0, 0.0, 1.0])))
    return a, unit(np.cross(n, a))


def tuft(m, HV, HT, x, z, r, level, k):
    c, n = surface_hit(HV, HT, np.array([x, 2.0, z]), np.array([0.0, -1.0, 0.0]))
    n = unit(n * 0.5 + np.array([0.0, 0.5, 0.0]))
    a, b = frame(n)
    sides = 5 if level == 0 else 4
    sunk, rim = [], []
    for q in range(sides):
        ang = 2 * math.pi * (q + 0.3 * k) / sides
        rr = r * (0.8 + 0.4 * ((q + k) % 2))
        d = a * math.cos(ang) + b * math.sin(ang)
        sunk.append(c + d * rr * 0.7 - n * 0.03)
        rim.append(c + d * rr + n * 0.012)
    col = MOSS_LIGHT if k % 2 else mix(MOSS, MOSS_LIGHT, 0.4)
    skin(m, [np.array(sunk), np.array(rim)], lambda *_: col, start="flat", end=c + n * 0.035)


def mushroom(m, HV, HT, x, z, r, h, level):
    c, n = surface_hit(HV, HT, np.array([x, 2.0, z]), np.array([0.0, -1.0, 0.0]))
    n = unit(n * 0.3 + np.array([0.0, 0.7, 0.0]))
    a, b = frame(n)
    sides = 6 if level == 0 else 5

    def ring(rr, up):
        return np.array([c + (a * math.cos(2 * math.pi * q / sides) + b * math.sin(2 * math.pi * q / sides)) * rr
                         + n * up for q in range(sides)])

    rows = [ring(r * 0.30, -0.03), ring(r * 0.28, h * 0.70), ring(r * 0.95, h * 0.78), ring(r, h * 0.92)]
    skin(m, rows, lambda c_, i, j: STALK if i < 1 else CAP, start="flat", end=c + n * (h * 1.12))


def body(m, level):
    """The bear's body, then moss tufts and mushrooms seated on its back."""
    _bear_body(m, level)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    tufts = TUFTS if level == 0 else TUFTS[:5]
    for k, (x, z, r) in enumerate(tufts):
        tuft(m, HV, HT, x, z, r, level, k)
    for x, z, r, h in CAPS:
        mushroom(m, HV, HT, x, z, r, h, level)


NAMES = {**COLOURS, "SCALE": SCALE, "body_colour": body_colour, "body": body}


def build(level=0, head_turn=20.0, rest=False):
    """bear.build with this module's colours, mantle, tufts and caps at SCALE."""
    return swapped(base, NAMES, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

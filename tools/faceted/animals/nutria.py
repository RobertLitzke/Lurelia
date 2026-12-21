"""Nutria (coypu): the capybara (capybara.py) reshaped into a big water rat, no sheet.

library/creatures/nutria.json is `like: capybara` with its own rig of the same
bones (neck, head, two ears, one bone a leg, no tail bone), so this is the
capybara's code through `_form.swapped`, its tables rewritten in the
capybara's frame (a nutria drawn at a capybara's length, 1.2 m nose to rump)
and the whole scaled down (SCALE) to the voxel nutria's size. Against the
capybara: a hunched body whose back rises to the hips, short legs with big
hind feet, a small blunt head held low with a white whiskered muzzle, small
round ears, two orange incisors (one small wedge under the nose), and a long
round tapering tail trailing to the ground. With no tail bone, the tail is
built with the body and tagged `body`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import capybara as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, mix, path_frames, place, poly, rgb, skin, smooth  # noqa: E402

NAME = "nutria"
TITLE = "Nutria"
GAME_CREATURE = "nutria"
SCALE = 0.42
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
REFS = {}

# ------------------------------------------------------------------ colours (the entry's)

COAT = rgb(110, 82, 56)
WHITE = rgb(206, 190, 164)
COLOURS = dict(
    COAT=COAT, COAT_TOP=rgb(124, 94, 64), COAT_LOW=mix(COAT, rgb(128, 96, 60), 0.5), BELLY=rgb(128, 96, 60),
    FACE=COAT, BROW=mix(COAT, rgb(90, 66, 46), 0.4), CHEEK=mix(COAT, rgb(128, 96, 60), 0.5),
    MUZZLE=WHITE, NOSE=rgb(36, 28, 24), JAW=mix(WHITE, COAT, 0.15), EYE=rgb(20, 14, 12),
    LEG=mix(COAT, rgb(36, 28, 24), 0.3), FOOT=rgb(70, 56, 48), CLAW=rgb(40, 32, 28),
    EAR_IN=rgb(70, 52, 40), EAR_OUT=COAT,
)
TAIL_COL = rgb(78, 62, 54)
TUSK = rgb(214, 140, 40)
ACCENTS = [COLOURS["NOSE"], COLOURS["EYE"], TUSK]

# ------------------------------------------------------------------ tables (the capybara's frame)

BODY = [  # a hunched back rising to the hips, a low belly
    (-0.36, 0.46, 0.26, 0.11, 0.45),
    (-0.30, 0.50, 0.19, 0.16, 0.45),
    (-0.22, 0.52, 0.15, 0.19, 0.50),
    (-0.10, 0.56, 0.13, 0.21, 0.55),
    (0.02, 0.60, 0.12, 0.22, 0.60),
    (0.14, 0.62, 0.12, 0.225, 0.62),
    (0.24, 0.62, 0.14, 0.22, 0.60),
    (0.32, 0.59, 0.17, 0.20, 0.55),
    (0.38, 0.54, 0.21, 0.17, 0.55),
    (0.43, 0.48, 0.25, 0.13, 0.55),
    (0.46, 0.42, 0.28, 0.08, 0.55),
    (0.475, 0.37, 0.30, 0.04, 0.55),
]
NECK = [
    (-0.28, 0.50, 0.22, 0.14),
    (-0.36, 0.49, 0.25, 0.12),
    (-0.43, 0.47, 0.30, 0.10),
]
HEAD_BACK = np.array([0.0, 0.44, -0.42])
HEAD_NOSE = np.array([0.0, 0.34, -0.74])
HEAD = [  # small and blunt
    (-0.12, (0.100, 0.085, 0.110, 0.94, 0.82)),
    (0.05, (0.105, 0.090, 0.120, 0.95, 0.84)),
    (0.27, (0.100, 0.090, 0.100, 0.97, 0.86)),
    (0.46, (0.086, 0.080, 0.086, 0.97, 0.90)),
    (0.66, (0.070, 0.066, 0.076, 0.97, 0.92)),
    (0.83, (0.058, 0.052, 0.063, 0.98, 0.94)),
    (0.96, (0.044, 0.036, 0.042, 0.98, 0.95)),
]
EAR_BASE = np.array([0.072, 0.505, -0.43])
EAR_TIP = np.array([0.092, 0.550, -0.42])

FORE = [
    (0.11, -0.24, 0.40, 0.050, 0.070, 0.070),
    (0.12, -0.24, 0.30, 0.060, 0.080, 0.080),
    (0.125, -0.245, 0.18, 0.050, 0.065, 0.065),
    (0.125, -0.25, 0.10, 0.042, 0.050, 0.050),
    (0.12, -0.255, 0.05, 0.038, 0.045, 0.045),
    (0.12, -0.27, 0.022, 0.045, 0.070, 0.045),
    (0.12, -0.295, 0.0, 0.050, 0.075, 0.050),
]
HIND = [  # big webbed hind feet
    (0.12, 0.28, 0.45, 0.070, 0.10, 0.10),
    (0.135, 0.27, 0.32, 0.080, 0.13, 0.12),
    (0.14, 0.30, 0.20, 0.065, 0.09, 0.07),
    (0.135, 0.34, 0.11, 0.050, 0.05, 0.045),
    (0.13, 0.34, 0.05, 0.045, 0.045, 0.04),
    (0.13, 0.30, 0.022, 0.060, 0.10, 0.05),
    (0.13, 0.28, 0.0, 0.065, 0.11, 0.06),
]

TAIL = [  # centre, radius: from inside the rump down to the ground and trailing back
    ((0.0, 0.36, 0.40), 0.060), ((0.0, 0.29, 0.48), 0.052), ((0.0, 0.21, 0.57), 0.044), ((0.0, 0.14, 0.67), 0.036),
    ((0.0, 0.09, 0.77), 0.028), ((0.0, 0.06, 0.86), 0.020), ((0.0, 0.045, 0.93), 0.013),
]
TAIL_TIP = (0.0, 0.04, 0.98)


def body_colour(c, *_):
    P = COLOURS
    col = mix(P["COAT"], P["COAT_TOP"], smooth(0.48, 0.60, c[1]))
    col = mix(col, P["COAT_LOW"], 0.8 * smooth(0.30, 0.22, c[1]))
    return mix(col, P["BELLY"], smooth(0.22, 0.15, c[1]))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, r, r, math.pi / 2)) for p, (t, u, v), (_, r) in zip(path, fr, rows)]

    def col(c, i, j):  # the bare scaly tail: faint bands
        return TAIL_COL * (1.0 + 0.06 * ((i + j) % 2)) if i >= 1 else mix(COAT, TAIL_COL, 0.5)

    skin(m, rings, col, start="flat", end=TAIL_TIP, seed=7, organic=base.ORGANIC)


def body(m, level):
    """The capybara's body on this module's rows and end points, then the tail (tagged body too)."""
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 4, 6, 8, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(base.section(top, bot, w, k, level, i))])
             for i, (z, top, bot, w, k) in enumerate(rows)]
    skin(m, rings, body_colour, start=(0, 0.36, -0.40), end=(0, 0.335, 0.49), organic=base.ORGANIC)
    tail(m, level)


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2) if level == 0 else (0, 2))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(base.neck_half(a, w, a))]))
    P = COLOURS
    skin(m, rings, lambda c, *_: mix(P["COAT_LOW"], P["COAT"], smooth(0.28, 0.42, c[1])), start="flat",
         end=(0, 0.40, -0.46), seed=1, organic=base.ORGANIC)


def head(m, level):
    """The capybara's head on these rows, then the incisors: one orange wedge
    under the nose's front, sunk into the lips."""
    _capy_head(m, level)
    tip = base.head_at(0.97)
    top, bot = tip[1] - 0.022, tip[1] - 0.066
    z0, z1 = tip[2] + 0.036, tip[2] + 0.012
    w = 0.020
    rings = [np.array([(-w, top, z0), (w, top, z0), (w, top, z1), (-w, top, z1)]),
             np.array([(-w * 0.9, bot, z0 - 0.004), (w * 0.9, bot, z0 - 0.004), (w * 0.9, bot, z1 - 0.008),
                       (-w * 0.9, bot, z1 - 0.008)])]
    skin(m, rings, lambda *_: TUSK, start="flat", end="flat")


_capy_head = base.head

# ------------------------------------------------------------------ rig (the capybara's frame)

K = SCALE / base.SCALE  # blends are game metres: the capybara's, scaled
BONES = [
    ("body", None, (0.0, 0.35, 0.0), 0.0),
    ("neck", "body", (0.0, 0.44, -0.28), 0.20 * K),
    ("head", "neck", (0.0, 0.45, -0.42), 0.07 * K),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02 * K),
    ("ear_r", "head", tuple(EAR_BASE), 0.02 * K),
    ("leg_fl", "body", (-0.12, 0.38, -0.24), 0.10 * K),
    ("leg_fr", "body", (0.12, 0.38, -0.24), 0.10 * K),
    ("leg_hl", "body", (-0.13, 0.42, 0.28), 0.10 * K),
    ("leg_hr", "body", (0.13, 0.42, 0.28), 0.10 * K),
]
FEED = {"feed_head": -0.7}

HEAD_FOCUS = (0.0, 0.42 * SCALE, -0.60 * SCALE)
EYE_S = base.EYE_S
EYE_UP = 0.066


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


SWAP = dict(BODY=BODY, NECK=NECK, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EAR_BASE=EAR_BASE,
            EAR_TIP=EAR_TIP, FORE=FORE, HIND=HIND, BONES=BONES, body_colour=body_colour, body=body, neck=neck,
            head=head, **COLOURS)


def build(level=0, head_turn=15.0, rest=False):
    """capybara.build with this module's tables, colours and parts at SCALE."""
    return swapped(base, SWAP, base.build, level, head_turn, None, rest, SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

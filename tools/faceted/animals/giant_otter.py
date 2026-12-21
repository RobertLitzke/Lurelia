"""Giant otter: the river otter (otter.py) made long, low and dark, no sheet.

library/creatures/giant_otter.json has its own rig: the otter's plus a `neck`
bone and a two-bone tail (`tail`, `tail_tip`). So this is the otter's code
through `_form.swapped`, with:

- the neck skin tagged `neck+head` and the tail `tail+tail_tip`;
- the build bent into a giant otter's proportions after it is made (`deform`):
  the body and tail stretched to 1.12 along the spine and the body and legs
  lowered to 0.74, while the head and the top of the neck only drop, rigid,
  so the eyes and ears keep their shape;
- a broad flat head a little lower over the eyes, big flat webbed feet, and a
  long tail thick at the root and flattened into a paddle;
- dark chocolate all over, a paler muzzle, and the cream throat patch broken
  into blotches (the entry: blotched differently on every animal; the game
  draws them all alike).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import otter as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, path_frames, place, poly, rgb, skin, smooth  # noqa: E402

NAME = "giant_otter"
TITLE = "Giant otter"
GAME_CREATURE = "giant_otter"
SCALE = 1.32
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
REFS = {}

# ------------------------------------------------------------------ proportions

ZK = 1.12   # along the spine, behind the chest front
SQ = 0.74   # the body and legs' height
DROP = 0.15  # the head and the top of the neck drop this far (traced m), rigid
Z0 = -0.20  # the stretch runs back from here


def deform(P):
    """Traced metres -> the giant otter's, point by point."""
    P = np.array(P, float)
    x, y, z = P[..., 0], P[..., 1], P[..., 2]
    w = np.clip((z - Z0) / (-0.27 - Z0), 0, 1)
    w = w * w * (3 - 2 * w)
    v = np.clip((y - 0.12) / 0.12, 0, 1)
    w = w * v * v * (3 - 2 * v)
    y2 = (1 - w) * (SQ * y) + w * (y - DROP)
    z2 = np.where(z > Z0, Z0 + (z - Z0) * ZK, z)
    return np.stack([x, y2, z2], -1)


# ------------------------------------------------------------------ colours (the entry's)

COAT = rgb(66, 44, 32)
DARK = rgb(48, 32, 24)
MUZZLE = rgb(92, 68, 52)
COLOURS = dict(
    COAT=COAT, COAT_LIGHT=rgb(90, 64, 48), COAT_DARK=DARK, BELLY=rgb(82, 56, 40), CREAM=rgb(232, 220, 188),
    CHEST=rgb(214, 200, 168), LEG=mix(COAT, DARK, 0.4), PAW=mix(DARK, rgb(0, 0, 0), 0.1),
    CLAW=mix(DARK, rgb(0, 0, 0), 0.25), EAR_IN=mix(DARK, rgb(0, 0, 0), 0.3), NOSE=rgb(28, 20, 16),
    LID=rgb(20, 14, 12), EYE=rgb(10, 7, 6),
)
ACCENTS = [COLOURS[n] for n in ("NOSE", "LID", "EYE", "CREAM")]

# ------------------------------------------------------------------ tables (the otter's frame, before deform)

HEAD = [(s, (w, a * 0.88, b, brow, jaw, ruff, top)) for s, (w, a, b, brow, jaw, ruff, top) in base.HEAD]

FORE = list(base.FORE)
FORE[5] = (0.082, -0.196, 0.008, 0.046, 0.072, 0.030)  # big flat webbed paws
FORE[6] = (0.082, -0.199, 0.0, 0.046, 0.077, 0.030)
HIND = list(base.HIND)
HIND[5] = (0.086, 0.208, 0.008, 0.050, 0.074, 0.036)
HIND[6] = (0.086, 0.208, 0.0, 0.050, 0.080, 0.036)

TAIL = [  # centre, half-depth, half-width: thick at the root, then a flat paddle held low
    ((0.0, 0.245, 0.250), 0.068, 0.080),
    ((0.0, 0.208, 0.300), 0.058, 0.072),
    ((0.0, 0.176, 0.350), 0.048, 0.066),
    ((0.0, 0.150, 0.400), 0.042, 0.062),
    ((0.0, 0.128, 0.450), 0.032, 0.060),
    ((0.0, 0.110, 0.500), 0.025, 0.058),
    ((0.0, 0.096, 0.550), 0.019, 0.054),
    ((0.0, 0.086, 0.600), 0.014, 0.046),
    ((0.0, 0.080, 0.645), 0.010, 0.032),
    ((0.0, 0.077, 0.680), 0.007, 0.016),
]


def throat(c):
    """The cream throat patch, broken into blotches of coat."""
    x, y, z = c
    if not (y < base.throat_line(z) and abs(x) < 0.044 + 0.35 * (base.throat_line(z) - y)) or z > -0.13:
        return False
    return hash3(np.array([x * 31.0, y * 23.0, z * 27.0])) < 0.35


def face_colour(c):
    x, y, z = c
    s = base.head_s(z)
    ay = base.HEAD_BACK[1] + (base.HEAD_NOSE[1] - base.HEAD_BACK[1]) * s
    P = COLOURS
    if s >= 0.91 and y > ay - 0.012 and abs(x) < 0.024:
        return P["NOSE"]
    if s > 0.30 and y < ay - 0.040 + 0.020 * s and hash3(np.array([x * 29.0, y * 21.0, z * 25.0])) < 0.45:
        return P["CREAM"]  # cream on the chin and under the jaw, blotched
    col = mix(COAT, P["COAT_LIGHT"], 0.5 * smooth(ay + 0.03, ay + 0.06, y))
    return mix(col, MUZZLE, smooth(0.66, 0.80, s) * smooth(ay + 0.03, ay - 0.01, y))


def neck(m, level):
    m.tag = "neck+head"
    _otter_neck(m, level)


_otter_neck = base.neck


def tail(m, level):
    """The otter's tail on this module's rows, tagged on both tail bones."""
    m.tag = "tail+tail_tip"
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 8, 9)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, wx, wy, np.pi / 2)) for p, (t, u, v), (_, wy, wx) in zip(path, fr, rows)]

    def col(c, i, j):
        lit = smooth(-0.01, 0.02, (c - path[min(max(i, 0), len(path) - 1)]) @ np.array([0, 1.0, 0]))
        return mix(COLOURS["COAT_DARK"], COAT, 0.6 * lit)

    end = path[-1] + (path[-1] - path[-2]) * 0.5
    skin(m, rings, col, start="flat", end=tuple(end), seed=7, organic=base.ORGANIC)


# ------------------------------------------------------------------ rig (traced metres, before deform)

EAR_BASE = base.EAR_BASE
BONES_TRACED = [
    ("body", None, (0.0, 0.27, 0.02), 0.0),
    ("neck", "body", (0.0, 0.34, -0.160), 0.08),
    ("head", "neck", (0.0, 0.40, -0.250), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.01),
    ("ear_r", "head", tuple(EAR_BASE), 0.01),
    ("leg_fl", "body", (-0.085, 0.30, -0.145), 0.05),
    ("leg_fr", "body", (0.085, 0.30, -0.145), 0.05),
    ("leg_hl", "body", (-0.090, 0.30, 0.180), 0.05),
    ("leg_hr", "body", (0.090, 0.30, 0.180), 0.05),
    ("tail", "body", (0.0, 0.26, 0.255), 0.04),
    ("tail_tip", "tail", (0.0, 0.140, 0.420), 0.06),
]
# export.py and posed.py read BONES in the built model's frame: the joints deformed
BONES = [(b, p, tuple(deform(j)), blend * SCALE) for b, p, j, blend in BONES_TRACED]
FEED = {"feed_head": -0.55, "feed_crouch": 0.0}
BACK_POSE = dict(base.BACK_POSE, head=(-0.5, 0.0, 0.0), neck=(-0.45, 0.0, 0.0), tail_tip=(-0.2, 0.0, 0.0))

HEAD_FOCUS = tuple(deform(np.array([0.0, 0.40, -0.36])) * SCALE)
EYE_S, EYE_UP = 0.0, 0.0
HEAD_BACK = deform(base.HEAD_BACK)
HEAD_NOSE = deform(base.HEAD_NOSE)


def head_at(s):
    e = base.head_at(base.EYE_S) + np.array([0.0, base.EYE_UP, 0.0])
    return deform(e)


SWAP = dict(SCALE=1.0, HEAD=HEAD, FORE=FORE, HIND=HIND, BONES=BONES_TRACED, throat=throat, face_colour=face_colour,
            neck=neck, tail=tail, **COLOURS)


def build(level=0, head_turn=12.0, rest=False):
    """otter.build with this module's tables and colours at the traced size, then
    deformed into the giant otter's proportions and scaled."""
    V, T, C = swapped(base, SWAP, base.build, level, head_turn, rest)
    J = {b: deform(j) * SCALE for b, j in JOINTS.items()}
    JOINTS.clear()
    JOINTS.update(J)
    return deform(V) * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

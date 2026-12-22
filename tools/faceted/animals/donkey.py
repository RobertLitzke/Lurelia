"""Donkey (feral burro), from the horse (horse.py) with no sheet.

The horse's mesh and rig, bent into a donkey by a smooth warp of the built
model (`warp`): the legs a fifth shorter, the body a little shorter, the head
a sixth larger and the neck carried lower. Being one continuous map of space,
the warp keeps every join the horse has. Its own parts: long upright ears
(rabbit-style spoons, dark tips), a short upright brush of a mane (as the
foal's), a thin tail ending in a dark tuft, no forelock. Colours from
library/creatures/donkey.json: grey-brown coat, a pale muzzle, eye rings and
belly, a dark stripe down the back and a dark cross over the shoulders.

The voxel donkey is `like` horse at 0.72 and shares its rig.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import horse as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, Model, mix, path_frames, place, poly, rgb, skin, smooth, unit, full_ring  # noqa: E402,F401

NAME = "donkey"
TITLE = "Donkey"
GAME_CREATURE = "donkey"
SCALE = 1.0  # set below, once the warp is known
REFS = {}
ORGANIC = base.ORGANIC

COLOURS = dict(
    COAT=rgb(140, 118, 96),
    COAT_TOP=rgb(150, 128, 106),
    BELLY=rgb(206, 192, 172),
    SHADE=rgb(150, 132, 114),
    FACE=rgb(136, 116, 96),
    BLAZE=rgb(136, 116, 96),     # no blaze: the face's own colour
    MUZZLE=rgb(210, 196, 176),
    NOSE=rgb(48, 38, 32),
    MANE=rgb(74, 58, 40),
    MANE_DARK=rgb(56, 44, 32),
    HOOF=rgb(52, 44, 38),
    TAIL_TOP=rgb(132, 112, 92),
    TAIL_HAIR=rgb(60, 48, 36),
    EAR_IN=rgb(196, 184, 166),
    EAR_DARK=rgb(48, 38, 32),
    LID=rgb(40, 30, 26),
)
PALE = COLOURS["MUZZLE"]
DARK = rgb(64, 50, 40)  # the stripe down the back and the shoulder cross
ACCENTS = [COLOURS["NOSE"], COLOURS["LID"], base.EYE, COLOURS["HOOF"]]


def vsmooth(e0, e1, x):
    t = np.clip((np.asarray(x, float) - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


# ------------------------------------------------------------------ the warp (horse metres -> donkey metres)

HEAD_PIVOT = np.array([0.0, 1.57, -1.05])  # the horse's head joint
HEAD_K = 0.17                               # the head this much larger
NECK_PIVOT = np.array([0.0, 1.15, -0.50])
NECK_DROP = math.radians(9.0)               # the neck and head carried this much lower
LEG_CUT = 0.20                              # the legs this much shorter (the drop at the belly and above)
Z_K = 0.87                                  # the body this much shorter


def warp(P):
    P = np.array(P, float)
    one = P.ndim == 1
    P = P.reshape(-1, 3).copy()
    # a bigger head, about the head joint, fading in along the upper neck
    w = vsmooth(-0.86, -1.04, P[:, 2])[:, None]
    P = HEAD_PIVOT + (P - HEAD_PIVOT) * (1.0 + HEAD_K * w)
    # the neck carried lower: turned nose-down about its root, by a share that grows forward
    a = NECK_DROP * vsmooth(-0.52, -0.95, P[:, 2])
    d = P - NECK_PIVOT
    ca, sa = np.cos(a), np.sin(a)
    P[:, 1] = NECK_PIVOT[1] + d[:, 1] * ca + d[:, 2] * sa
    P[:, 2] = NECK_PIVOT[2] - d[:, 1] * sa + d[:, 2] * ca
    # shorter legs: everything from the belly up drops, the legs shrink under it
    P[:, 1] = P[:, 1] - np.interp(P[:, 1], [0.0, 0.85, 1.0, 1.15], [0.0, 0.85 * LEG_CUT, 0.975 * LEG_CUT, LEG_CUT])
    P[:, 2] *= Z_K
    return P[0] if one else P


# ------------------------------------------------------------------ parts (in horse metres, before the warp)

# The body: the horse's rings, with the withers ring swapped for two on the shoulder cross's edges
CROSS = (-0.47, -0.395)
BODY = [r for r in base.BODY if r[0] != -0.42]
for _z in CROSS:
    BODY.append((_z,) + tuple(float(np.interp(_z, [r[0] for r in base.BODY], [r[k] for r in base.BODY])) for k in range(1, 5)))
BODY.sort()


def in_cross(c, leg=False):
    """The cross over the shoulders: a band down each side from the withers. On the
    shoulder mass (leg=True), whose faces are larger, the band takes a little more."""
    if leg:
        return CROSS[0] - 0.05 < c[2] < CROSS[1] and c[1] > 1.15
    return CROSS[0] + 0.004 < c[2] < CROSS[1] - 0.004 and c[1] > 1.13


def body_colour(c, i=None, j=None):
    y = c[1]
    col = mix(base.BELLY, base.COAT, smooth(0.82, 1.02, y))
    col = mix(col, base.COAT_TOP, smooth(1.20, 1.36, y))
    if in_cross(c, leg=i is None):
        return DARK
    if j is not None and abs(c[0]) < 0.07 and c[1] > 1.25 and -0.60 < c[2] < 0.62:
        return DARK  # the stripe down the back: the narrow faces either side of the spine
    return col


MANE_ROWS = [  # z, height above the crest, half-thickness: a short upright brush
    (-1.08, 0.03, 0.020),
    (-1.00, 0.075, 0.026),
    (-0.88, 0.085, 0.028),
    (-0.74, 0.085, 0.028),
    (-0.60, 0.07, 0.026),
    (-0.48, 0.03, 0.020),
]


def mane(m, level):
    zs = [r[0] for r in MANE_ROWS]
    n = 7 if level == 0 else 5
    rings = []
    for i, z in enumerate(np.linspace(MANE_ROWS[0][0], MANE_ROWS[-1][0], n)):
        h, t = (np.interp(z, zs, [r[k] for r in MANE_ROWS]) for k in (1, 2))
        h *= (1.0 if i % 2 == 0 else 0.78) if level == 0 else 1.0
        _, crest = base.neck_side(z, 0.0)
        half = [(0.0, crest + h), (t * 0.6, crest + h * 0.6), (t, crest + 0.005), (t * 0.9, crest - 0.04),
                (0.0, crest - 0.05)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))

    def col(c, i, j):
        return mix(base.MANE, base.MANE_DARK, 0.5 if (i + j) % 3 == 0 else 0.0)

    skin(m, rings, col, start="flat", end="flat", jitter=0.003 if level == 0 else 0.0, seed=9, organic=0.6 * ORGANIC)


EAR_BASE = np.array([0.062, 1.70, -1.115])
EAR_TIP = np.array([0.15, 1.99, -1.19])


def ear(m, level, side):
    """A long ear, upright and a little out, a spoon open to the front (rabbit.py):
    pale inside, dark along the tip."""
    s3 = np.array([side, 1.0, 1.0])
    base_p, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base_p)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base_p)
    rows = [(-0.30, 0.020, 0.018), (0.08, 0.040, 0.026), (0.38, 0.052, 0.026), (0.66, 0.044, 0.022), (0.88, 0.022, 0.012)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base_p + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base_p) @ axis / L
        if f > 0.80:
            return base.EAR_DARK
        if j in (0, 1, 2) and 0.05 < f < 0.80:
            return base.EAR_IN
        return mix(base.FACE, base.EAR_DARK, 0.5 * smooth(0.55, 0.8, f))

    skin(m, rings, col, start="flat", end=base_p + axis * L * 1.0)


def forelock(m, level):
    pass  # a donkey has next to none


TAIL = [  # centre line from inside the rump, hanging close to the buttocks, a tuft at the end
    ((0.0, 1.22, 0.60), 0.040, 0.040),
    ((0.0, 1.23, 0.685), 0.042, 0.040),
    ((0.0, 1.10, 0.745), 0.030, 0.030),
    ((0.0, 0.88, 0.775), 0.024, 0.024),
    ((0.0, 0.68, 0.79), 0.040, 0.040),
    ((0.0, 0.56, 0.795), 0.050, 0.046),
    ((0.0, 0.47, 0.80), 0.030, 0.030),
]


def tail(m, level):
    rows = base.TAIL if False else TAIL
    if level:
        rows = [rows[i] for i in (0, 1, 3, 5, 6)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(5, w, d, math.pi / 2)) for p, (t, u, v), (_, w, d) in zip(path, fr, rows)]

    def col(c, *_):
        return base.TAIL_HAIR if c[1] < 0.72 else base.TAIL_TOP

    skin(m, rings, col, start="flat", end=(0.0, 0.42, 0.80), jitter=0.004 if level == 0 else 0.0, seed=7,
         organic=0.5 * ORGANIC)


# ------------------------------------------------------------------ face markings, after the build

def paint_head(V, T, C):
    """Pale muzzle back to the cheek, pale rings round the eyes."""
    h0, h1 = base.RANGES["head"]
    eyes = []
    for side in (-1, 1):
        t, u, v = path_frames([base.head_at(base.EYE_S - 0.02), base.head_at(base.EYE_S + 0.02)])[0]
        w, a, b, *_ = dict(base.HEAD)[base.EYE_S]
        e = base.head_at(base.EYE_S) + v * (0.42 * a) + u * side * w
        eyes.append(e)
    keep = [np.asarray(x, float) for x in (base.EYE, COLOURS["LID"], COLOURS["NOSE"])]
    C = C.copy()
    for k, tri in enumerate(T):
        if not (h0 <= tri[0] < h1):
            continue
        if any(np.abs(C[k] - x).max() < 0.08 for x in keep):
            continue
        c = V[tri].mean(0)
        s = float((c - base.HEAD_BACK) @ (base.HEAD_NOSE - base.HEAD_BACK) / np.sum((base.HEAD_NOSE - base.HEAD_BACK) ** 2))
        if s > 0.64:
            C[k] = PALE
        elif min(np.linalg.norm(c - e) for e in eyes) < 0.062:
            C[k] = mix(PALE, base.FACE, 0.45)
    return C


# ------------------------------------------------------------------ rig

BONES = []
for _b, _p, _j, _blend in base.BONES:
    if _b == "neck":
        _j, _blend = (0.0, 1.00, -0.47), 0.16  # its graze numbers were set on this joint; the horse's is lower now
    BONES.append((_b, _p, tuple(warp(np.array(_j))), _blend))
_ear = warp(EAR_BASE)
BONES = [(b, p, (tuple(_ear * np.array([-1.0, 1, 1])) if b == "ear_l" else tuple(_ear) if b == "ear_r" else j), L)
         for b, p, j, L in BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = {}
FEED = {"feed_head": 0.02}  # the muzzle touches the grass at the top of the nibble (feed_head + 0.08)

HEAD_BACK = warp(base.HEAD_BACK)
HEAD_NOSE = warp(base.HEAD_NOSE)
EYE_S = base.EYE_S


def head_at(s):
    return warp(base.head_at(s))


def _build(level, head_turn, rest):
    names = dict(COLOURS, SCALE=1.0, BODY=BODY, body_colour=body_colour, mane=mane, ear=ear, forelock=forelock,
                 tail=tail, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP)

    def go():
        V, T, C = base.build(level, 0.0, rest)
        C = paint_head(V, T, C)
        if head_turn and not rest:
            V = base.turn_head(V, base.RANGES["neck"][0], base.RANGES["head"][0], base.RANGES["forelock"][1], head_turn)
        return V, T, C

    return swapped(base, names, go)


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    V, T, C = _build(level, head_turn, rest)
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return warp(V) * SCALE, T, C


# The voxel donkey stands 1.79 m to the ear tips: SCALE brings the warped horse to that.
_V, _, _ = _build(0, 0.0, True)
SCALE = round(1.793 / float(warp(_V)[:, 1].max()), 4)
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]
HEAD_FOCUS = tuple(head_at(0.35) * SCALE)
del _V

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}, SCALE {SCALE}")

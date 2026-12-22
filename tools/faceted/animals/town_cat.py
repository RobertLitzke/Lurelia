"""A town's cat, a grey tabby: the cougar (cougar.py) at a house cat's size, with a
bigger, rounder head set close on a short neck, a short muzzle, pointed ears, thin
legs, the tail carried up, and the tiger's stripes over the back. No sheet."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _cat  # noqa: E402
import cougar as base  # noqa: E402
import kit  # noqa: E402
import tiger  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, path_frames, place, poly, rgb, skin, smooth, unit  # noqa: E402

NAME = "town_cat"
TITLE = "Town cat (tabby)"
GAME_CREATURE = "town_cat"
MAX_TRIS = (1154, 630)  # (near, far) after export: no more than the model it replaced
K = 0.36
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS, RANGES, TAGS, JOINTS = base.REFS, base.RANGES, base.TAGS, base.JOINTS
FEED = base.FEED
head_at, EYE_S, HEAD_BACK, HEAD_NOSE = base.head_at, base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE
EYE_UP = base.EYE_UP * 1.12

GREY, DARK, PALE = rgb(142, 128, 112), rgb(78, 68, 60), rgb(222, 212, 196)
COLOURS = dict(COAT=GREY, COAT_TOP=mix(GREY, DARK, 0.45), BELLY=mix(GREY, PALE, 0.6), CREAM=PALE, PAW=PALE, FACE=GREY, BROW=mix(GREY, DARK, 0.5),
               MUZZLE=PALE, CHIN=PALE, NOSE=rgb(184, 116, 108), EAR_BACK=mix(GREY, DARK, 0.6), TUFT=DARK, IRIS=rgb(150, 168, 70))
ACCENTS = [COLOURS["NOSE"], base.DARK, base.LID, base.EYE, COLOURS["IRIS"]]

HEAD_PTS = _cat.shaped(x=1.18, y=1.22, z=1.05, down=1.05, muzzle=(0.88, 0.90, -8, 0), eyes=1.30)
BODY = [(z, top, bot + 0.02, w * 0.94, k) for z, top, bot, w, k in base.BODY]
FORE = [(x, z, y, w * (0.80 if y < 0.45 else 0.95), f * (0.80 if y < 0.45 else 0.95), b * (0.80 if y < 0.45 else 0.95)) for x, z, y, w, f, b in base.FORE]
HIND = [(x, z, y, w * (0.82 if y < 0.35 else 0.95), f * (0.82 if y < 0.35 else 0.95), b * (0.82 if y < 0.35 else 0.95)) for x, z, y, w, f, b in base.HIND]
# carried straight up from the rump, the tip curling forward
TAIL = [((0.0, 0.80, 0.40), 0.040), ((0.0, 0.83, 0.50), 0.042), ((0.0, 0.93, 0.565), 0.040), ((0.0, 1.05, 0.585), 0.038),
        ((0.0, 1.17, 0.585), 0.037), ((0.0, 1.29, 0.575), 0.036), ((0.0, 1.40, 0.55), 0.034), ((0.0, 1.48, 0.50), 0.028)]
TAIL_TIP = (0.0, 1.51, 0.455)
EAR_BASE = np.array([0.108, 0.930, -0.690])
EAR_TIP = np.array([0.168, 1.062, -0.700])
L = {"ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02 * K), "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.02 * K)}
L["tail"] = ("tail", "body", (0.0, 0.80, 0.44), 0.05 * K)
BONES = [L.get(b, (b, p, j, w * K)) for b, p, j, w in base.BONES]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(base.BELLY, base.COAT, smooth(0.44, 0.54, y))
    col = mix(col, base.COAT_TOP, smooth(0.78, 0.84, y))
    return mix(col, base.CREAM, smooth(-0.44, -0.54, z) * smooth(0.64, 0.56, y))


def ear(m, level, side):
    """A pointed ear, open forward: a flat front, pale inside, and a ridge behind."""
    s3 = np.array([side, 1.0, 1.0])
    b, tip = EAR_BASE, EAR_TIP
    axis = unit(tip - b)
    face = unit(np.array([0.45, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    rings = []
    for f, w, th in ((-0.25, 0.066, 0.030), (0.10, 0.060, 0.026), (0.60, 0.030, 0.014)):
        p = b + (tip - b) * f
        rings.append(np.array([(p + across * a * w - face * c * th) * s3 for a, c in ((1, 0), (0, 0.35), (-1, 0), (0, 1.2))]))
    fit, kit.RING_FIT = kit.RING_FIT, False
    skin(m, rings, lambda c, i, j: mix(base.CREAM, base.NOSE, 0.35) if j in (0, 1) else base.EAR_BACK, start="flat", end=tip * s3)
    kit.RING_FIT = fit


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 5, 7)]
    path = [np.array(p) for p, _ in rows]
    rings = [place(p, u, v, poly(5 if level == 0 else 4, w, w, 0.5)) for p, (t, u, v), (_, w) in zip(path, path_frames(path, flip_up=False), rows)]
    skin(m, rings, lambda c, i, j: base.TUFT if i % 2 or c[1] > 1.45 else base.COAT, start="flat", end=TAIL_TIP)


STRIPES = [(-0.30, 78), (-0.18, 92), (-0.06, 84), (0.06, 96), (0.18, 86), (0.30, 92), (0.41, 80)]


def marks(m, level, name, args, rest):
    if name != "body":
        return
    PV, PT = base.part_mesh(m)
    pieces = []
    for i, (z, deg) in enumerate(STRIPES if level == 0 else STRIPES[::2]):
        _, yc = base.body_point(z, 0.5)
        pieces.append(swapped(tiger, dict(STRIPE=mix(base.COAT, base.TUFT, 0.8)), tiger.band, PV, PT, z, yc, deg, 0.024, i))
    base.add_pieces(m, [q for q in pieces if q])


SWAP = dict(COLOURS, SCALE=SCALE, BONES=BONES, HEAD_PTS=HEAD_PTS, HEAD_OVER={}, BODY=BODY, FORE=FORE, HIND=HIND, TAIL=TAIL, TAIL_TIP=TAIL_TIP, ear=ear, tail=tail, MARKS=marks,
            EYE_KW=dict(at=(0.05, 0.05), iris=0.80, pupil=0.45), body_colour=body_colour)


def build(level=0, head_turn=18.0, rest=False):
    return swapped(base, SWAP, base.build, level, head_turn, rest)

"""Brown-throated three-toed sloth: the macaque (macaque.py) reshaped, no sheet.

library/creatures/sloth.json is `like: monkey` (the macaque's rig), so this is
built through `_form.swapped` on the macaque's code and side-panel pixel frame
(Z(), Y() and K there). Against the macaque: a broad, deep, rounded body in a
shaggy grey-brown coat tinged green by algae (streaked by colour, since
kit.skin's refit smooths small in-and-out ring points away), a small round
head on a thick neck with a flat pale face, a short snout and a dark stripe
back through each eye, long arms ending in three big hooked claws each
(faceted hooks, about 7 cm: sloth claws are large enough to be parts, unlike
the coyote's), shorter legs with smaller claws, and a stub of a tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import macaque as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, hash3, mix, path_frames, place, poly, rgb, skin, smooth, split_at, unit  # noqa: E402

NAME = "sloth"
TITLE = "Brown-throated three-toed sloth"
GAME_CREATURE = "sloth"
SCALE = 1.12
Z, Y, K, px = base.Z, base.Y, base.K, base.px

RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
REFS = {}
FEED = {"feed_head": 0.0, "feed_crouch": 0.1}

# ------------------------------------------------------------------ colours (the entry's)

COAT = rgb(128, 120, 94)
BELLY = rgb(150, 140, 112)
FACE_C = rgb(206, 194, 166)
DARK = rgb(46, 38, 30)
MASK = rgb(58, 46, 36)
ALGAE = rgb(112, 124, 84)  # the green tinge on the back

COLOURS = dict(
    COAT=COAT, COAT_TOP=mix(COAT, ALGAE, 0.55), SHADE=mix(COAT, BELLY, 0.5), CHEST=mix(BELLY, FACE_C, 0.25),
    LEG=mix(COAT, DARK, 0.12), HAND=mix(COAT, DARK, 0.3), FINGER=mix(COAT, DARK, 0.45),
    CROWN=mix(COAT, BELLY, 0.2), CHEEK=mix(BELLY, FACE_C, 0.3), FACE=FACE_C, MUZZLE=mix(FACE_C, COAT, 0.2),
    BROW=COAT, SOCKET=MASK, NOSE=mix(DARK, rgb(0, 0, 0), 0.3), EAR=COAT, EAR_IN=MASK,
    TAIL_COL=COAT, TAIL_TIP=COAT, LID=rgb(8, 6, 5), EYE=rgb(22, 16, 12),
)
CLAW = rgb(70, 60, 48)
ACCENTS = [COLOURS["LID"], COLOURS["EYE"]]

# ------------------------------------------------------------------ tables (macaque side-panel pixels)

BODY_PX = [  # broad, deep and rounded under the shaggy coat
    (170, 70, 240, 74, 0.60),
    (255, 62, 268, 106, 0.62),
    (325, 66, 278, 112, 0.66),
    (390, 70, 278, 110, 0.68),
    (450, 74, 272, 106, 0.68),
    (500, 82, 264, 100, 0.68),
    (535, 96, 252, 86, 0.66),
    (556, 124, 232, 58, 0.62),
]
BODY_END = (0.0, Y(180), Z(564))

NECK_PX = [  # thick with fur, from inside the shoulders to the back of the skull
    (250, 70, 250, 80),
    (212, 54, 222, 70),
    (184, 44, 186, 58),
]

# a small round head, a flat face and a short snout
HEAD_PX = [
    (192, 42, 128, 48, 0.90, 0.80, 0),
    (170, 18, 150, 62, 0.95, 0.80, 0),
    (140, 10, 160, 66, 1.00, 0.78, 4),
    (110, 14, 156, 60, 1.00, 0.76, 3),
    (90, 30, 150, 50, 1.02, 0.78, 0),     # the flat face round the eyes
    (78, 66, 140, 32, 0.92, 0.84, 0),     # the short snout
    (70, 84, 128, 22, 0.88, 0.86, 0),
]
HEAD_START = (86, 206)
HEAD_END = (108, 66)
EYE_X, EYE_Y, EYE_OUT, EYE_W = 88, 62, 0.030, 0.0095
EAR_BASE = np.array([0.060, Y(58), Z(164)])
EAR_TIP = np.array([0.072, Y(44), Z(168)])

FORE_PX = [  # long arms
    (250, 110, 34, 34, 0.034, 0.050),
    (246, 170, 46, 48, 0.046, 0.068),
    (244, 236, 40, 42, 0.040, 0.086),
    (242, 292, 34, 36, 0.036, 0.098),
    (236, 356, 28, 29, 0.031, 0.110),
    (228, 420, 22, 22, 0.028, 0.120),
    (216, 446, 14, 14, 0.032, 0.126),
    (204, 458, 7, 7, 0.028, 0.130),
]
HIND_PX = [
    (488, 120, 34, 34, 0.036, 0.050),
    (495, 196, 60, 60, 0.050, 0.068),
    (484, 270, 48, 50, 0.044, 0.078),
    (484, 318, 38, 38, 0.036, 0.084),
    (500, 368, 30, 30, 0.031, 0.084),
    (508, 420, 22, 22, 0.027, 0.082),
    (498, 448, 13, 14, 0.030, 0.086),
    (486, 460, 7, 7, 0.026, 0.088),
]
# claws: (lateral offset from the leg, length m, base radius m) for each of three
FORE_CLAWS = [(-0.020, 0.070, 0.0105), (0.0, 0.076, 0.011), (0.020, 0.068, 0.0100)]
HIND_CLAWS = [(-0.018, 0.045, 0.0085), (0.0, 0.050, 0.009), (0.018, 0.044, 0.0080)]

TAIL_PX = [(540, 130, 18), (560, 140, 16), (576, 156, 11)]
TAIL_TIP_PX = (584, 168)


def streak(c, col):
    """Shaggy coat: lighter and darker locks, by place."""
    h = hash3(np.array([c[0] * 9.0, c[1] * 2.5, c[2] * 9.0]))
    return np.clip(np.asarray(col) * (1.0 + 0.09 * h), 0, 1)


def body_colour(c, *_):
    x, y = px(c)
    P = COLOURS
    col = mix(P["SHADE"], P["COAT"], smooth(260, 220, y))
    col = mix(col, P["COAT_TOP"], smooth(120, 80, y))
    col = mix(col, P["CHEST"], smooth(225, 195, x) * smooth(150, 210, y))
    return streak(c, col)


STRIPE_HALF = 8.0  # px: the dark stripe's half-depth


def stripe_centre(x):
    return EYE_Y + 0.10 * (x - EYE_X)


def stripe_field(c):
    x, y = px(c)
    return abs(y - stripe_centre(x)) - STRIPE_HALF


def in_stripe_run(c):
    x, _ = px(c)
    return EYE_X - 14 < x < 152 and abs(c[0]) > 0.012


def head_colour(c):
    x, y = px(c)
    lat = abs(c[0])
    P = COLOURS
    fur = mix(P["CROWN"], P["CHEEK"], smooth(90, 140, y))
    face = smooth(108, 98, x) * smooth(0.052, 0.042, lat) * smooth(36, 46, y)
    col = mix(fur, P["FACE"], face)
    # the dark stripe through each eye and back along the side of the head
    if stripe_field(c) < 0 and in_stripe_run(c):
        col = P["SOCKET"]
    nose = smooth(7, 3, abs(y - 104)) * smooth(78, 72, x) * smooth(0.020, 0.012, lat)
    mouth = smooth(3, 1, abs(y - 124)) * smooth(78, 72, x)
    return mix(mix(col, P["NOSE"], nose), P["NOSE"], 0.6 * mouth)


def head(m, level):
    """The head skin, cut along the eye stripes' edges at the near level
    (kit.split_at, as the raccoon's mask), then the eyes."""
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in base.HEAD_KEEP_FAR]
    rings = [base.head_ring(r, level) for r in rows]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start=np.array([0.0, Y(HEAD_START[0]), Z(HEAD_START[1])]),
         end=np.array([0.0, Y(HEAD_END[0]), Z(HEAD_END[1])]), seed=2, organic=0.6 * base.ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        V, T = split_at(V, T, lambda P: stripe_field(P) / 100.0, 0.0, in_stripe_run)
    tone = 0.03 + 0.06 * 0.6 * base.ORGANIC
    m.add(V, T, [np.clip(head_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    base.eyes(m, level, HV, HT, EYE_X, EYE_Y, EYE_W, COLOURS["LID"], COLOURS["EYE"], fwd=0.75)


def ear(m, level, side):
    base.round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.013, COLOURS["EAR_IN"], COLOURS["EAR"], face_out=1.3)


def claw(m, level, root, fwd, out, length, r0):
    """One hooked claw: a three-sided horn from inside the hand, forward and
    curving down to its point on the ground."""
    pts = [root - fwd * length * 0.25 + UPV * r0 * 0.5, root, root + fwd * length * 0.45 + UPV * length * 0.05,
           root + fwd * length * 0.8 - UPV * length * 0.10]
    tip = root + fwd * length * 0.95 - UPV * length * 0.32
    if level:
        pts = [pts[0], pts[1], pts[3]]
    radii = [r0 * 1.1, r0, r0 * 0.7, r0 * 0.35][: len(pts)] if not level else [r0 * 1.1, r0, r0 * 0.35]
    fr = path_frames(pts, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), r in zip(pts, fr, radii)]
    skin(m, rings, lambda *_: CLAW, start="flat", end=tip)


UPV = np.array([0.0, 1.0, 0.0])


def leg(m, level, side, fore, rest=False):
    """macaque.leg keeping the rows round the elbow and knee at both levels,
    then the claws on the hand or foot."""
    rows = base.px_rows(FORE_PX if fore else HIND_PX)
    stride = base.STRIDE[fore] if side > 0 else 0.0
    base.limb(m, level, side, rows, (0, 1, 2, 3, 5, 6, 7), stride, rest, base.leg_colour, 3 + side + (0 if fore else 4))
    if rest:
        stride = 0.0
    z, y, f, b, w, lx = rows[-2]
    root = np.array([lx * side, max(y, 0.012), z + stride * max(0.0, 1.0 - y / rows[1][1]) - f * 0.6])
    fwd = np.array([0.0, 0.0, -1.0])
    for off, length, r0 in (FORE_CLAWS if fore else HIND_CLAWS):
        claw(m, level, root + np.array([off * side, 0.0, abs(off) * 0.4]), unit(fwd + np.array([off * side * 2, 0, 0])),
             side, length, r0)


def tail(m, level):
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])
    col = COLOURS["TAIL_COL"]
    base.tail_skin(m, level, path, radii, (0, 1, 2), lambda c, *_: streak(c, col), tip)


BONES = [
    ("body", None, (0.0, Y(170), Z(360)), 0.0),
    ("neck", "body", (0.0, Y(252), Z(274)), 0.14),
    ("head", "neck", (0.0, Y(92), Z(184)), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.066, Y(176), Z(246)), 0.06),
    ("leg_fl_low", "leg_fl", (-0.098, Y(292), Z(242)), 0.04),
    ("leg_hl", "body", (-0.060, Y(170), Z(492)), 0.06),
    ("leg_hl_low", "leg_hl", (-0.084, Y(318), Z(484)), 0.04),
    ("leg_fr", "body", (0.066, Y(176), Z(246)), 0.06),
    ("leg_fr_low", "leg_fr", (0.098, Y(292), Z(242)), 0.04),
    ("leg_hr", "body", (0.060, Y(170), Z(492)), 0.06),
    ("leg_hr_low", "leg_hr", (0.084, Y(318), Z(484)), 0.04),
    ("tail", "body", (0.0, Y(128), Z(540)), 0.04),
]

HEAD_FOCUS = tuple(np.array([0.0, Y(80), Z(120)]) * SCALE)
EYE_S, EYE_UP = 0.0, 0.0
HEAD_BACK = np.array([0.0, Y(86), Z(192)])
HEAD_NOSE = np.array([0.0, Y(106), Z(68)])


def head_at(s):
    return np.array([0.0, Y(EYE_Y), Z(EYE_X)])


TABLES = ("BODY_PX", "BODY_END", "NECK_PX", "EAR_BASE", "EAR_TIP", "FORE_PX", "HIND_PX", "BONES",
          "body_colour", "head", "ear", "leg", "tail")


def build(level=0, head_turn=20.0, rest=False):
    """macaque.build with this module's tables, colours and parts, put back afterwards."""
    g = globals()
    names = dict(COLOURS)
    names.update({n: g[n] for n in TABLES})
    names["SCALE"] = SCALE
    return swapped(base, names, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

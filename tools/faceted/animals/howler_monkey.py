"""Black-and-gold howler monkey, the male (black): the macaque (macaque.py) reshaped, no sheet.

Built through `_form.swapped` on the macaque's code and side-panel pixel frame
(Z(), Y() and K there; SCALE brings it to the voxel howler's size). Against the
macaque: a stockier body on shorter legs with a deep chest and a pot belly, a
big head carried low with a short, deep face jutting forward, a swollen throat
under a thick beard (its own skin, tagged head), long hands and feet, and a
thick prehensile tail that rises behind and curls over at the tip, as the voxel
howler carries it, with a bare patch under the curl. The howler's own rig
(library/creatures/howler_monkey.json) is the monkey's plus `tail_tip`, so the
tail is one skin tagged `tail+tail_tip`.

howler_monkey_female.py is this mesh in golden buff at 0.9, with a slighter beard.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import macaque as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, mix, rgb, skin, smooth  # noqa: E402

NAME = "howler_monkey"
TITLE = "Black howler monkey (male)"
GAME_CREATURE = "howler_monkey"
SCALE = 1.08
Z, Y, K, px = base.Z, base.Y, base.K, base.px

RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
REFS = {}
HEAD_FOCUS = tuple(np.array([0.0, Y(120), Z(110)]) * SCALE)
FEED = {"feed_head": -0.2, "feed_crouch": 0.1}

# ------------------------------------------------------------------ colours (the entry's)

COAT_RGB = (46, 38, 32)
BELLY_RGB = (60, 50, 42)
BEARD_RGB = (30, 24, 21)
FACE_RGB = (66, 54, 50)
DARK_RGB = (24, 20, 18)
EYE_RGB = (84, 52, 24)  # unused: see EYE_DARK
SKIN_RGB = (92, 70, 64)
SHEEN = rgb(78, 66, 54)  # the sunlit back: a black coat lit from above
# The entry's amber eye, darkened (amber read as googly) and kept more than 0.06 from every coat
# colour: export.py snaps faces that near an accent to it, and the beard took the eye's colour.
EYE_DARK = rgb(26, 13, 4)
HAND_K = 0.55  # hands and feet this far from the coat toward dark (the female's are near black)


def palette():
    coat, belly, beard = rgb(*COAT_RGB), rgb(*BELLY_RGB), rgb(*BEARD_RGB)
    face, dark, skin_ = rgb(*FACE_RGB), rgb(*DARK_RGB), rgb(*SKIN_RGB)
    return dict(
        COAT=coat, COAT_TOP=mix(coat, SHEEN, 0.55), SHADE=mix(coat, belly, 0.6), CHEST=mix(belly, coat, 0.3),
        LEG=mix(coat, dark, 0.15), HAND=mix(coat, dark, HAND_K), FINGER=dark,
        CROWN=mix(coat, SHEEN, 0.25), CHEEK=mix(coat, beard, 0.5), FACE=face, MUZZLE=mix(face, skin_, 0.25),
        BROW=mix(coat, SHEEN, 0.2), SOCKET=mix(face, dark, 0.35), NOSE=mix(face, dark, 0.6),
        EAR=mix(face, coat, 0.4), EAR_IN=mix(face, dark, 0.4), TAIL_COL=coat, TAIL_TIP=skin_,
        LID=rgb(6, 5, 4), EYE=EYE_DARK, BEARD=beard, BARE=skin_,
    )


# ------------------------------------------------------------------ tables (macaque side-panel pixels)

BODY_PX = [  # x, top, bottom, half-width, keel: a hunched back, deep chest, pot belly, broad haunch
    (165, 92, 268, 68, 0.50),
    (255, 100, 300, 108, 0.50),
    (325, 106, 314, 114, 0.58),
    (390, 110, 312, 114, 0.64),
    (450, 112, 296, 110, 0.64),
    (500, 116, 280, 110, 0.66),
    (535, 124, 268, 99, 0.66),
    (556, 146, 250, 68, 0.62),
]
BODY_END = (0.0, Y(196), Z(566))

NECK_PX = [  # thick and short, from inside the shoulders up into the back of the skull
    (250, 112, 262, 80),
    (214, 100, 244, 64),
    (186, 84, 214, 52),
]

# A big head carried low: a flat crown, the brow over a short deep face that
# juts forward, and a huge jaw whose angle runs down into the beard.
HEAD_PX = [
    (194, 84, 200, 54, 0.90, 0.84, 0),
    (166, 66, 210, 70, 0.95, 0.88, 0),
    (132, 62, 212, 72, 1.00, 0.86, 2),
    (102, 66, 206, 64, 1.00, 0.84, 1),   # the brow
    (80, 88, 202, 50, 0.96, 0.84, 0),    # the stop under the brow
    (52, 96, 196, 38, 0.90, 0.86, 0),    # the muzzle, deep to the chin
    (24, 106, 184, 28, 0.86, 0.88, 0),   # the jutting lips
]
HEAD_START = (98, 208)  # the head skin's back point (y, x px) and its front
HEAD_END = (146, 16)
HEAD_BACK = np.array([0.0, Y(124), Z(194)])
HEAD_NOSE = np.array([0.0, Y(150), Z(20)])

EYE_X, EYE_Y, EYE_OUT, EYE_W = 86, 94, 0.026, 0.0115
BROW_PTS = [(0.0, 78, 86), (0.020, 77, 89), (0.034, 80, 96), (0.044, 85, 106)]
EAR_BASE = np.array([0.072, Y(108), Z(156)])
EAR_TIP = np.array([0.088, Y(88), Z(162)])

FORE_PX = [  # long strong arms, long hands laid flat
    (250, 150, 35, 35, 0.034, 0.055),
    (246, 210, 54, 57, 0.048, 0.072),
    (252, 264, 54, 57, 0.046, 0.087),
    (252, 310, 50, 52, 0.044, 0.093),
    (240, 368, 40, 41, 0.039, 0.089),
    (228, 430, 28, 28, 0.034, 0.085),
    (194, 454, 13, 15, 0.043, 0.093),
    (132, 466, 5, 5, 0.049, 0.102),
]
HIND_PX = [
    (488, 160, 38, 38, 0.039, 0.053),
    (495, 230, 78, 78, 0.060, 0.078),
    (484, 294, 64, 66, 0.053, 0.089),
    (484, 330, 54, 54, 0.046, 0.093),
    (518, 374, 45, 45, 0.040, 0.093),
    (542, 416, 31, 33, 0.034, 0.089),
    (510, 455, 13, 18, 0.043, 0.095),
    (434, 466, 5, 5, 0.049, 0.102),
]

# The tail: out of the rump, up behind in a long rising sweep, over at the top
# and curled back down at the tip (side-panel x, y, radius px).
TAIL_PX = [
    (532, 128, 26), (570, 126, 25), (620, 112, 22), (672, 86, 19), (722, 50, 16.5),
    (764, 6, 14.5), (796, -40, 12.5), (814, -86, 10.5), (814, -124, 9), (798, -148, 8),
    (776, -150, 7), (766, -130, 6),
]
TAIL_TIP_PX = (772, -114)
TAIL_KEEP_FAR = (0, 2, 4, 5, 6, 7, 9, 11)
BARE_FROM = 8  # the bare grip pad under the curl, from this ring on

BEARD_K = 1.0  # how far the beard hangs below the jaw (the female's is slighter)


def head_colour(c):
    x, y = px(c)
    lat = abs(c[0])
    P = COLOURS
    edge = 96 - 0.25 * max(0.0, y - 110) + 0.25 * max(0.0, 76 - y)
    half = 0.050 - 0.012 * smooth(100, 170, y)
    face = smooth(edge + 3, edge - 3, x) * smooth(80, 88, y) * smooth(half + 0.004, half - 0.004, lat)
    fur = mix(P["CROWN"], P["CHEEK"], smooth(120, 190, y))
    pink = mix(P["FACE"], P["MUZZLE"], smooth(100, 150, y))
    sock = smooth(1.0, 0.6, math.hypot((lat - EYE_OUT) / 0.020, (y - EYE_Y - 2) / 15.0)) * face
    pink = mix(pink, P["SOCKET"], sock)
    mouth = smooth(4, 1, abs(y - 166)) * smooth(46, 36, x)
    nose = smooth(5, 1, abs(y - 126)) * smooth(28, 22, x) * smooth(0.016, 0.010, lat)
    return mix(mix(mix(fur, pink, face), P["NOSE"], 0.7 * mouth), P["NOSE"], 0.8 * nose)


def beard(m, level):
    """The swollen throat under a thick beard: vertical slices from under the
    chin back into the throat, their tops sunk inside the jaw."""
    rows = [  # x, top, bottom, half-width (px)
        (44, 176, 206, 24), (78, 188, 248, 44), (116, 196, 272, 54), (154, 200, 264, 52), (190, 196, 236, 40),
    ]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for x, t, b, w in rows:
        b = t + (b - t) * BEARD_K
        top, bot, hw = Y(t), Y(b), w * K * (0.6 + 0.4 * BEARD_K)
        d = top - bot
        half = [(0.0, top), (0.8 * hw, top - 0.15 * d), (hw, top - 0.5 * d), (0.7 * hw, top - 0.85 * d), (0.0, bot)]
        if level:
            half = [half[i] for i in (0, 2, 4)]
        rings.append(np.array([(a, yy, Z(x)) for a, yy in full_ring(half)]))
    beard_col = COLOURS["BEARD"]
    skin(m, rings, lambda *_: beard_col, start=np.array([0.0, Y(184), Z(40)]),
         end=np.array([0.0, Y(212), Z(206)]), seed=11, organic=base.ORGANIC)


def head(m, level):
    """macaque.head with this head's own end points, then the beard."""
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in base.HEAD_KEEP_FAR]
    rings = [base.head_ring(r, level) for r in rows]
    skin(m, rings, lambda c, *_: head_colour(c), start=np.array([0.0, Y(HEAD_START[0]), Z(HEAD_START[1])]),
         end=np.array([0.0, Y(HEAD_END[0]), Z(HEAD_END[1])]), seed=2, organic=0.6 * base.ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    base.brow(m, level)
    base.eyes(m, level, HV, HT, EYE_X, EYE_Y, EYE_W, COLOURS["LID"], COLOURS["EYE"])
    beard(m, level)


def tail_colour(c, i, j):
    P = COLOURS
    if i >= BARE_FROM and j in BARE_J:
        return P["BARE"]
    return mix(P["COAT"], P["COAT_TOP"], 0.3 * smooth(100, 0, px(c)[1]))


BARE_J = (2, 3)


def leg(m, level, side, fore, rest=False):
    """macaque.leg keeping the rows either side of the elbow and knee at the far level too
    (the macaque's picks left the far upper arm with no faces)."""
    rows = base.px_rows(FORE_PX if fore else HIND_PX)
    stride = base.STRIDE[fore] if side > 0 else 0.0
    base.limb(m, level, side, rows, (0, 1, 2, 3, 5, 6, 7), stride, rest, base.leg_colour, 3 + side + (0 if fore else 4))


def ear(m, level, side):
    """macaque.ear, smaller: a howler's ears are small and lost in the fur."""
    base.round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.021, COLOURS["EAR_IN"], COLOURS["EAR"], face_out=1.3)


def tail(m, level):
    m.tag = "tail+tail_tip"
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])
    base.tail_skin(m, level, path, radii, TAIL_KEEP_FAR, tail_colour, tip)


BONES = [
    ("body", None, (0.0, Y(196), Z(360)), 0.0),
    ("neck", "body", (0.0, Y(214), Z(246)), 0.12),
    ("head", "neck", (0.0, Y(128), Z(180)), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.078, Y(204), Z(246)), 0.06),
    ("leg_fl_low", "leg_fl", (-0.093, Y(310), Z(252)), 0.04),
    ("leg_hl", "body", (-0.070, Y(190), Z(492)), 0.06),
    ("leg_hl_low", "leg_hl", (-0.091, Y(330), Z(482)), 0.04),
    ("leg_fr", "body", (0.078, Y(204), Z(246)), 0.06),
    ("leg_fr_low", "leg_fr", (0.093, Y(310), Z(252)), 0.04),
    ("leg_hr", "body", (0.070, Y(190), Z(492)), 0.06),
    ("leg_hr_low", "leg_hr", (0.091, Y(330), Z(482)), 0.04),
    ("tail", "body", (0.0, Y(126), Z(540)), 0.04),
    ("tail_tip", "tail", (0.0, Y(50), Z(722)), 0.06),
]

# for views.py's eye.png
EYE_S, EYE_UP = 0.0, 0.0


def head_at(s):
    return np.array([0.0, Y(EYE_Y), Z(EYE_X)])


COLOURS = palette()
ACCENTS = [COLOURS["LID"], COLOURS["EYE"]]

TABLES = ("BODY_PX", "BODY_END", "NECK_PX", "HEAD_PX", "EYE_X", "EYE_Y", "EYE_OUT", "EYE_W", "BROW_PTS",
          "EAR_BASE", "EAR_TIP", "FORE_PX", "HIND_PX", "BONES", "head_colour", "head", "tail", "ear", "leg")


def build(level=0, head_turn=20.0, rest=False):
    """macaque.build with this module's tables, colours and parts, put back afterwards."""
    COLOURS.update(palette())
    names = {k: v for k, v in COLOURS.items() if hasattr(base, k)}
    g = globals()
    names.update({n: g[n] for n in TABLES})
    names["SCALE"] = SCALE
    return swapped(base, names, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

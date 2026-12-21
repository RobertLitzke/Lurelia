"""Geoffroy's spider monkey: the macaque (macaque.py) reshaped, no sheet.

library/creatures/spider_monkey.json is `like: monkey` at 1.05, on the monkey's
rig (the macaque's), so this is built through `_form.swapped` on the
macaque's code and side-panel pixel frame (Z(), Y() and K there). Against the
macaque: a lean, pot-bellied body high on very long thin limbs, the arms the
longer, a small round head raised on the neck (the macaque's head rows scaled
to 0.85 and lifted), golden-brown with black forearms, hands, shins and feet,
a dark face with pale bare skin round the eyes, and a thin prehensile tail
longer than the body carried up behind in an S whose tip curls forward, as
the voxel spider monkey carries it.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import macaque as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, hash3, mix, rgb, skin, smooth, split_at  # noqa: E402

NAME = "spider_monkey"
TITLE = "Geoffroy's spider monkey"
GAME_CREATURE = "spider_monkey"
SCALE = 1.15
Z, Y, K, px = base.Z, base.Y, base.K, base.px

RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
REFS = {}
FEED = {"feed_head": -0.15, "feed_crouch": 0.04}

# ------------------------------------------------------------------ colours (the entry's)

COAT = rgb(158, 116, 72)
BELLY = rgb(198, 166, 124)
FACE_C = rgb(64, 48, 40)
LIMB = rgb(40, 32, 28)
RING = rgb(190, 170, 150)

COLOURS = dict(
    COAT=COAT, COAT_TOP=mix(COAT, rgb(186, 146, 96), 0.6), SHADE=mix(COAT, BELLY, 0.45), CHEST=mix(BELLY, COAT, 0.2),
    LEG=LIMB, HAND=mix(LIMB, rgb(0, 0, 0), 0.15), FINGER=mix(LIMB, rgb(0, 0, 0), 0.45),
    CROWN=mix(COAT, LIMB, 0.25), CHEEK=mix(COAT, BELLY, 0.3), FACE=FACE_C, MUZZLE=mix(FACE_C, RING, 0.25),
    BROW=mix(COAT, LIMB, 0.3), SOCKET=RING, NOSE=mix(FACE_C, rgb(0, 0, 0), 0.5),
    EAR=mix(FACE_C, COAT, 0.3), EAR_IN=FACE_C, TAIL_COL=COAT, TAIL_TIP=mix(COAT, LIMB, 0.3),
    LID=rgb(8, 6, 5), EYE=rgb(30, 18, 10),
)
ACCENTS = [COLOURS["LID"], COLOURS["EYE"]]

# ------------------------------------------------------------------ tables (macaque side-panel pixels)

BODY_PX = [  # lean, the belly rounding out a little behind the ribs, high off the ground
    (170, 70, 236, 46, 0.50),
    (262, 76, 250, 66, 0.48),
    (330, 84, 254, 66, 0.55),
    (392, 88, 250, 64, 0.62),
    (450, 92, 238, 66, 0.62),
    (498, 98, 228, 70, 0.66),
    (532, 108, 220, 64, 0.66),
    (554, 132, 206, 44, 0.62),
]
BODY_END = (0.0, Y(175), Z(564))

# the head: the macaque's rows scaled to HS about (HX, HY) and lifted HUP px
HS, HX, HY, HUP = 0.85, 110.0, 90.0, 20.0


def hx(x):
    return HX + (x - HX) * HS


def hy(y):
    return HY + (y - HY) * HS - HUP


HEAD_PX = [(hx(x), hy(t), hy(b), w * HS, br, jw, rf * HS) for x, t, b, w, br, jw, rf in base.HEAD_PX]
HEAD_START = (hy(98), hx(205))
HEAD_END = (hy(138), hx(26))
NECK_PX = [  # from inside the shoulders, rising to the raised head
    (250, 82, 226, 56),
    (214, 62, 194, 50),
    (186, 40, 150, 44),
]
EYE_X, EYE_Y, EYE_OUT, EYE_W = hx(base.EYE_X), hy(base.EYE_Y), base.EYE_OUT * HS, base.EYE_W * HS * 1.05
BROW_PTS = [(lx * HS, hy(y), hx(x)) for lx, y, x in base.BROW_PTS]
EAR_BASE = np.array([base.EAR_BASE[0] * HS, Y(hy(84)), Z(hx(150))])
EAR_TIP = np.array([base.EAR_TIP[0] * HS * 0.95, Y(hy(44)), Z(hx(154))])

FORE_PX = [  # very long thin arms
    (250, 110, 24, 24, 0.020, 0.032),
    (246, 170, 30, 32, 0.026, 0.042),
    (250, 236, 28, 30, 0.025, 0.058),
    (250, 292, 24, 26, 0.024, 0.072),
    (240, 360, 20, 21, 0.022, 0.070),
    (230, 428, 15, 15, 0.019, 0.068),
    (200, 453, 8, 9, 0.025, 0.074),
    (146, 466, 3, 3, 0.030, 0.080),
]
HIND_PX = [
    (488, 134, 26, 26, 0.028, 0.044),
    (495, 200, 46, 46, 0.036, 0.058),
    (486, 276, 34, 36, 0.030, 0.066),
    (486, 318, 28, 28, 0.026, 0.070),
    (516, 366, 24, 24, 0.023, 0.070),
    (540, 412, 17, 18, 0.020, 0.068),
    (514, 455, 8, 10, 0.025, 0.074),
    (452, 466, 3, 3, 0.030, 0.080),
]

# the tail: up behind in an S, the tip curled forward over the back (x, y, radius px)
TAIL_PX = [
    (535, 118, 13), (566, 112, 12.5), (600, 90, 12), (628, 50, 11), (645, 0, 10), (650, -60, 9),
    (645, -120, 8), (630, -180, 7.5), (610, -230, 7), (580, -262, 6), (548, -268, 5.5), (526, -250, 5),
    (522, -222, 4.5), (536, -205, 4),
]
TAIL_TIP_PX = (548, -208)
TAIL_KEEP_FAR = (0, 2, 4, 5, 6, 7, 8, 9, 11, 13)


def _mapped(c):
    """A point's place in the macaque's head frame: side-panel x, y and lateral metres."""
    x, y = px(c)
    return HX + (x - HX) / HS, HY + (y + HUP - HY) / HS, abs(c[0]) / HS


M_EYE_OUT, M_EYE_Y = base.EYE_OUT, base.EYE_Y  # the macaque's own (build swaps them)
RING_R = (0.022, 19.0)  # the pale ring round each eye: lateral m and side-panel px (macaque frame)


def ring_field(c):
    xm, ym, lat = _mapped(c)
    return math.hypot((lat - M_EYE_OUT) / RING_R[0], (ym - M_EYE_Y + 1) / RING_R[1]) - 1.0


def head_colour(c):
    """The macaque's face mask mapped back into its own frame: a dark bare
    face, pale skin round each eye and along the muzzle's sides, fur behind."""
    xm, ym, lat = _mapped(c)
    P = COLOURS
    edge = base.FACE_X - 0.30 * max(0.0, ym - 110) + 0.25 * max(0.0, 70 - ym)
    half = base.FACE_HALF - 0.012 * smooth(95, 150, ym)
    face = smooth(edge + 3, edge - 3, xm) * smooth(48, 56, ym) * smooth(half + 0.004, half - 0.004, lat)
    fur = mix(P["CROWN"], P["CHEEK"], smooth(60, 120, ym))
    ring = 1.0 if ring_field(c) < 0 else 0.0
    muzzle = smooth(112, 126, ym) * smooth(0.026, 0.034, lat)
    dark = mix(P["FACE"], P["SOCKET"], max(ring, 0.8 * muzzle))
    mouth = smooth(4, 1, abs(ym - 152)) * smooth(40, 34, xm)
    return mix(mix(fur, dark, face), P["NOSE"], 0.7 * mouth)


def head(m, level):
    """macaque.head on this module's rows and end points, the faces cut along
    the pale rings round the eyes at the near level (kit.split_at, as the
    raccoon's mask), so the rings keep their shape instead of whole facets'."""
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in base.HEAD_KEEP_FAR]
    rings = [base.head_ring(r, level) for r in rows]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start=np.array([0.0, Y(HEAD_START[0]), Z(HEAD_START[1])]),
         end=np.array([0.0, Y(HEAD_END[0]), Z(HEAD_END[1])]), seed=2, organic=0.6 * base.ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        V, T = split_at(V, T, ring_field, 0.0, lambda P: _mapped(P)[0] < 95)
    tone = 0.03 + 0.06 * 0.6 * base.ORGANIC
    m.add(V, T, [np.clip(head_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    base.brow(m, level)
    base.eyes(m, level, HV, HT, EYE_X, EYE_Y, EYE_W, COLOURS["LID"], COLOURS["EYE"])


def ear(m, level, side):
    base.round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.024, COLOURS["EAR_IN"], COLOURS["EAR"], face_out=1.3)


def leg(m, level, side, fore, rest=False):
    """macaque.leg keeping the rows round the elbow and knee at both levels."""
    rows = base.px_rows(FORE_PX if fore else HIND_PX)
    stride = base.STRIDE[fore] if side > 0 else 0.0
    base.limb(m, level, side, rows, (0, 1, 2, 3, 5, 6, 7), stride, rest, base.leg_colour, 3 + side + (0 if fore else 4))


def tail(m, level):
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])
    col = COLOURS["TAIL_COL"]
    base.tail_skin(m, level, path, radii, TAIL_KEEP_FAR, lambda *_: col, tip)


BONES = [
    ("body", None, (0.0, Y(170), Z(360)), 0.0),
    ("neck", "body", (0.0, Y(256), Z(276)), 0.14),
    ("head", "neck", (0.0, Y(hy(110)), Z(hx(178))), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.044, Y(172), Z(246)), 0.06),
    ("leg_fl_low", "leg_fl", (-0.072, Y(292), Z(250)), 0.04),
    ("leg_hl", "body", (-0.050, Y(196), Z(490)), 0.06),
    ("leg_hl_low", "leg_hl", (-0.070, Y(318), Z(486)), 0.04),
    ("leg_fr", "body", (0.044, Y(172), Z(246)), 0.06),
    ("leg_fr_low", "leg_fr", (0.072, Y(292), Z(250)), 0.04),
    ("leg_hr", "body", (0.050, Y(196), Z(490)), 0.06),
    ("leg_hr_low", "leg_hr", (0.070, Y(318), Z(486)), 0.04),
    ("tail", "body", (0.0, Y(118), Z(540)), 0.04),
]

HEAD_FOCUS = tuple(np.array([0.0, Y(hy(90)), Z(hx(100))]) * SCALE)
EYE_S, EYE_UP = 0.0, 0.0
HEAD_BACK = np.array([0.0, Y(hy(95)), Z(hx(190))])
HEAD_NOSE = np.array([0.0, Y(hy(138)), Z(hx(27))])


def head_at(s):
    return np.array([0.0, Y(EYE_Y), Z(EYE_X)])


TABLES = ("BODY_PX", "BODY_END", "NECK_PX", "EYE_X", "EYE_Y", "EYE_OUT", "EYE_W", "BROW_PTS",
          "EAR_BASE", "EAR_TIP", "FORE_PX", "HIND_PX", "BONES", "head", "ear", "leg", "tail")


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

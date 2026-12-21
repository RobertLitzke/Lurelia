"""Kinkajou, traced from refs/kinkajou_sheet.jpg (the user's four-view sheet).

Built on the grey langur (langur.py): its limb, tail, ear and eye code, with
the tables traced again at 0.50 m nose to rump (570 px on the side panel,
written in that panel's pixels and turned into metres by Z(), Y() and K).
Against the langur: a long low body on short thick legs with plantigrade
paws, a round head with a short muzzle, big dark eyes that look forward and
small round ears set wide on the crown, short dense golden fur, and a thick
tail as long as the body. The side panel cuts cleanly by saturation (--bg
sat); the gaps between the near and far legs fill in, as on every sheet.

On the monkey's rig (kinkajou.json is `like: monkey`, scale 0.85).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import langur as L  # noqa: E402

NAME = "kinkajou"
TITLE = "Kinkajou"
GAME_CREATURE = "kinkajou"
# Traced at a real kinkajou's size (0.50 m nose to rump). The voxel kinkajou
# (the monkey at 0.85) is about 1.18 times that in length and 1.5 times in
# height (its long monkey legs); built about halfway.
SCALE = 1.15
ORGANIC = 1.0

K = 0.50 / 570.0
NOSE_PX, GROUND_PX, NOSE_Z = 22.0, 527.0, -0.30


def Z(px):
    return NOSE_Z + (px - NOSE_PX) * K


def Y(py):
    return (GROUND_PX - py) * K


HEAD_FOCUS = tuple(np.array([0.0, Y(215), Z(110)]) * SCALE)

REFS = {
    "side": dict(image="refs/kinkajou_sheet.jpg", crop=(1090, 40, 1940, 590), nose_px=22, rump_px=592,
                 ground_px=527, nose_z=NOSE_Z, length=0.50, bg="sat"),
    "top": dict(image="refs/kinkajou_sheet.jpg", crop=(140, 720, 1040, 980), nose_px=20, rump_px=600,
                mid_px=130, nose_z=NOSE_Z, length=0.50 * 580 / 570, bg="sat"),
}

COAT = rgb(196, 150, 94)       # golden brown
COAT_TOP = rgb(210, 170, 118)  # the paler, lit back
SHADE = rgb(168, 122, 74)      # low on the flanks
BELLY = rgb(214, 174, 116)     # the paler throat, chest and belly
LEG = rgb(150, 104, 66)        # the browner lower legs
PAW = rgb(104, 74, 54)
FACE = rgb(202, 156, 98)
MUZZLE = rgb(150, 116, 88)     # the grey-brown muzzle
NOSE = rgb(64, 48, 44)
EAR_IN = rgb(104, 74, 56)
TAIL_TIP = rgb(128, 90, 60)
LID = rgb(40, 28, 22)
EYE = rgb(14, 11, 10)
ACCENTS = [NOSE, LID, EYE]


# ------------------------------------------------------------------ body

BODY_PX = [  # x, top, bottom (side panel), half-width (top panel px), keel
    (212, 222, 350, 50, 0.55),  # chest front, under the neck
    (262, 206, 374, 62, 0.50),
    (320, 200, 380, 62, 0.55),
    (390, 191, 380, 64, 0.60),
    (455, 193, 372, 68, 0.62),
    (515, 202, 360, 70, 0.64),  # haunch
    (565, 226, 348, 58, 0.66),
    (596, 262, 334, 40, 0.66),  # rump, the tail root
]
BODY_END = (0.0, Y(300), Z(608))


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, SHADE, smooth(Y(370), Y(345), y))
    col = mix(col, COAT, smooth(Y(330), Y(290), y))
    col = mix(col, COAT_TOP, smooth(Y(235), Y(200), y))
    # the paler chest under the throat
    return mix(col, BELLY, smooth(Z(250), Z(215), c[2]) * smooth(Y(280), Y(320), y))


def body(m, level):
    rows = BODY_PX if level == 0 else [BODY_PX[i] for i in (0, 2, 4, 6, 7)]
    rings = [np.array([(x, y, Z(zp)) for x, y in full_ring(L.section(Y(t), Y(b), w * K, k, level))])
             for zp, t, b, w, k in rows]
    skin(m, rings, body_colour, start=(0.0, Y(290), Z(195)), end=BODY_END, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

NECK_PX = [  # x, crest, throat, half-width (px): a thick neck from inside the shoulders to the skull
    (262, 208, 350, 54),
    (222, 188, 330, 52),
    (184, 166, 296, 48),
]


def neck(m, level):
    rings = []
    for zp, t, b, w in NECK_PX:
        top, bot = Y(t), Y(b)
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, Z(zp)) for x, y in full_ring(L.neck_half(a, w * K, a))]))

    def col(c, *_):
        return mix(BELLY, COAT, smooth(Y(300), Y(250), c[1]))

    skin(m, rings, col, start="flat", end=(0.0, Y(235), Z(165)), seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, Y(222), Z(192)])
HEAD_NOSE = np.array([0.0, Y(254), Z(24)])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown edge, side (eye line), cheek, jaw, chin: a round skull."""
    pts = [(0, a), (0.90 * brow * w, 0.90 * a), (w, 0.05 * a), (0.92 * w, -0.52 * b), (jaw * w, -0.90 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 2, 4, 5)]


# s along the head (back 0, nose 1): half-width, above the axis, below it (px),
# brow, jaw. A round crown high over the eyes, full cheeks, a short muzzle
# narrowing to a small nose pad.
HEAD_PX = [
    (-0.03, (40, 58, 44, 0.95, 0.85)),
    (0.22, (64, 84, 54, 1.00, 0.90)),
    (0.42, (65, 88, 52, 1.02, 0.92)),
    (0.60, (57, 76, 48, 1.06, 0.90)),   # the eyes
    (0.86, (26, 34, 34, 0.98, 0.84)),   # muzzle
    (1.00, (13, 11, 13, 0.92, 0.80)),   # nose pad
]
EYE_S = 0.58
EYE_UP = 22 * K
EYE_OUT = 0.025   # front panel: the eyes 0.40 of the head's half-width out
EYE_W = 0.0135


def head_colour(c):
    s = float((c - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK) / np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
    if s > 0.96:
        return NOSE
    col = mix(FACE, mix(BELLY, MUZZLE, 0.4), smooth(Y(240), Y(268), c[1]))  # pale cheeks and lips
    # the pale brow over each eye
    e = head_at(EYE_S)
    d = np.hypot(abs(c[0]) - EYE_OUT, c[1] - (e[1] + EYE_UP + 0.016))
    col = mix(col, rgb(232, 206, 160), smooth(0.014, 0.008, d) * smooth(Z(140), Z(110), c[2]))
    return mix(col, MUZZLE, smooth(0.74, 0.86, s))


def head(m, level):
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in (0, 2, 3, 4, 5)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w * K, a * K, b * K, br, jw, level)))
             for p, (t, u, v), (_, (w, a, b, br, jw)) in zip(path, fr, rows)]
    skin(m, rings, lambda c, *_: head_colour(c), start=head_at(-0.14), end=head_at(1.0) + fr[-1][0] * 0.003,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    L.eyes(m, level, HV, HT, head_at, EYE_S, EYE_UP, EYE_W, LID, EYE, fwd=0.7, out=EYE_OUT, front=True)


EAR_BASE = np.array([0.046, Y(176), Z(172)])
EAR_TIP = np.array([0.064, Y(140), Z(176)])


def ear(m, level, side):
    L.round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.024, EAR_IN, COAT, face_out=0.35)


# ------------------------------------------------------------------ legs
# Near legs: side-panel x, y (centre), front and back reach (px), lateral
# half-width and lateral position (m). Short thick legs, plantigrade paws.

FORE_PX = [
    (300, 236, 30, 30, 0.022, 0.034),  # top of the shoulder blade, inside the body
    (284, 306, 54, 42, 0.025, 0.042),  # shoulder, the chest's front
    (292, 372, 40, 36, 0.025, 0.052),  # upper arm to the elbow
    (294, 492, 20, 20, 0.021, 0.064),  # wrist
    (278, 514, 12, 14, 0.026, 0.066),  # paw
    (250, 521, 6, 6, 0.027, 0.068),    # toes
]
HIND_PX = [
    (528, 246, 32, 32, 0.026, 0.034),  # hip, inside the body
    (538, 318, 62, 56, 0.031, 0.046),  # haunch
    (552, 394, 40, 40, 0.026, 0.056),  # thigh to the knee
    (598, 492, 20, 18, 0.021, 0.066),  # heel
    (570, 514, 12, 14, 0.026, 0.068),  # sole
    (532, 521, 6, 6, 0.027, 0.070),    # toes
]
STRIDE = {True: -0.045, False: -0.060}


def px_rows(rows):
    return [(Z(x), Y(y), f * K, b * K, w, lx) for x, y, f, b, w, lx in rows]


def leg_colour(c, i, n):
    if i >= n - 2:
        return PAW
    return mix(LEG, body_colour(c), smooth(Y(430), Y(330), c[1]))


def leg(m, level, side, fore, rest=False):
    rows = px_rows(FORE_PX if fore else HIND_PX)
    keep = (0, 1, 2, 3, 4, 5)
    stride = STRIDE[fore] if side > 0 else 0.0
    L.limb(m, level, side, rows, keep, stride, rest, leg_colour, 3 + side + (0 if fore else 4))


# ------------------------------------------------------------------ tail

TAIL_PX = [  # centre (side panel x, y) and radius (px): thick at the root, hanging long behind
    (578, 266, 21), (612, 300, 22), (650, 360, 19), (692, 420, 17), (738, 462, 15), (786, 482, 14),
    (822, 470, 13),
]
TAIL_TIP_PX = (840, 450)


def tail(m, level):
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])

    def col(c, *_):
        return mix(COAT, TAIL_TIP, smooth(Z(700), Z(780), c[2]))

    L.tail_skin(m, level, path, radii, (0, 1, 3, 5, 6), col, tip)


RANGES = {}
TAGS = []
JOINTS = {}

FEED = {"feed_head": -0.5, "feed_crouch": 0.0}

BONES = [
    ("body", None, (0.0, Y(290), Z(400)), 0.0),
    ("neck", "body", (0.0, Y(300), Z(270)), 0.08),
    ("head", "neck", (0.0, Y(225), Z(190)), 0.035),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.012),
    ("ear_r", "head", tuple(EAR_BASE), 0.012),
    ("leg_fl", "body", (-0.052, Y(290), Z(298)), 0.05),
    ("leg_fl_low", "leg_fl", (-0.060, Y(400), Z(301)), 0.03),
    ("leg_hl", "body", (-0.054, Y(290), Z(536)), 0.05),
    ("leg_hl_low", "leg_hl", (-0.062, Y(410), Z(556)), 0.03),
    ("leg_fr", "body", (0.052, Y(290), Z(298)), 0.05),
    ("leg_fr_low", "leg_fr", (0.060, Y(400), Z(301)), 0.03),
    ("leg_hr", "body", (0.054, Y(290), Z(536)), 0.05),
    ("leg_hr_low", "leg_hr", (0.062, Y(410), Z(556)), 0.03),
    ("tail", "body", (0.0, Y(268), Z(585)), 0.03),
]


def build(level=0, head_turn=20.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = L.turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn,
                        np.array([0.0, Y(280), Z(260)]), Y(300), Y(230))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

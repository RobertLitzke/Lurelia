"""Rabbit, traced from refs/rabbit_sheet.jpg (the user's four-view sheet).

Started from the coyote (coyote.py): body rings, neck slices, head rows and
traced leg tables, at a real rabbit's size (0.44 m nose to rump, 0.40 m to
the ear tips). A crouched hopper instead of a runner: a round head with big
eyes and long upright ears, a short neck under a ruff, slim fore legs, the
haunch filling the back of the body, long hind feet flat on the ground, and
a white puff of a tail.

The game's rabbit has one bone a leg and no neck bone (its rig's plan is
"hopper"), so each leg is one bone and the neck skin blends from the body
into the head.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "rabbit"
TITLE = "Rabbit"
GAME_CREATURE = "rabbit"
HEAD_FOCUS = (0.0, 0.33, -0.26)  # after SCALE
# Traced at a real rabbit's size. The user wants it the voxel rabbit's size: that
# one is chunkier (0.64 m long, 0.68 m to the ear tips, 0.39 m at the back,
# 0.28 m wide, against 0.50, 0.41, 0.25 and 0.18 traced), so 1.45 splits it.
SCALE = 1.45
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/rabbit_sheet.jpg", crop=(1140, 50, 1760, 565), nose_px=28, rump_px=508,
                 ground_px=503, nose_z=-0.25, length=0.40, floor_cut=497),
    # the top panel is drawn larger: nose to the back of the haunch (z 0.19) there
    "top": dict(image="refs/rabbit_sheet.jpg", crop=(150, 700, 880, 990), nose_px=22, rump_px=645,
                mid_px=145, nose_z=-0.25, length=0.44, bg="rows"),
}


COAT = rgb(196, 152, 104)      # warm tan sides
COAT_TOP = rgb(174, 128, 84)   # darker back
COAT_DARK = rgb(146, 104, 68)  # the creases, the back of the neck
CREAM = rgb(224, 208, 184)     # chest, belly, chin
BELLY = rgb(214, 200, 182)
FACE = rgb(204, 164, 120)
CHEEK = rgb(214, 186, 148)
EAR_IN = rgb(208, 142, 128)    # pink inside the ears
EAR_RIM = rgb(150, 110, 78)
PAW = rgb(200, 166, 128)
PUFF = rgb(236, 228, 214)
NOSE = rgb(172, 112, 104)      # the small pink-brown nose
MOUTH = rgb(98, 70, 56)
LID = rgb(58, 40, 30)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, NOSE, MOUTH]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top view
    (-0.165, 0.190, 0.100, 0.036, 0.55),  # chest front, under the head
    (-0.135, 0.235, 0.076, 0.050, 0.50),
    (-0.085, 0.250, 0.062, 0.060, 0.50),  # under the shoulder
    (-0.045, 0.242, 0.052, 0.058, 0.55),  # the crease behind the shoulder
    (0.000, 0.244, 0.048, 0.066, 0.60),
    (0.040, 0.250, 0.050, 0.076, 0.62),
    (0.080, 0.246, 0.055, 0.084, 0.64),   # the haunch, full
    (0.120, 0.230, 0.058, 0.084, 0.64),
    (0.150, 0.206, 0.062, 0.076, 0.62),
    (0.175, 0.176, 0.066, 0.062, 0.60),
    (0.195, 0.140, 0.072, 0.042, 0.60),
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.14 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(BELLY, COAT, smooth(0.07, 0.11, y))
    col = mix(col, COAT_TOP, smooth(0.19, 0.24, y))
    # cream chest front
    col = mix(col, CREAM, smooth(-0.10, -0.14, z) * smooth(0.20, 0.14, y))
    # a darker crease where the haunch meets the flank
    crease = smooth(0.012, 0.0, abs(z - 0.03)) * smooth(0.08, 0.12, y) * smooth(0.22, 0.17, y)
    return mix(col, COAT_DARK, 0.35 * crease)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.14, -0.172), end=(0, 0.11, 0.205), jitter=0.0015 if level == 0 else 0.001,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the shoulders up into the back of the head
    (-0.070, 0.235, 0.095, 0.050),
    (-0.100, 0.266, 0.095, 0.050),
    (-0.122, 0.290, 0.115, 0.046),
    (-0.138, 0.298, 0.145, 0.042),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(CREAM, COAT, smooth(0.15, 0.19, c[1]))
        return mix(col, COAT_DARK, 0.55 * smooth(0.23, 0.27, c[1]))  # the darker nape

    skin(m, rings, col, start="flat", end=(0, 0.23, -0.14), jitter=0.002 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.225, -0.112])


HEAD_NOSE = np.array([0.0, 0.205, -0.252])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.96 * a), (brow * w, 0.72 * a), (w, 0.18 * a), (0.99 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A round skull, full cheeks, a short blunt muzzle
    (0.00, (0.044, 0.074, 0.070, 0.92, 0.98)),
    (0.18, (0.053, 0.084, 0.085, 0.92, 1.04)),
    (0.36, (0.057, 0.084, 0.072, 0.92, 1.06)),  # the cheeks, widest (the front panel's width)
    (0.52, (0.050, 0.077, 0.052, 0.94, 1.02)),
    (0.66, (0.040, 0.066, 0.043, 0.94, 0.96)),
    (0.80, (0.030, 0.047, 0.035, 0.92, 0.92)),
    (0.92, (0.020, 0.025, 0.022, 0.90, 0.90)),
]


EYE_S = 0.42


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:
            return NOSE if side_j <= 1 else (MOUTH if side_j == half - 1 else CHEEK)
        s = ss[max(i, 0)]
        low = (4 <= side_j) if level == 0 else (3 <= side_j)
        if low:
            return mix(CHEEK, CREAM, smooth(0.5, 0.8, s) if side_j >= half - 1 else 0.0)
        top = side_j <= 1
        base = mix(COAT_TOP, FACE, smooth(0.10, 0.40, s)) if top else mix(COAT, FACE, smooth(0.1, 0.3, s))
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.002, jitter=0.001 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: big, dark and round, high on the side of the head. A rabbit is
    # prey: they look out more than forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[2][1]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.45 + v * 0.10)  # forward enough to show head-on, as the front panel has them
        c0 = head_at(EYE_S) + v * (0.30 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.2, -u * side)  # seated from straight out, then turned
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.20 * max(0.0, x)  # a round eye, a little pointed toward the nose
            ring.append((x * 0.0175, y * 0.0150 - 0.0020 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.001, depth=0.002)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.003)
    return t, u, v


# Set apart on the sides of the crown and splayed, as the front panel has them
EAR_BASE = np.array([0.032, 0.288, -0.130])
EAR_TIP = np.array([0.088, 0.430, -0.102])


EAR_TIP_FROM = 2.0  # past this fraction of the ear every face is EAR_RIM (mountain_hare.py's dark tips); 2: none


def ear(m, level, side):
    """A long upright ear, cupped open to the front, pink inside."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.12 * side, 0.0, -1.0]))  # the hollow opens forward
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # A spoon: the root narrow and sunk into the skull, broad through the
    # middle, a rounded tip. Each row is a thick rim round a pink hollow that
    # opens forward, with a rounded back; the ear bows back a little along
    # its length. A four-point sliver crumpled when the ear turned.
    rows = [(-0.18, 0.011, 0.011), (0.02, 0.018, 0.014), (0.20, 0.028, 0.015), (0.42, 0.034, 0.015),
            (0.64, 0.034, 0.014), (0.81, 0.028, 0.012), (0.93, 0.018, 0.010), (0.99, 0.008, 0.007)]
    if level:
        rows = [rows[i] for i in (0, 2, 4, 6, 7)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - face * 0.012 * max(s, 0.0) ** 2
        rings.append(np.array([c + across * w + face * th * 0.45,            # front rim
                               c + across * 0.45 * w - face * th * 0.15,    # into the hollow
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,           # the rounded back
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if f > EAR_TIP_FROM:
            return EAR_RIM
        if j == 1 and 0.06 < f < 0.95:
            return EAR_IN
        if j in (0, 2) and 0.10 < f < 0.90:
            return mix(EAR_IN, FACE, 0.45)
        return mix(FACE, EAR_RIM, 0.5 * smooth(0.5, 1.0, f))

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - face * 0.012)
    return base


# ------------------------------------------------------------------ legs
# Fore legs from the side view: x, z, y, lateral half-width, front reach, back reach.


FORE = [
    (0.034, -0.090, 0.150, 0.020, 0.024, 0.024),  # inside the shoulder
    (0.040, -0.088, 0.100, 0.017, 0.019, 0.020),  # elbow
    (0.042, -0.094, 0.055, 0.013, 0.013, 0.014),  # forearm
    (0.042, -0.098, 0.022, 0.012, 0.012, 0.012),  # wrist
    (0.042, -0.104, 0.009, 0.015, 0.032, 0.013),  # paw
    (0.042, -0.106, 0.0, 0.015, 0.036, 0.013),   # sole
]


THIGH = [  # the folded thigh inside the haunch: x, z, y, half-width, front reach, back reach
    (0.050, 0.110, 0.170, 0.020, 0.030, 0.030),
    (0.060, 0.115, 0.140, 0.026, 0.055, 0.055),
    (0.066, 0.122, 0.095, 0.026, 0.062, 0.060),
    (0.068, 0.130, 0.055, 0.024, 0.052, 0.056),
    (0.067, 0.150, 0.032, 0.020, 0.040, 0.046),
]


FOOT = [  # heel to toes along the ground: x, z, height, half-width
    (0.068, 0.200, 0.036, 0.016),
    (0.068, 0.165, 0.042, 0.020),
    (0.066, 0.100, 0.028, 0.019),
    (0.064, 0.045, 0.020, 0.018),
    (0.062, 0.012, 0.013, 0.015),
]


def leg_rings(rows, side, sides, stride=0.0, top=1.0):
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = [(w * math.cos(2 * math.pi * k / sides), (b if math.sin(2 * math.pi * k / sides) > 0 else f)
                * math.sin(2 * math.pi * k / sides)) for k in range(sides)]
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    return path, rings


def fore_leg(m, level, side, rest=False):
    rows = FORE if level == 0 else [FORE[i] for i in (0, 1, 3, 4, 5)]
    stride = 0.0 if rest or side < 0 else 0.035  # the far fore leg stands back, as painted
    path, rings = leg_rings(rows, side, 6 if level == 0 else 5, stride, 0.12)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return PAW
        return mix(mix(COAT, CREAM, 0.25), COAT, smooth(0.05, 0.12, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.004, end="flat", jitter=0.0, seed=3 + side, organic=0.8 * ORGANIC)


def hind_leg(m, level, side, rest=False):
    rows = THIGH if level == 0 else [THIGH[i] for i in (0, 2, 4)]
    stride = 0.0 if rest or side < 0 else 0.0
    path, rings = leg_rings(rows, side, 6 if level == 0 else 5, stride)
    skin(m, rings, lambda c, *_: mix(BELLY, mix(COAT, COAT_TOP, 0.2), smooth(0.02, 0.07, c[1])), start=path[0] + UP * 0.004, end="flat", jitter=0.0, seed=5 + side,
         organic=0.8 * ORGANIC)
    # the long hind foot flat on the ground, heel to toes
    rows = FOOT if level == 0 else [FOOT[i] for i in (0, 2, 4)]
    rings = []
    for x, z, h, w in rows:
        # a low D: flat sole, rounded top
        pts = [(0.0, h), (0.75 * w, 0.85 * h), (w, 0.40 * h), (0.85 * w, 0.0), (-0.85 * w, 0.0), (-w, 0.40 * h),
               (-0.75 * w, 0.85 * h)]
        rings.append(np.array([(x * side + px, py, z) for px, py in pts]))
    n = len(rows)

    def col(c, i, j):
        if c[1] <= 0.004:
            return mix(PAW, BELLY, 0.3)
        return mix(COAT, PAW, smooth(2.5, 3.5, i) * (1 if level == 0 else 0) + smooth(0.010, 0.0, c[1] - 0.0))

    skin(m, rings, col, start=(x * 0 + rows[0][0] * side, 0.016, 0.205), end=(rows[-1][0] * side, 0.005, 0.001),
         organic=0.0)


TAIL = [  # inside the rump, out and up to a white puff
    ((0.0, 0.082, 0.178), 0.018),
    ((0.0, 0.076, 0.200), 0.027),
    ((0.0, 0.082, 0.220), 0.029),
    ((0.0, 0.095, 0.236), 0.020),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w * 1.05, w, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(PUFF, COAT, 0.45 * smooth(0.18, 0.17, c[2]))

    skin(m, rings, col, start="flat", end=(0.0, 0.108, 0.246), jitter=0.002 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head and ears about the top of the neck, the neck by a share
    growing with height."""
    pivot = np.array([0.0, 0.18, -0.08])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.18, 0.26, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Grazing: with no neck bone the graze motor pitches the head alone, and its
# 1.1 rad tucked the nose into the chest and laid the ears over the eyes.
# A smaller drop with the body crouched brings the nose to the grass.
FEED = {"feed_head": 0.7, "feed_crouch": 0.25}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/rabbit.json "rig", plan "hopper"): one
# bone a leg, no neck bone. Joints in metres at the traced size (build()
# applies SCALE), and the blend past each joint.
BONES = [
    ("body", None, (0.0, 0.15, 0.02), 0.0),
    ("head", "body", (0.0, 0.20, -0.095), 0.06),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.038, 0.125, -0.090), 0.035),
    ("leg_fr", "body", (0.038, 0.125, -0.090), 0.035),
    ("leg_hl", "body", (-0.058, 0.150, 0.115), 0.04),
    ("leg_hr", "body", (0.058, 0.150, 0.115), 0.04),
    ("tail", "body", (0.0, 0.082, 0.182), 0.015),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl", fore_leg, (-1, rest)), ("fore_r", "leg_fr", fore_leg, (1, rest)),
              ("hind_l", "leg_hl", hind_leg, (-1, rest)), ("hind_r", "leg_hr", hind_leg, (1, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

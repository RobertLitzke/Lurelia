"""Black-tailed jackrabbit, traced from refs/jackrabbit_sheet.jpg (the user's four-view sheet).

Started from the rabbit (rabbit.py), at a real jackrabbit's size (0.55 m nose
to rump, 0.54 m to the ear tips). A hare standing tall rather than a crouched
rabbit: long fore legs, the hind leg standing on a long foot with the hock
raised, a deep head with a straight face, very long ears with dark tips and a
tail dark on top and white below.

The game's jackrabbit is `like` rabbit and shares its rig (plan "hopper"):
one bone a leg and no neck bone, so the neck skin blends from the body into
the head.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "jackrabbit"
TITLE = "Jackrabbit"
GAME_CREATURE = "jackrabbit"
HEAD_FOCUS = (0.0, 0.50, -0.38)  # after SCALE
# Traced at a real jackrabbit's size. The voxel jackrabbit is the voxel rabbit
# at 1.3 (0.83 m long, 0.50 m at the back); 1.45, the faceted rabbit's scale,
# brings the trace to 0.80 m and 0.52 m.
SCALE = 1.45
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/jackrabbit_sheet.jpg", crop=(1160, 40, 1760, 575), nose_px=20, rump_px=536,
                 ground_px=526, nose_z=-0.34, length=0.55, floor_cut=519),
    # the top panel is drawn at its own scale: nose to the tail tip (z 0.259) there
    "top": dict(image="refs/jackrabbit_sheet.jpg", crop=(195, 730, 870, 960), nose_px=17, rump_px=660,
                mid_px=120, nose_z=-0.34, length=0.599, bg="rows"),
}


COAT = rgb(184, 142, 100)      # warm tan sides
COAT_TOP = rgb(158, 124, 94)   # the greyer back, grizzled
COAT_DARK = rgb(130, 94, 64)   # the creases, the nape
CREAM = rgb(226, 212, 188)     # muzzle, chin
BELLY = rgb(204, 186, 160)
CHEST = rgb(196, 150, 100)     # the warm chest front
FACE = rgb(196, 154, 110)
CHEEK = rgb(218, 190, 150)
EAR_IN = rgb(198, 132, 106)    # pink-brown inside the ears
EAR_RIM = rgb(150, 114, 84)
EAR_BLACK = rgb(58, 44, 36)      # the black tips
PAW = rgb(210, 178, 140)
PUFF = rgb(234, 224, 204)
TAIL_TOP = rgb(66, 52, 42)     # the black top of the tail
NOSE = rgb(118, 96, 84)
MOUTH = rgb(92, 66, 52)
LID = rgb(54, 36, 26)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, NOSE, MOUTH, EAR_BLACK, TAIL_TOP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top view
    (-0.235, 0.300, 0.220, 0.040, 0.55),  # chest front, under the throat
    (-0.205, 0.328, 0.192, 0.060, 0.50),
    (-0.160, 0.342, 0.178, 0.072, 0.50),  # under the shoulder
    (-0.110, 0.340, 0.172, 0.074, 0.52),
    (-0.060, 0.344, 0.168, 0.070, 0.55),  # the crease behind the shoulder
    (0.000, 0.354, 0.172, 0.074, 0.60),
    (0.050, 0.360, 0.182, 0.082, 0.62),
    (0.100, 0.358, 0.184, 0.090, 0.64),   # the haunch, full
    (0.140, 0.345, 0.180, 0.091, 0.64),
    (0.172, 0.318, 0.178, 0.080, 0.62),
    (0.196, 0.284, 0.182, 0.062, 0.60),
    (0.210, 0.252, 0.192, 0.040, 0.60),
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.24 * d), (w, top - 0.48 * d),
                (0.90 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.14 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(BELLY, COAT, smooth(0.19, 0.23, y))
    col = mix(col, COAT_TOP, smooth(0.30, 0.345, y))
    # the warm chest front
    col = mix(col, CHEST, smooth(-0.17, -0.21, z) * smooth(0.33, 0.28, y))
    # a darker crease where the haunch meets the flank
    crease = smooth(0.014, 0.0, abs(z - 0.045)) * smooth(0.20, 0.24, y) * smooth(0.34, 0.29, y)
    return mix(col, COAT_DARK, 0.35 * crease)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.262, -0.244), end=(0, 0.222, 0.218), jitter=0.0015 if level == 0 else 0.001,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the shoulders up into the back of the head
    (-0.140, 0.325, 0.225, 0.056),
    (-0.170, 0.348, 0.250, 0.053),
    (-0.192, 0.370, 0.272, 0.047),
    (-0.212, 0.384, 0.292, 0.040),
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
        col = mix(CHEST, COAT, smooth(0.28, 0.32, c[1]))
        return mix(col, COAT_DARK, 0.45 * smooth(0.34, 0.37, c[1]))  # the darker nape

    skin(m, rings, col, start="flat", end=(0, 0.33, -0.222), jitter=0.002 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.350, -0.185])


HEAD_NOSE = np.array([0.0, 0.320, -0.340])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.96 * a), (brow * w, 0.72 * a), (w, 0.18 * a), (0.99 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A deep head, a straight face, a blunt muzzle
    (0.00, (0.040, 0.050, 0.060, 0.92, 0.98)),
    (0.20, (0.046, 0.066, 0.056, 0.92, 1.02)),
    (0.40, (0.049, 0.072, 0.054, 0.92, 1.04)),  # the cheeks, widest (the front panel's width)
    (0.55, (0.047, 0.067, 0.045, 0.94, 1.00)),
    (0.70, (0.039, 0.058, 0.038, 0.94, 0.96)),
    (0.84, (0.029, 0.038, 0.032, 0.92, 0.92)),
    (0.95, (0.019, 0.021, 0.022, 0.90, 0.90)),
]


EYE_S = 0.52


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
        if low:  # pale cheeks and a cream chin toward the muzzle, the face colour behind
            col = mix(FACE, CHEEK, smooth(0.35, 0.75, s))
            return mix(col, CREAM, smooth(0.6, 0.9, s) if side_j >= half - 1 else 0.0)
        top = side_j <= 1
        base = mix(COAT_TOP, FACE, smooth(0.10, 0.40, s)) if top else mix(COAT, FACE, smooth(0.1, 0.3, s))
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.002, jitter=0.001 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: big, dark and round, high on the side of the head. A rabbit is
    # prey: they look out more than forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[3][1]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.45 + v * 0.10)  # forward enough to show head-on, as the front panel has them
        c0 = head_at(EYE_S) + v * (0.42 * a)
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
            ring.append((x * 0.0150, y * 0.0125 - 0.0018 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.001, depth=0.002)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.003)
    return t, u, v


# Set apart on the sides of the crown and splayed, as the front panel has them
EAR_BASE = np.array([0.034, 0.398, -0.205])
EAR_TIP = np.array([0.076, 0.540, -0.172])


def ear(m, level, side):
    """A very long upright ear, cupped open to the front, pink inside, black at the tip."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.40 * side, 0.0, -1.0]))  # the hollow opens forward and out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # A spoon: the root narrow and sunk into the skull, broad through the
    # middle, a rounded tip. Each row is a thick rim round a pink hollow that
    # opens forward, with a rounded back; the ear bows back a little along
    # its length. A four-point sliver crumpled when the ear turned.
    rows = [(-0.18, 0.010, 0.010), (0.02, 0.017, 0.012), (0.20, 0.025, 0.013), (0.42, 0.029, 0.013),
            (0.64, 0.028, 0.012), (0.81, 0.023, 0.011), (0.93, 0.015, 0.009), (0.99, 0.006, 0.006)]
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
        if f > 0.86:
            return EAR_BLACK
        if j == 1 and 0.06 < f < 0.84:
            return EAR_IN
        if j in (0, 2) and 0.10 < f < 0.84:
            return mix(EAR_IN, FACE, 0.45)
        return mix(mix(FACE, EAR_RIM, 0.6 * smooth(0.3, 0.8, f)), EAR_BLACK, 0.6 * smooth(0.72, 0.86, f))

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - face * 0.012)
    return base


# ------------------------------------------------------------------ legs
# Fore legs from the side view: x, z, y, lateral half-width, front reach, back reach.


FORE = [
    (0.048, -0.135, 0.255, 0.024, 0.034, 0.034),  # inside the shoulder
    (0.055, -0.135, 0.178, 0.020, 0.028, 0.026),  # elbow
    (0.060, -0.140, 0.100, 0.015, 0.020, 0.018),  # forearm
    (0.061, -0.148, 0.034, 0.013, 0.016, 0.015),  # wrist
    (0.062, -0.157, 0.011, 0.017, 0.032, 0.016),  # paw
    (0.062, -0.159, 0.0, 0.017, 0.034, 0.016),   # sole
]


THIGH = [  # the thigh inside the haunch, then the shin down and back to the hock
    (0.050, 0.118, 0.290, 0.026, 0.040, 0.040),
    (0.058, 0.122, 0.240, 0.030, 0.070, 0.070),
    (0.062, 0.130, 0.195, 0.028, 0.070, 0.070),  # the thigh's lower edge, knee to the back of the haunch
    (0.066, 0.150, 0.165, 0.022, 0.040, 0.040),
    (0.069, 0.180, 0.135, 0.018, 0.026, 0.026),
    (0.071, 0.205, 0.115, 0.016, 0.020, 0.018),
]


FOOT = [  # hock to toes, standing on the long foot: x, z, height, half-width
    (0.073, 0.226, 0.118, 0.016),  # the hock, the shin's end inside it
    (0.072, 0.206, 0.132, 0.018),
    (0.072, 0.186, 0.085, 0.018),
    (0.071, 0.168, 0.040, 0.018),
    (0.069, 0.148, 0.024, 0.017),
    (0.068, 0.128, 0.011, 0.014),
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
    stride = 0.0 if rest or side < 0 else -0.02  # the far fore leg stands a little ahead, as painted
    path, rings = leg_rings(rows, side, 6 if level == 0 else 5, stride, 0.20)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return PAW
        return mix(mix(COAT, CREAM, 0.25), COAT, smooth(0.06, 0.16, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.004, end="flat", jitter=0.0, seed=3 + side, organic=0.8 * ORGANIC)


def hind_leg(m, level, side, rest=False):
    rows = THIGH if level == 0 else [THIGH[i] for i in (0, 2, 4, 5)]
    stride = 0.0 if rest or side < 0 else -0.11  # the far hind foot stands well ahead, as painted
    path, rings = leg_rings(rows, side, 6 if level == 0 else 5, stride, 0.30)
    skin(m, rings, lambda c, *_: mix(BELLY, mix(COAT, COAT_TOP, 0.2), smooth(0.14, 0.22, c[1])), start=path[0] + UP * 0.004, end="flat", jitter=0.0, seed=5 + side,
         organic=0.8 * ORGANIC)
    # the long hind foot flat on the ground, heel to toes
    rows = FOOT if level == 0 else [FOOT[i] for i in (0, 1, 3, 5)]
    rings = []
    foot_stride = stride * (1.0 - THIGH[-1][2] / 0.30)  # as far as the shin's end moved
    for x, z, h, w in rows:
        z += foot_stride
        # a low D: flat sole, rounded top
        pts = [(0.0, h), (0.75 * w, 0.85 * h), (w, 0.40 * h), (0.85 * w, 0.0), (-0.85 * w, 0.0), (-w, 0.40 * h),
               (-0.75 * w, 0.85 * h)]
        rings.append(np.array([(x * side + px, py, z) for px, py in pts]))
    n = len(rows)

    def col(c, i, j):
        if c[1] <= 0.004:
            return mix(PAW, BELLY, 0.3)
        return mix(COAT, PAW, smooth(2.5, 3.5, i) * (1 if level == 0 else 0) + smooth(0.010, 0.0, c[1] - 0.0))

    skin(m, rings, col, start=(rows[0][0] * side, 0.060, rows[0][1] + foot_stride + 0.004),
         end=(rows[-1][0] * side, 0.004, rows[-1][1] + foot_stride - 0.010),
         organic=0.0)


TAIL = [  # inside the rump, out and up to a white puff
    ((0.0, 0.228, 0.192), 0.016),
    ((0.0, 0.230, 0.214), 0.022),
    ((0.0, 0.236, 0.234), 0.024),
    ((0.0, 0.245, 0.250), 0.016),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w * 1.05, w, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        # black on top, white below and at the tip
        top = smooth(0.226, 0.240, c[1]) * smooth(0.258, 0.245, c[2])
        return mix(mix(PUFF, COAT, 0.45 * smooth(0.20, 0.19, c[2])), TAIL_TOP, top)

    skin(m, rings, col, start="flat", end=(0.0, 0.252, 0.262), jitter=0.002 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head and ears about the top of the neck, the neck by a share
    growing with height."""
    pivot = np.array([0.0, 0.30, -0.15])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.30, 0.38, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Grazing: the rig has no neck bone and one bone a leg, so the legs can't
# bend and a crouch would sink the feet. The head joint sits low in the chest
# instead, and a deeper turn swings the neck and head down until the nose
# reaches the grass ahead of the fore paws.
FEED = {"feed_head": 1.3, "feed_crouch": 0.0}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/rabbit.json "rig", plan "hopper"): one
# bone a leg, no neck bone. Joints in metres at the traced size (build()
# applies SCALE), and the blend past each joint.
BONES = [
    ("body", None, (0.0, 0.27, 0.02), 0.0),
    # low in the chest, so the neck swings down with the head when it feeds
    ("head", "body", (0.0, 0.270, -0.150), 0.07),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.050, 0.235, -0.135), 0.04),
    ("leg_fr", "body", (0.050, 0.235, -0.135), 0.04),
    ("leg_hl", "body", (-0.058, 0.270, 0.110), 0.045),
    ("leg_hr", "body", (0.058, 0.270, 0.110), 0.045),
    ("tail", "body", (0.0, 0.228, 0.196), 0.015),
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

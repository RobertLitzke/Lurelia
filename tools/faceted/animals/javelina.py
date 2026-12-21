"""Collared peccary (javelina), traced from refs/javelina_sheet.jpg (the user's four-view sheet).

Built on the warthog's code (warthog.py, from boar.py): a small grizzled grey-brown pig with a
wedge head on a thick neck, a small pink-brown nose disc, round upright ears, a bristly crest
from the poll down the back, and the pale collar band that runs from the withers down and
forward round the shoulders. No tusks show and no tail. Traced at 0.95 m nose to rump, 0.56 m
at the withers (the crest to 0.61).

The javelina is `like: boar` in the library, so it takes the boar's rig: one bone a leg, ear
bones, a neck and a tail (the tail bone gets no geometry).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "javelina"
TITLE = "Javelina"
GAME_CREATURE = "javelina"
REFS = {
    "side": dict(image="refs/javelina_sheet.jpg", crop=(1070, 130, 1780, 590), nose_px=26, rump_px=680,
                 ground_px=440, nose_z=-0.589, length=0.95, bg="corner", floor_cut=410),
    # widths only; the ears are lost in the backdrop
    "top": dict(image="refs/javelina_sheet.jpg", crop=(160, 735, 870, 975), nose_px=18, rump_px=695, mid_px=113,
                nose_z=-0.589, length=0.95, bg="rows"),
}
SCALE = 1.0  # set against the voxel javelina (the voxel boar at 0.72); see compare.py
HEAD_FOCUS = (0.0, 0.46 * SCALE, -0.42 * SCALE)

ORGANIC = 1.0

BROWN = rgb(124, 98, 80)       # the grizzled coat: faces between brown and grey
GREY = rgb(120, 114, 108)
COAT_TOP = rgb(138, 122, 110)
COAT_LOW = rgb(84, 72, 64)
BELLY = rgb(62, 52, 44)
CREST = rgb(92, 80, 72)
CREST_LIGHT = rgb(142, 132, 122)
COLLAR = rgb(222, 210, 192)
COLLAR_SHADE = rgb(190, 178, 162)
FACE = rgb(146, 128, 110)
BROW = rgb(150, 140, 128)
CHEEK = rgb(152, 138, 120)     # the pale cheeks
SNOUT = rgb(110, 100, 94)
JAW = rgb(96, 82, 72)
PAD = rgb(150, 104, 94)        # the pink-brown nose disc
PAD_SIDE = rgb(112, 92, 84)
EYE = rgb(20, 14, 10)
LEG = rgb(80, 68, 60)
HOOF = rgb(62, 56, 54)
EAR_IN = rgb(80, 62, 52)
ACCENTS = [PAD, EYE, HOOF, COLLAR]


def coat(c):
    """Grizzled: each face somewhere between the brown and the grey, mirrored across the spine."""
    k = 0.5 + 0.5 * hash3(np.array([abs(c[0]), c[1], c[2]]) * 23.0)
    return mix(BROWN, GREY, k)


# ------------------------------------------------------------------ the collar


def collar_z(y):
    """The middle of the pale band along z: from the withers down and forward to the lower neck."""
    return -0.155 + 0.295 * (y - 0.55)


COLLAR_HALF = 0.028
COLLAR_LOW = 0.30


def in_collar(c):
    return c[1] > COLLAR_LOW and abs(c[2] - collar_z(c[1])) < COLLAR_HALF


COLLAR_EDGES = [  # near-linear fields, each cut only where the band shows
    (lambda P: abs(P[2] - collar_z(P[1])) - COLLAR_HALF, lambda P: P[1] > COLLAR_LOW - 0.01),
    (lambda P: P[1] - COLLAR_LOW, lambda P: abs(P[2] - collar_z(P[1])) < COLLAR_HALF + 0.01),
]


def cut_collar(m, V, T, colour, level, seed):
    if level == 0:
        for f, where in COLLAR_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    tone = 0.03 + 0.06 * ORGANIC
    m.add(V, T, [np.clip(colour(c) * (1 + tone * hash3(c * 3.3 + seed)), 0, 1) for c in (V[t].mean(0) for t in T)])


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel, crest): side columns between the legs, widths from the top panel
    (-0.33, 0.53, 0.30, 0.10, 0.35, 0.012),   # inside the neck
    (-0.28, 0.552, 0.25, 0.12, 0.35, 0.012),  # brisket
    (-0.20, 0.56, 0.23, 0.135, 0.40, 0.012),  # under the shoulder mass
    (-0.13, 0.555, 0.228, 0.14, 0.45, 0.01),
    (-0.06, 0.55, 0.228, 0.135, 0.50, 0.008),  # the crease behind the shoulder
    (0.02, 0.548, 0.225, 0.15, 0.56, 0.006),  # ribs
    (0.09, 0.553, 0.232, 0.145, 0.56, 0.004),
    (0.15, 0.56, 0.25, 0.135, 0.50, 0.0),     # flank hollow
    (0.21, 0.552, 0.27, 0.138, 0.45, 0.0),    # haunch
    (0.27, 0.525, 0.29, 0.128, 0.45, 0.0),
    (0.315, 0.48, 0.32, 0.10, 0.50, 0.0),
    (0.35, 0.43, 0.36, 0.055, 0.50, 0.0),
]


def section(top, bot, w, keel, crest, level):
    d = top - bot
    if level == 0:
        return [(0, top + crest), (0.22 * w, top - 0.03 * d), (0.80 * w, top - 0.15 * d), (w, top - 0.45 * d),
                (0.92 * w, top - 0.72 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top + crest), (0.75 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    if in_collar(c):
        return mix(COLLAR, COLLAR_SHADE, smooth(0.42, 0.32, c[1]))
    col = mix(coat(c), COAT_TOP, 0.5 * smooth(0.46, 0.54, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.34, 0.27, c[1]))
    col = mix(col, BELLY, smooth(0.27, 0.235, c[1]))
    crest = smooth(0.05, 0.02, abs(c[0])) * smooth(0.52, 0.55, c[1])
    return mix(col, CREST, 0.6 * crest)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, cr, level))])
             for z, top, bot, w, k, cr in rows]
    tmp = Model()
    skin(tmp, rings, body_colour, start=(0, 0.42, -0.36), end=(0, 0.40, 0.365),
         jitter=0.005 if level == 0 else 0.003, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    cut_collar(m, V, T, body_colour, level, 0.0)


# ------------------------------------------------------------------ neck, crest


NECK = [  # z, crest, throat, half-width: a thick short neck from inside the shoulders into the head
    (-0.26, 0.56, 0.27, 0.115),
    (-0.31, 0.565, 0.285, 0.105),
    (-0.36, 0.55, 0.31, 0.09),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.30, a * 0.86), (w, a * 0.15), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck_colour(c, *_):
    if in_collar(c):
        return mix(COLLAR, COLLAR_SHADE, smooth(0.42, 0.32, c[1]))
    col = mix(COAT_LOW, coat(c), smooth(0.33, 0.45, c[1]))
    return mix(col, CREST, 0.6 * smooth(0.05, 0.02, abs(c[0])) * smooth(0.53, 0.56, c[1]))


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate([NECK[k] for k in ((0, 1, 2) if level == 0 else (0, 2))]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:  # a bristly ruff under the throat, points in and out
            half = [(x * (1 + 0.06 * (1 if (i + q) % 2 else -1)) if q >= 3 and q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    tmp = Model()
    skin(tmp, rings, neck_colour, start="flat", end=(0, 0.43, -0.40), jitter=0.004 if level == 0 else 0.002, seed=1,
         organic=ORGANIC)
    V, T, _ = tmp.arrays()
    cut_collar(m, V, T, neck_colour, level, 1.0)


CREST_LINE = [(-0.40, 0.555), (-0.36, 0.565), (-0.30, 0.56), (-0.20, 0.56), (-0.13, 0.555), (-0.06, 0.55),
              (0.02, 0.548), (0.09, 0.553), (0.15, 0.56), (0.21, 0.552), (0.27, 0.525)]
MANE_ROWS = [  # z, height over the crest line, half-thickness at its root
    (-0.39, 0.03, 0.018),
    (-0.31, 0.055, 0.028),
    (-0.21, 0.05, 0.03),
    (-0.10, 0.045, 0.03),
    (0.00, 0.035, 0.028),
    (0.10, 0.028, 0.024),
    (0.19, 0.018, 0.018),
    (0.26, 0.005, 0.01),
]


def crest_at(z):
    return float(np.interp(z, [p[0] for p in CREST_LINE], [p[1] for p in CREST_LINE]))


def mane(m, level):
    """The bristly crest: a ragged brush along the spine, swept back, its lower edge sunk in the skin."""
    zs = [r[0] for r in MANE_ROWS]
    n = 11 if level == 0 else 6
    rings = []
    for i, z in enumerate(np.linspace(MANE_ROWS[0][0], MANE_ROWS[-1][0], n)):
        h, t = (float(np.interp(z, zs, [r[k] for r in MANE_ROWS])) for k in (1, 2))
        if level == 0 and 0 < i < n - 1:
            h *= 1.0 if i % 2 == 0 else 0.65
        y0 = crest_at(z)
        back = 0.5 * h
        half = [(0.0, y0 + h, back), (t * 0.35, y0 + h * 0.6, back * 0.6), (t, y0 + 0.003, 0.0),
                (t * 0.85, y0 - 0.03, 0.0), (0.0, y0 - 0.035, 0.0)]
        ring = [(x, y, z + dz) for x, y, dz in half] + [(-x, y, z + dz) for x, y, dz in reversed(half[1:-1])]
        rings.append(np.array(ring))

    def col(c, i, j):
        if in_collar(c):
            return COLLAR_SHADE
        return mix(CREST, CREST_LIGHT, 0.6 if (i + j) % 3 == 0 else 0.0)

    skin(m, rings, col, start="flat", end="flat", jitter=0.002 if level == 0 else 0.0, seed=9, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 0.445, -0.36])
HEAD_NOSE = np.array([0.0, 0.352, -0.585])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, chin: a wedge, broad jowls to a narrow snout."""
    return [(0, a), (0.55 * w, 0.95 * a), (brow * w, 0.60 * a), (w, 0.05 * a), (0.96 * w, -0.45 * b),
            (jaw * w, -0.85 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths from the front panel at the side panel's scale.
HEAD = [
    (-0.12, (0.10, 0.13, 0.20, 0.88, 0.85)),
    (0.05, (0.112, 0.13, 0.19, 0.88, 0.88)),   # jowls under the ears
    (0.22, (0.092, 0.108, 0.145, 0.78, 0.86)),  # the eyes, on the face's corners
    (0.40, (0.076, 0.082, 0.103, 0.90, 0.86)),
    (0.58, (0.056, 0.056, 0.077, 0.94, 0.88)),
    (0.76, (0.043, 0.032, 0.054, 0.96, 0.92)),
    (0.92, (0.037, 0.024, 0.036, 0.98, 0.97)),  # the nose disc's rim
]


EYE_S = 0.24
EYE_UP = 0.046


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return PAD
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)  # 0 top, 3 eye line, 6 chin
        if s >= 0.9:
            return PAD_SIDE
        if side_j >= 5:
            return JAW
        if side_j in (3, 4) and 0.0 <= s < 0.6:
            return CHEEK  # the pale cheeks under the eye
        if s >= 0.6:
            return SNOUT
        if side_j <= 1:
            return BROW if s > 0.15 else mix(FACE, CREST, 0.4)
        return FACE

    skin(m, rings, col, start=head_at(-0.25), end=head_at(1.0) + fr[-1][0] * 0.003, jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.6 - t * 0.6 + v * 0.05)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.016, y * 0.010 - 0.002 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.0015, depth=0.003)
        skin(m, [outer, lid], lambda *_: FACE * 0.6)
        skin(m, [lid], lambda *_: EYE, end=ball)


EAR_BASE = np.array([0.072, 0.535, -0.35])
EAR_TIP = np.array([0.125, 0.61, -0.31])  # front panel: tips at +-0.125, 0.61 up; side: over the poll


def ear(m, level, side):
    """Up, out and a little back from the back of the skull, round-tipped, the hollow forward."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.30 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.014, 0.010), (0.10, 0.034, 0.015), (0.50, 0.037, 0.014), (0.85, 0.024, 0.009)]
    if level:
        rows = [rows[i] for i in (0, 1, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j in (0, 1, 2) and 0.08 < f < 0.95 else mix(FACE, CREST, 0.4)

    skin(m, rings, col, start="flat", end=base + axis * L * 1.04)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.075, -0.16, 0.48, 0.045, 0.06, 0.06),     # top of the shoulder blade, inside the body
    (0.095, -0.16, 0.38, 0.06, 0.075, 0.075),    # shoulder mass
    (0.095, -0.155, 0.27, 0.05, 0.06, 0.06),     # upper arm, elbow
    (0.085, -0.15, 0.18, 0.034, 0.035, 0.038),   # forearm
    (0.08, -0.15, 0.12, 0.027, 0.029, 0.029),    # knee
    (0.078, -0.15, 0.06, 0.022, 0.022, 0.022),   # cannon
    (0.078, -0.155, 0.025, 0.025, 0.029, 0.025),  # pastern
    (0.078, -0.165, 0.0, 0.028, 0.035, 0.021),   # hoof
]


HIND = [
    (0.075, 0.24, 0.47, 0.045, 0.07, 0.07),      # hip, inside the body
    (0.09, 0.24, 0.36, 0.06, 0.09, 0.085),       # haunch
    (0.09, 0.27, 0.25, 0.047, 0.06, 0.055),      # stifle, gaskin
    (0.08, 0.30, 0.16, 0.029, 0.027, 0.031),     # hock
    (0.078, 0.302, 0.09, 0.022, 0.021, 0.021),   # cannon
    (0.078, 0.295, 0.025, 0.025, 0.029, 0.025),  # pastern
    (0.078, 0.282, 0.0, 0.028, 0.035, 0.021),    # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = range(len(rows))
    else:
        keep = (0, 1, 3, 5, 7) if fore else (0, 1, 2, 4, 6)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.07, 0.9)) if fore else ((0.0, 1.0) if side < 0 else (-0.14, 0.8))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.03:
            return HOOF
        return mix(LEG, body_colour(c), smooth(0.24, 0.34, c[1]))

    if not fore:
        skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
             organic=0.8 * ORGANIC)
        return
    # the collar runs down over the shoulder mass: cut it into the fore leg's faces too
    tmp = Model()
    skin(tmp, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    V, T, _ = tmp.arrays()
    cut_collar(m, V, T, lambda c: HOOF if c[1] < 0.03 else mix(LEG, body_colour(c), smooth(0.24, 0.34, c[1])),
               level, 2.0 + side)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.45, -0.24])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.26, -0.35, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The boar's rig (library/creatures/boar.json), which the javelina takes through `like`.
BONES = [
    ("body", None, (0.0, 0.40, 0.0), 0.0),
    ("neck", "body", (0.0, 0.40, -0.22), 0.12),
    ("head", "neck", (0.0, 0.46, -0.36), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.095, 0.40, -0.16), 0.08),
    ("leg_fr", "body", (0.095, 0.40, -0.16), 0.08),
    ("leg_hl", "body", (-0.09, 0.41, 0.24), 0.08),
    ("leg_hr", "body", (0.09, 0.41, 0.24), 0.08),
    ("tail", "body", (0.0, 0.45, 0.33), 0.02),
]

FEED = {"feed_head": -0.4}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"
    neck(m, level)
    mane(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # side 1 puts the ear at -x, the left
        ear(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}"
        leg(m, level, side, False, rest)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * sc for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * sc, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

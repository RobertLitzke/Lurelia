"""Qilin, traced from refs/qilin_sheet.jpg (the user's four-view sheet).

Started from the horse (horse.py), on the horse's rig (library/creatures/qilin.json
is `like: horse`). Traced at 2.1 m nose to buttock, 1.40 m at the withers, the
sheet's own proportions: slimmer and more deer-like than the horse, long legs,
an upright neck, and a dragon's head (a long snout ending in a gold nose pad, a
brow ridge over a gold eye, two swept-back gold horns, ears behind them, long
gold barbels from the snout).

The coat is teal scales with a gold-yellow sheen, cream plates down the throat,
chest and belly, gold below the knees and hocks over dark cloven hooves. The
flames (mane, beard, cheek tufts, the tongues at the shoulders and fetlocks, the
tail) are sprite hair cards (hair.py, `FEATHERS` below) over smooth facets; the
dorsal spines down the back are crest cards. The sheen faces glow a little
(`glow`); the cards can't glow (facets.rs gives card colours a palette slot
with no fourth value).

The sheet's backdrop is a radial gradient that every trace_ref cut took in
between the legs; the panels were cut by hand from a quartic backdrop fit
(refs/qilin_side_mask.png, refs/qilin_top_mask.png).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
from _form import nearest_glow  # noqa: E402

NAME = "qilin"
TITLE = "Qilin"
GAME_CREATURE = "qilin"
HEAD_FOCUS = (0.0, 1.62, -1.15)
SCALE = 1.0
ORGANIC = 1.0
# The side panel: nose x 24, buttock x 510, hooves 528 (2.1 m nose to buttock,
# 0.432 cm a pixel). The top panel is drawn about 1.17x the side's: widths from
# it are scaled to the front panel, which is at the side's scale.
REFS = {
    "side": dict(image="refs/qilin_sheet.jpg", crop=(1080, 40, 1850, 580), nose_px=24, rump_px=510,
                 ground_px=528, nose_z=-1.42, length=2.1, mask="refs/qilin_side_mask.png"),
    "top": dict(image="refs/qilin_sheet.jpg", crop=(140, 740, 980, 960), nose_px=18, rump_px=585,
                mid_px=116, nose_z=-1.42, length=2.1, mask="refs/qilin_top_mask.png"),
}

TEAL = rgb(64, 146, 124)
TEAL_TOP = rgb(92, 170, 132)    # lighter scales over the back
TEAL_DARK = rgb(46, 104, 106)   # the shaded scales, a little blue
VIOLET = rgb(84, 98, 132)       # the cool shadow under the flanks
SHEEN = rgb(204, 202, 118)      # the gold-yellow sheen on some scales (glows a little)
CREAM = rgb(228, 208, 150)      # chest, throat and belly plates
CREAM_SHADE = rgb(196, 170, 112)
GOLD = rgb(224, 176, 88)        # the lower legs
GOLD_LIGHT = rgb(240, 208, 128)
HOOF = rgb(70, 54, 44)
CLEFT = rgb(34, 26, 22)
HORN = rgb(228, 208, 160)
HORN_BASE = rgb(192, 160, 104)
NOSE_PAD = rgb(222, 176, 112)
NOSTRIL = rgb(56, 38, 28)
EYE = rgb(240, 188, 56)         # gold
LID = rgb(34, 54, 50)
EAR_IN = rgb(40, 70, 66)
WHISKER = rgb(226, 196, 124)
FLAME_DEEP = rgb(212, 92, 36)
FLAME = rgb(234, 132, 44)
FLAME_LIGHT = rgb(246, 176, 66)
FLAME_TIP = rgb(250, 212, 104)
ACCENTS = [NOSTRIL, LID, EYE, HOOF, CLEFT]

COLOURS = dict(TEAL=TEAL, TEAL_TOP=TEAL_TOP, TEAL_DARK=TEAL_DARK, VIOLET=VIOLET, SHEEN=SHEEN, CREAM=CREAM,
               CREAM_SHADE=CREAM_SHADE, GOLD=GOLD, GOLD_LIGHT=GOLD_LIGHT, HOOF=HOOF, CLEFT=CLEFT, HORN=HORN,
               HORN_BASE=HORN_BASE, NOSE_PAD=NOSE_PAD, NOSTRIL=NOSTRIL, EYE=EYE, LID=LID, EAR_IN=EAR_IN,
               WHISKER=WHISKER, FLAME_DEEP=FLAME_DEEP, FLAME=FLAME)
# A faint glow on the scales' gold sheen and the eyes; kept low so it reads as a
# shimmer at dusk, not a lamp.
glow = nearest_glow(COLOURS, dict(SHEEN=0.45, EYE=0.6, HORN=0.2))


def scales(c, base, sheen_k=1.0):
    """Teal scales with a gold sheen on some faces, more over the back and
    haunch where the sheet's light catches them, cool violet low down."""
    y = c[1]
    h = hash3(np.round(c * 9.0, 0) * 0.37 + 1.7)
    col = mix(base, TEAL_TOP, smooth(1.10, 1.34, y) * 0.8)
    col = mix(col, VIOLET, 0.45 * smooth(1.0, 0.80, y))
    if h > 0.45:
        col = mix(col, TEAL_DARK, 0.6)
    sheen = (0.18 + 0.30 * smooth(1.05, 1.35, y)) * sheen_k
    if h < -1.0 + sheen:
        col = mix(col, SHEEN, 0.80)
    return col


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: from the side columns, widths from the front and top panels
    (-0.85, 1.16, 0.90, 0.10, 0.45),   # chest front
    (-0.75, 1.31, 0.80, 0.19, 0.30),
    (-0.60, 1.38, 0.745, 0.215, 0.28),  # under the shoulder mass
    (-0.42, 1.405, 0.715, 0.22, 0.32),  # withers
    (-0.28, 1.375, 0.705, 0.215, 0.40),  # the girth, behind the elbow
    (0.00, 1.345, 0.73, 0.235, 0.55),
    (0.22, 1.37, 0.80, 0.205, 0.48),   # flank hollow
    (0.36, 1.395, 0.86, 0.215, 0.45),  # under the haunch mass
    (0.56, 1.35, 0.97, 0.18, 0.42),
    (0.67, 1.25, 1.05, 0.115, 0.50),   # buttock
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.14 * w, top - 0.006 * d), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d),
                (w, top - 0.45 * d), (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    belly = np.interp(z, [-0.85, -0.6, -0.3, 0.0, 0.3, 0.6], [1.02, 0.86, 0.80, 0.82, 0.90, 1.05])
    if y < belly and abs(c[0]) < 0.17:
        return mix(CREAM, CREAM_SHADE, 0.35 * (hash3(c * 11.0) > 0.2))
    return scales(c, TEAL)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 8, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.04, -0.82), end=(0, 1.15, 0.70), jitter=0.005 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck


NECK = [  # z, crest, throat, half-width: vertical slices; the neck rises near upright to the head
    (-0.46, 1.43, 0.88, 0.19),   # inside the shoulders
    (-0.60, 1.52, 0.84, 0.17),
    (-0.78, 1.66, 0.88, 0.135),
    (-0.86, 1.73, 1.00, 0.125),
    (-0.92, 1.785, 1.26, 0.115),
    (-0.99, 1.805, 1.40, 0.105),  # up behind the poll, inside the head below
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.82), (w, a * 0.15), (w * 0.95, -b * 0.40), (w * 0.62, -b * 0.85), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3, 5)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))
    zs = [z for z, *_ in NECK][::-1]
    crest = [t for _, t, _, _ in NECK][::-1]
    throat = [b for _, _, b, _ in NECK][::-1]

    def col(c, *_):
        hi, lo = np.interp(c[2], zs, crest), np.interp(c[2], zs, throat)
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        if f < 0.28 and abs(c[0]) < 0.10:  # the cream plates down the throat
            return mix(CREAM, CREAM_SHADE, 0.4 * (hash3(c * 13.0) > 0.3))
        return scales(c, TEAL)

    skin(m, rings, col, start="flat", end=(0, 1.62, -1.03), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 1.63, -0.98])
HEAD_NOSE = np.array([0.0, 1.54, -1.42])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.62 * w, 0.985 * a), (brow * w, 0.72 * a), (w, 0.20 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head (0 the poll and throat latch, 1 the nose): half-width, above
# the axis, below it, brow, jaw. Heights measured square to the axis from the
# side panel; a flat crown, a brow ridge over the eye at s 0.40, a long snout
# narrowing to the muzzle, then a raised gold nose pad.
HEAD = [  # half-widths from the front panel, which shows a broad, flat dragon's face
    (-0.15, (0.115, 0.150, 0.200, 0.94, 0.95)),
    (0.02, (0.140, 0.172, 0.205, 0.97, 0.95)),
    (0.20, (0.158, 0.175, 0.196, 1.02, 1.00)),
    (0.40, (0.150, 0.150, 0.180, 1.12, 0.94)),
    (0.60, (0.112, 0.100, 0.150, 1.00, 0.90)),
    (0.80, (0.086, 0.052, 0.104, 0.98, 0.90)),
    (0.90, (0.096, 0.064, 0.082, 1.00, 0.90)),   # the nose pad
    (0.985, (0.064, 0.036, 0.046, 0.96, 0.86)),
]
EYE_S = 0.40
PAD_S = 0.84


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 4, 5, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2
    lip = 6 if level == 0 else 4

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        s = ss[min(max(i, 0), len(ss) - 1)]
        s_next = ss[min(max(i + 1, 0), len(ss) - 1)]
        if s_next >= PAD_S + 0.05 and s >= 0.80 and side_j <= (3 if level == 0 else 2):
            return NOSE_PAD
        if i >= len(rows) - 1:
            return NOSE_PAD
        low = (5 <= side_j <= half) if level == 0 else (4 <= side_j <= half)
        if s >= 0.55 and side_j == lip - 1 and j < half + 3:
            return LID  # the mouth line
        if low and s < 0.5:
            return mix(TEAL, CREAM_SHADE, 0.35)  # the jaw, paler under
        return scales(c, mix(TEAL, TEAL_DARK, 0.2), sheen_k=0.4)

    skin(m, rings, col, start=head_at(-0.24), end=head_at(1.0) - fr[-1][2] * 0.02, jitter=0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: an almond lid levelled on the face round a gold domed eye, under
    # the brow, looking out and a little forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        c0 = head_at(EYE_S) + v * (0.36 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)
        look = unit(u * side * 0.70 + t * 0.45 + v * 0.06)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.040 + 0.004, y * 0.026 - 0.006 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.003)
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid + o * 0.001], lambda *_: EYE, end=ball + o * 0.010)

    # Nostrils: a dark diamond on each front corner of the nose pad
    tn, un, vn = path_frames([head_at(0.93), head_at(0.98)])[0]
    for side in (-1, 1):
        o = unit(un * side * 0.5 + tn * 0.85)
        c, n = surface_hit(HV, HT, head_at(0.95) + un * side * 0.028 + vn * 0.018 + o * 0.2, -o)
        if c is None:
            continue
        along = unit(vn * 0.6 + un * side * 0.4 - tn * 0.2)
        along = unit(along - n * (along @ n))
        across = unit(np.cross(n, along))
        dia = [along * 0.022, across * 0.012, -along * 0.018, -across * 0.012]
        lift = 0.0015
        for d in dia + [q * 0.5 for q in dia]:
            h, _ = surface_hit(HV, HT, c + d + n * 0.1, -n)
            if h is not None:
                lift = max(lift, (h - c) @ n + 0.0015)
        skin(m, [np.array([c + d + n * lift for d in dia])], lambda *_: NOSTRIL, end=c + n * lift)
    return t, u, v


EAR_BASE = np.array([0.095, 1.770, -0.930])
EAR_TIP = np.array([0.230, 1.850, -0.880])


def ear(m, level, side):
    """A pointed ear behind the horn, out, up and back, cupped open to the side and front."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.6 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.30, 0.018, 0.014), (0.10, 0.038, 0.022), (0.55, 0.030, 0.015), (0.85, 0.013, 0.007)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (0, 1) and f < 0.8:
            return EAR_IN
        return mix(TEAL, TEAL_DARK, 0.4)

    skin(m, rings, col, start="flat", end=tip)


def horns(m, level):
    """Two gold horns from the crown, swept up and back, out then in a little at the tips."""
    for side in (-1, 1):
        pts = np.array([(0.045, 1.745, -1.025), (0.065, 1.830, -0.985), (0.120, 1.965, -0.890), (0.200, 2.075, -0.790),
                        (0.225, 2.150, -0.715)]) * np.array([side, 1.0, 1.0])
        if level:
            pts = pts[[0, 1, 2, 4]]
        horn(m, pts, 0.038, 0.014, 5 if level == 0 else 4, 0.06, HORN_BASE, tip_from=0.6, mid_col=HORN,
             tip_col=GOLD_LIGHT)


def whiskers(m, level):
    """The long barbels: from the snout's sides back along the mouth, out
    past the cheeks and curling up at the ends (the front panel spreads them
    to about 0.35 m either side)."""
    for side in (-1, 1):
        ctrl = [(0.070, 1.505, -1.36), (0.150, 1.465, -1.28), (0.260, 1.420, -1.16), (0.370, 1.415, -1.04),
                (0.430, 1.470, -0.95), (0.425, 1.545, -0.91)]
        pts = np.array(ctrl) * np.array([side, 1.0, 1.0])
        if level:
            pts = pts[[0, 2, 3, 5]]
        horn(m, pts, 0.010, 0.005, 3, 0.03, WHISKER, tip_from=0.9, mid_col=WHISKER, tip_col=GOLD_LIGHT)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs stand
# square; in the painting the far fore steps back and the far hind well forward.


FORE = [
    (0.12, -0.50, 1.30, 0.045, 0.09, 0.09),   # top of the shoulder blade
    (0.165, -0.60, 1.15, 0.074, 0.17, 0.15),  # shoulder mass
    (0.175, -0.67, 0.97, 0.076, 0.095, 0.15),  # point of the shoulder
    (0.165, -0.62, 0.78, 0.068, 0.085, 0.095),  # elbow
    (0.150, -0.60, 0.43, 0.040, 0.045, 0.045),  # knee
    (0.150, -0.60, 0.15, 0.036, 0.042, 0.042),  # fetlock
    (0.150, -0.625, 0.07, 0.042, 0.048, 0.040),  # coronet
    (0.150, -0.645, 0.0, 0.048, 0.062, 0.048),   # hoof sole
]

HIND = [
    (0.11, 0.38, 1.30, 0.05, 0.12, 0.12),      # hip
    (0.180, 0.43, 1.10, 0.090, 0.22, 0.22),    # haunch
    (0.185, 0.46, 0.92, 0.090, 0.17, 0.18),    # thigh
    (0.175, 0.53, 0.74, 0.075, 0.12, 0.12),    # stifle
    (0.150, 0.665, 0.44, 0.044, 0.058, 0.075),  # hock, pointed behind
    (0.145, 0.63, 0.15, 0.036, 0.042, 0.042),   # fetlock
    (0.145, 0.615, 0.07, 0.042, 0.048, 0.040),  # coronet
    (0.145, 0.61, 0.0, 0.048, 0.060, 0.048),    # hoof sole
]
LEG_SIDES = 6
GOLD_FROM = 0.42  # the legs turn gold from about the knee and hock down


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (0, 1, 3, 4, 5, 6, 7)]
    stride, top = ((0.0, 1.0) if side < 0 else (0.20, 1.7)) if fore else ((0.0, 1.0) if side < 0 else (-0.44, 1.3))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    zc = np.mean([p[2] for p in path[-2:]])

    def col(c, i, j):
        if i >= n - 2:
            # the cleft down the front of the hoof
            return CLEFT if (abs(abs(c[0]) - abs(path[-1][0])) < 0.012 and c[2] < zc) else HOOF
        if c[1] < GOLD_FROM:
            return mix(GOLD, GOLD_LIGHT, 0.5 * smooth(0.25, 0.05, c[1]) + 0.3 * (hash3(c * 9.0) > 0.4))
        body_c = scales(c, TEAL)
        return mix(mix(TEAL_DARK, GOLD, 0.25), body_c, smooth(GOLD_FROM, GOLD_FROM + 0.12, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # the dock the tail's flame cards grow from: from inside the rump back and down
    ((0.0, 1.27, 0.58), 0.045, 0.045),
    ((0.0, 1.31, 0.68), 0.055, 0.052),
    ((0.0, 1.26, 0.80), 0.050, 0.048),
    ((0.0, 1.14, 0.92), 0.040, 0.038),
    ((0.0, 1.02, 1.00), 0.028, 0.026),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 4)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, d, math.pi / 2)) for p, (t, u, v), (_, w, d) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(FLAME_DEEP, FLAME, smooth(1.0, 1.3, c[1]))

    skin(m, rings, col, start="flat", end=(0.0, 0.95, 1.04), jitter=0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.10, -0.50])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.15, 1.60, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The horse's rig (qilin.json is `like: horse`), joints moved to these tables.
FEED = {"feed_head": 0.0}

BONES = [
    ("body", None, (0.0, 1.05, 0.0), 0.0),
    ("neck", "body", (0.0, 1.00, -0.47), 0.16),
    ("head", "neck", (0.0, 1.63, -0.97), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.175, 1.00, -0.62), 0.16),
    ("leg_fl_low", "leg_fl", (-0.150, 0.43, -0.60), 0.06),
    ("leg_fr", "body", (0.175, 1.00, -0.62), 0.16),
    ("leg_fr_low", "leg_fr", (0.150, 0.43, -0.60), 0.06),
    ("leg_hl", "body", (-0.18, 1.00, 0.46), 0.16),
    ("leg_hl_low", "leg_hl", (-0.15, 0.44, 0.665), 0.06),
    ("leg_hr", "body", (0.18, 1.00, 0.46), 0.16),
    ("leg_hr_low", "leg_hr", (0.15, 0.44, 0.665), 0.06),
    ("tail", "body", (0.0, 1.28, 0.62), 0.05),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,)),
              ("horns", "head:rigid", horns, ()), ("whiskers", "head:rigid", whiskers, ())]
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
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["whiskers"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# ------------------------------------------------------------------ flame cards
# Every flame is a sprite card (hair.py casts each base onto the rest mesh and
# puts it on the bone export.py gives the skin under it). Hair cards for the
# mane, the crown tuft, the beard and the tail; fan cards (a pointed vane) for
# the flame tongues at the brows, cheeks, shoulders, hocks and fetlocks; crest
# spikes down the back. Long under-layers are the deeper orange, the shorter
# outer ones lighter: the card shader darkens each root and warms each tip.


def kind_last(coat, kind):
    coat.cards[-1] = coat.cards[-1][:6] + (kind,)


def qilin_flames(seed=23):
    import hair
    coat = hair.Coat(sys.modules[__name__], seed=seed, sink=0.025)
    deep, mid, light, tip = (FLAME_DEEP, FLAME, FLAME_LIGHT, FLAME_TIP)
    zs = [z for z, *_ in NECK][::-1]
    crest = lambda z: float(np.interp(z, zs, [t for _, t, _, _ in NECK][::-1]))  # noqa: E731

    def put(p, d, kind, **kw):
        h = coat.hit(p, d)
        if h is None:
            return False
        if kw.pop("parts", None) and coat.last_part not in kw_parts[0]:
            return False
        ok = coat.card(*h, **kw)
        if ok and kind != "hair":
            kind_last(coat, kind)
        return ok

    kw_parts = [()]

    def only(*parts):
        kw_parts[0] = parts
        return True

    # the mane: flame locks standing up and back along the crest, two layers
    for layer, (step, ln0, cols) in enumerate(((0.030, 0.44, (deep, mid)), (0.038, 0.30, (mid, light)))):
        for z in np.arange(-0.96, -0.43, step) + layer * 0.016:
            f = (z + 0.96) / 0.53  # 0 at the poll, 1 at the withers
            ln = ln0 * (0.75 + 0.5 * math.sin(math.pi * min(1.0, f * 1.3))) * (1.0 - 0.45 * f)
            for a in np.arange(-48.0, 48.1, 16.0):
                t = math.radians(a + coat.r(-5, 5))
                o = np.array([math.sin(t), math.cos(t), 0.0])
                only("neck", "head", "body")
                put(np.array([0.0, crest(z) - 0.12, z + coat.r(-0.01, 0.01)]) + o * 1.5, -o, "hair", parts=1,
                    ln=ln, w=0.12, col=cols, lean=(o[0] * 0.5, 0.95 - 0.3 * f, 1.0), out_k=0.4, twist=0.35)
    # the crown tuft between the horns, up and back
    for x in (-0.035, 0.0, 0.035):
        for z in (-1.02, -0.985, -0.95):
            only("head", "neck")
            put(np.array([x, 2.5, z]), (0.0, -1.0, 0.0), "hair", parts=1, ln=0.17, w=0.08, col=(mid, light),
                lean=(x * 6.0, 1.0, 0.7), out_k=0.3, twist=0.4)
    # brow flames over each eye, back and up
    for side in (-1, 1):
        for z, y in ((-1.17, 1.755), (-1.13, 1.77), (-1.09, 1.78)):
            only("head")
            put(np.array([side * 0.6, y + 0.15, z]), (-side * 0.6, -0.2, 0.0), "fan", parts=1, ln=0.13, w=0.06,
                col=(mid, light), lean=(side * 0.35, 0.5, 1.0), out_k=0.25, twist=0.2)
    # cheek flames behind the jaw, sweeping back
    for side in (-1, 1):
        for z, y in ((-1.08, 1.56), (-1.04, 1.50), (-1.03, 1.62), (-0.99, 1.55), (-1.06, 1.44)):
            only("head", "neck")
            put(np.array([side * 0.6, y, z]), (-side, 0.0, 0.0), "fan", parts=1, ln=0.17, w=0.07,
                col=(deep, mid, light), lean=(side * 0.45, 0.25, 1.0), out_k=0.3, twist=0.3)
    # the beard under the chin
    for z in np.arange(-1.33, -1.17, 0.03):
        for x in (-0.035, 0.0, 0.035):
            only("head")
            put(np.array([x, 0.9, z]), (0.0, 1.0, 0.0), "hair", parts=1, ln=0.17 + 0.05 * (z < -1.24), w=0.07,
                col=(deep, mid), lean=(x * 2.0, -1.0, 0.15), out_k=0.15, twist=0.6)
    # the shoulder flames: tongues rising from the upper arm and elbow, up and back over the shoulder
    for side in (-1, 1):
        part = "fore_l" if side < 0 else "fore_r"
        for y in np.arange(0.80, 1.16, 0.06):
            for z in (-0.72, -0.66, -0.60):
                f = (y - 0.80) / 0.36
                only(part)
                put(np.array([side * 0.8, y, z + coat.r(-0.01, 0.01)]), (-side, 0.0, 0.0), "fan", parts=1,
                    ln=0.48 - 0.20 * f, w=0.12, col=(deep, mid) if f < 0.5 else (mid, light),
                    lean=(side * 0.25, 1.0, 0.55), out_k=0.35, twist=0.3)
    # fetlock and hock flames, at the back of each leg, sweeping back and up
    for name, xz, ys, ln in (("fore_l", (-0.15, -0.60), (0.15, 0.20, 0.25), 0.15),
                             ("fore_r", (0.15, -0.60), (0.15, 0.20, 0.25), 0.15),
                             ("hind_l", (-0.145, 0.63), (0.15, 0.20, 0.25), 0.15),
                             ("hind_r", (0.145, 0.63), (0.15, 0.20, 0.25), 0.15),
                             ("hind_l", (-0.15, 0.665), (0.50, 0.56, 0.62), 0.17),
                             ("hind_r", (0.15, 0.665), (0.50, 0.56, 0.62), 0.17)):
        x, z = xz
        for y in ys:
            for dx in (-0.6, 0.0, 0.6):
                d = unit(np.array([dx * np.sign(x), 0.0, -1.0]))
                only(name)
                put(np.array([x, y, z]) - d * 0.6, d, "fan", parts=1, ln=ln, w=0.06, col=(deep, mid, light),
                    lean=(np.sign(x) * 0.3 + dx * 0.2 * np.sign(x), 0.8, 1.0), out_k=0.3, twist=0.3)
    # the dorsal spines from the withers to the tail
    for z in np.arange(-0.40, 0.58, 0.055):
        only("body")
        put(np.array([0.0, 2.5, z]), (0.0, -1.0, 0.0), "crest", parts=1, ln=0.075, w=0.05, col=(mid, light),
            lean=(0.0, 0.7, 1.0), out_k=0.4, twist=0.0, sink=0.015)
    # the tail: long flowing locks back and down off the dock, longest from the top
    dock = [np.array(p) for p, _, _ in TAIL]
    for i in range(len(dock) - 1):
        for q in np.linspace(0.0, 1.0, 4, endpoint=False):
            c = dock[i] + (dock[i + 1] - dock[i]) * q
            f = (c[2] - 0.58) / 0.42
            for a in np.arange(0.0, 359.0, 30.0):
                t = math.radians(a + coat.r(-8, 8))
                o = np.array([math.sin(t), math.cos(t), 0.0])
                ln = (1.00 - 0.25 * f) * (1.0 - 0.2 * max(0.0, -o[1]))
                only("tail")
                put(c + o * 0.6, -o, "hair", parts=1, ln=ln, w=0.15, col=(deep, mid, mid, light),
                    lean=(o[0] * 0.30, -0.80 - 0.30 * f + 0.25 * o[1], 1.0), out_k=0.3, twist=0.5, sink=0.01)
    return coat.result()


FEATHERS, _SIDES = qilin_flames()


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    import hair
    print(len(FEATHERS), "cards:", hair.counts(FEATHERS))

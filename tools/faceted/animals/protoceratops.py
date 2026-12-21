"""Protoceratops, traced from refs/protoceratops_sheet.jpg (the user's four-view sheet).

Started from the triceratops (triceratops.py): the same body, neck, head,
frill and two-bone leg code, retraced. Traced from the side panel at 1.8 m
from the beak to the tail tip (the library's length), which puts the back at
0.74 m and the frill's top at 0.90 m. Widths from the top panel and the
front panel (drawn at about the side panel's scale). Stocky, with a big head
for its body, a hooked beak, a small nose horn, no brow horns, a tall frill
leaning back and edged with knobs, and a deep tail flattened side to side.

The sheet's backdrop is a radial gradient: every panel is cut with
`--bg sat` (saturation alone), which the other cuts could not do.

The game's protoceratops is `like` triceratops_juvenile, which is `like`
triceratops, so it takes the triceratops rig: a neck, a rigid `frill` bone
on the head, two tail bones and two-bone legs.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "protoceratops"
TITLE = "Protoceratops"
GAME_CREATURE = "protoceratops"
HEAD_FOCUS = (0.0, 0.62, -0.62)  # after SCALE
REFS = {
    "side": dict(image="refs/protoceratops_sheet.jpg", crop=(960, 110, 1890, 585), nose_px=31, rump_px=911,
                 ground_px=461, nose_z=-0.855, length=1.8, bg="sat"),
    "top": dict(image="refs/protoceratops_sheet.jpg", crop=(120, 700, 1000, 990), nose_px=34, rump_px=847,
                mid_px=153, nose_z=-0.855, length=1.8, bg="sat"),
}
SCALE = 1.0
ORGANIC = 1.0


# The sheet paints it a warm tan; the user asked for it slightly more pink.
HIDE = rgb(188, 124, 100)      # flanks
HIDE_TOP = rgb(160, 102, 88)   # the darker back
BELLY = rgb(208, 174, 154)     # the pale underside
FRILL = rgb(212, 152, 124)     # light in the middle of the frill
FRILL_IN = rgb(184, 120, 98)   # behind the skull, the body's colour
FRILL_EDGE = rgb(174, 106, 92) # a deeper rose toward the edge
FRILL_RIM = rgb(146, 86, 78)
SPIKE = rgb(222, 186, 162)     # the knobs along the frill's edge
FACE = rgb(192, 130, 104)
JAW = rgb(178, 122, 100)
HORN = rgb(222, 194, 170)
HORN_BASE = rgb(196, 148, 122)
BEAK = rgb(160, 134, 120)
BEAK_TIP = rgb(96, 80, 72)
MOUTH = rgb(88, 54, 48)
CLAW = rgb(216, 190, 168)
LEG = rgb(168, 110, 92)
LID = rgb(98, 58, 50)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, MOUTH, BEAK_TIP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top and front views
    (-0.42, 0.56, 0.34, 0.15, 0.50),  # chest front, inside the neck
    (-0.34, 0.63, 0.29, 0.20, 0.45),
    (-0.24, 0.69, 0.27, 0.215, 0.45),  # over the shoulders
    (-0.12, 0.735, 0.255, 0.225, 0.50),
    (0.00, 0.74, 0.25, 0.228, 0.55),
    (0.10, 0.73, 0.26, 0.235, 0.58),
    (0.20, 0.71, 0.28, 0.24, 0.58),    # the haunch
    (0.29, 0.675, 0.31, 0.215, 0.55),
    (0.37, 0.635, 0.33, 0.16, 0.50),
    (0.44, 0.60, 0.345, 0.115, 0.55),  # into the tail
]
FAR_BODY = (0, 2, 4, 6, 8, 9)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
           (0.92 * w, top - 0.70 * d), (keel * w, top - 0.91 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, HIDE, smooth(0.30, 0.42, y))
    col = mix(col, HIDE_TOP, smooth(0.62, 0.73, y))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.46, -0.45), end=(0, 0.47, 0.47), jitter=0.005 if level == 0 else 0.004,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip; deep and flattened side to side
    (0.40, 0.62, 0.345, 0.13),
    (0.50, 0.57, 0.36, 0.090),
    (0.60, 0.51, 0.345, 0.068),
    (0.70, 0.455, 0.34, 0.050),
    (0.80, 0.425, 0.35, 0.036),
    (0.88, 0.418, 0.372, 0.022),
]
TAIL_TIP = (0.0, 0.402, 0.95)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 5)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.75 * w, top - 0.15 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.88 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.004 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: under the frill, from inside the chest into the back of the head
    (-0.34, 0.62, 0.30, 0.170),
    (-0.40, 0.61, 0.305, 0.155),
    (-0.46, 0.595, 0.330, 0.140),
    (-0.52, 0.585, 0.37, 0.125),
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
    skin(m, rings, lambda c, *_: mix(BELLY, HIDE, smooth(0.38, 0.48, c[1])), start="flat", end=(0, 0.50, -0.56),
         jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.53, -0.50])
HEAD_NOSE = np.array([0.0, 0.45, -0.83])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.86 * a), (brow * w, 0.62 * a), (w, 0.15 * a), (0.99 * w, -0.30 * b),
           (jaw * w, -0.64 * b), (0.72 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. Heights from the side panel's profile
    # (a flat forehead sloping to the nose horn, a deep lower jaw), widths from the front panel
    (0.00, (0.130, 0.110, 0.160, 0.92, 0.95)),
    (0.15, (0.150, 0.112, 0.170, 0.94, 1.04)),  # the cheeks under the frill's corners, widest
    (0.30, (0.145, 0.128, 0.172, 0.94, 1.06)),
    (0.48, (0.122, 0.128, 0.168, 0.92, 1.02)),  # the eyes
    (0.62, (0.105, 0.122, 0.160, 0.90, 0.95)),
    (0.76, (0.088, 0.105, 0.140, 0.90, 0.80)),
    (0.88, (0.072, 0.085, 0.105, 0.88, 0.70)),  # the nostrils, under the nose horn
    (0.93, (0.050, 0.050, 0.064, 0.86, 0.55)),  # inside the beak
]
FAR_HEAD = (0, 2, 3, 5, 6, 7)


EYE_S = 0.48


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if i >= len(rows) - 1:
            return mix(BEAK, BEAK_TIP, 0.35)
        if s >= 0.84 and p == 3:
            return mix(FACE, MOUTH, 0.55)  # the nostril
        if s >= 0.84 and p >= 4:
            return mix(JAW, MOUTH, 0.6) if p == 5 else JAW
        if p == 5 and s >= 0.55:
            return mix(JAW, MOUTH, 0.6)  # the mouth line back toward the cheek
        if p >= 5:
            return JAW
        return mix(FACE, HIDE_TOP, 0.4 * smooth(0.3, 0.0, s)) if p <= 1 else FACE

    skin(m, rings, col, start=head_at(-0.05) + np.array([0, 0.02, 0.0]),
         end=np.array([0.0, 0.448, -0.818]),  # inside the beak
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under the frill's base, looking out and a little forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[0.48][1]
    n_lid = 6
    for side in (-1, 1):
        look = unit(u * side * 0.75 - t * 0.45 + v * 0.05)  # forward enough to show head-on, as the front panel has them
        c0 = head_at(EYE_S) + v * (0.60 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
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
            ring.append((x * 0.024, y * 0.016 - 0.0025 * max(0.0, x)))
        # A deep socket: a rim levelled proud of the face round a
        # wider almond, higher over the eye as a brow, then a wall down to
        # the eye, which sits below the face.
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.004, sink=0.0015, depth=0.0)
        level_ = float((ball - c) @ o)  # the rim's height over c
        rim = np.array([r + o * (0.005 * max(0.0, float((r - c) @ vv)) / 0.016) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.010) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.35) if i == 0 else LID)
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.007))
    return t, u, v


# ------------------------------------------------------------------ horn, beak, cheeks


def blade(m, pts, sizes, sides, tip_len, col, tip_col):
    """A tapered tube (sizes: front-to-back and side half-widths per point),
    closed in a point; darker at the base, pale at the tip."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        rings.append(place(p, u, v, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(col, tip_col, smooth(0.0, n - 1.0, i)), start=pts[0] - fr[0][0] * 0.012,
         end=pts[-1] + fr[-1][0] * tip_len)


NOSE_HORN = [  # a low, squat knob on the snout, sunk into it, leaning a little forward
    ((0.0, 0.546, -0.766), 0.040),
    ((0.0, 0.566, -0.777), 0.031),
    ((0.0, 0.581, -0.787), 0.016),
]


def nose_horn(m, level):
    blade(m, [np.array(p) for p, _ in NOSE_HORN], [(w, w * 0.8) for _, w in NOSE_HORN], 6 if level == 0 else 4,
          0.008, HORN_BASE, HORN)


def beak_ring(w, h):
    """Half of a beak's section, top to keel: a rounded top, the sides
    falling to a sharp edge underneath."""
    return [(0.0, h), (0.62 * w, 0.82 * h), (w, 0.15 * h), (0.55 * w, -0.65 * h), (0.0, -h)]


def beak(m, level):
    """The upper beak, a parrot's hook from the snout's front, and the lower
    beak under it, greyish horn as painted."""
    # the path runs inside the beak: a ring turned down stands its depth
    # ahead of the path, so the hook's front is the path plus its depth
    path = [np.array(p) for p in ((0.0, 0.478, -0.770), (0.0, 0.468, -0.808), (0.0, 0.432, -0.824),
                                  (0.0, 0.390, -0.828))]
    sizes = [(0.058, 0.048), (0.052, 0.042), (0.040, 0.032), (0.022, 0.018)]
    if level:
        path, sizes = [path[i] for i in (0, 2, 3)], [sizes[i] for i in (0, 2, 3)]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: mix(BEAK, BEAK_TIP, 0.5 * smooth(n - 2.0, n - 0.5, i)), start="flat",
         end=np.array([0.0, 0.364, -0.836]))
    # the lower beak: a wedge under the hook, its point inside the upper one
    path = [np.array(p) for p in ((0.0, 0.392, -0.715), (0.0, 0.388, -0.770), (0.0, 0.392, -0.805))]
    sizes = [(0.058, 0.034), (0.044, 0.028), (0.022, 0.016)]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    skin(m, rings, lambda *_: mix(BEAK, JAW, 0.25), start="flat", end=np.array([0.0, 0.398, -0.818]))


def jugal(m, level, side):
    """The cheek point under the frill's corner, out to the side and down (the front panel)."""
    pts = [(0.115 * side, 0.495, -0.565), (0.150 * side, 0.478, -0.556), (0.182 * side, 0.458, -0.546)]
    blade(m, pts, [(0.030, 0.026), (0.020, 0.018), (0.008, 0.008)], 4, 0.012, FACE, mix(FACE, HORN, 0.5))


# ------------------------------------------------------------------ frill

FRILL_C = np.array([0.0, 0.66, 0.0])  # the rim's centre (y); z comes from frill_z
FRILL_RX, FRILL_RY = 0.27, 0.24
FRILL_SPAN = math.radians(125)        # from the top round to the lower corners, as the front panel has it
FRILL_N = unit(np.array([0.0, 0.60, -0.80]))  # the plate's front face: it leans well back
# The user asked for the shield leaning further back than the sheet: the whole
# plate, as traced, turned back about its base over the crown.
FRILL_LEAN = math.radians(12)
FRILL_PIVOT = np.array([0.0, 0.60, -0.62])


def lean(p, a=FRILL_LEAN):
    d = np.asarray(p, float) - FRILL_PIVOT
    ca, sa = math.cos(a), math.sin(a)
    return FRILL_PIVOT + np.array([d[0], d[1] * ca - d[2] * sa, d[1] * sa + d[2] * ca])


def frill_z(phi):
    """The plate leans back and its sides sweep back further (the side panel:
    the top at z -0.42, the sides' rear edge at -0.30, the lower corners
    forward again at -0.44)."""
    s2 = math.sin(phi) ** 2
    return -0.42 + 0.12 * s2 - 0.17 * max(0.0, -math.cos(phi))


def frill(m, level):
    """A curved plate behind the skull: lens sections from inside the head out
    to the rim, carried round the rim from one lower corner to the other, with
    a knob on every other section."""
    n = 21 if level == 0 else 11
    spikes = level == 0
    nf = FRILL_N
    rings = []
    for q in range(n):
        phi = -FRILL_SPAN + 2 * FRILL_SPAN * q / (n - 1)
        out = np.array([math.sin(phi), math.cos(phi), 0.0])
        rim = np.array([FRILL_RX * math.sin(phi), FRILL_C[1] + FRILL_RY * math.cos(phi), frill_z(phi)])
        # a knob on every other section, in a band outside the rim, so the
        # plate itself stays smooth
        tip = rim + out * (0.035 if spikes and q % 2 == 1 else 0.004)
        inner = np.array([0.30 * FRILL_RX * math.sin(phi), 0.548 + 0.30 * FRILL_RY * math.cos(phi), -0.625])
        # uneven rows, mirrored about the top, so the plate breaks into
        # irregular facets (kit.skin's organic pass assumes rings that cross
        # the midline, and these run round the rim)
        h = math.sin(abs(q - (n - 1) / 2) * 2.39 + 0.7)
        f1, f2 = 0.35 + 0.08 * h, 0.70 - 0.07 * math.sin(abs(q - (n - 1) / 2) * 1.71 + 2.1)
        m1, m2 = inner * (1 - f1) + rim * f1, inner * (1 - f2) + rim * f2
        if level == 0:
            ring = [inner, m1 - nf * 0.018, rim - nf * 0.008, tip, rim + nf * 0.008, m2 + nf * 0.014]
        else:
            ring = [inner, m2 - nf * 0.014, tip, m2 + nf * 0.014]
        rings.append(np.array([lean(p) for p in ring]))

    def col(c, i, j):
        c = lean(c, -FRILL_LEAN)
        r = (c[0] / FRILL_RX) ** 2 + ((c[1] - FRILL_C[1]) / FRILL_RY) ** 2
        if r > 1.08:  # the knobs beyond the rim
            return SPIKE
        base = mix(FRILL_IN, FRILL, smooth(0.15, 0.40, r))
        base = mix(base, FRILL_EDGE, smooth(0.55, 0.80, r))
        return mix(base, FRILL_RIM, smooth(0.90, 1.02, r))

    skin(m, rings, col, start="flat", end="flat")


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs, as
# painted; the far ones step forward (leg()).


FORE = [
    (0.12, -0.22, 0.50, 0.055, 0.075, 0.075),  # inside the shoulder
    (0.165, -0.22, 0.42, 0.068, 0.095, 0.085),  # shoulder mass
    (0.19, -0.20, 0.31, 0.066, 0.085, 0.075),  # upper arm
    (0.195, -0.19, 0.22, 0.056, 0.062, 0.060),  # elbow
    (0.195, -0.21, 0.08, 0.050, 0.050, 0.045),  # wrist
    (0.195, -0.23, 0.022, 0.068, 0.085, 0.050),  # foot
    (0.195, -0.235, 0.0, 0.072, 0.090, 0.050),  # sole
]
FAR_FORE = (0, 1, 3, 4, 5, 6)


HIND = [
    (0.12, 0.20, 0.53, 0.065, 0.095, 0.095),  # inside the hip
    (0.165, 0.21, 0.44, 0.078, 0.125, 0.090),  # haunch
    (0.19, 0.23, 0.31, 0.072, 0.105, 0.070),  # thigh, the knee in front
    (0.19, 0.26, 0.20, 0.060, 0.070, 0.070),  # shin
    (0.19, 0.31, 0.10, 0.050, 0.050, 0.045),  # ankle
    (0.19, 0.29, 0.022, 0.064, 0.085, 0.050),  # foot
    (0.19, 0.285, 0.0, 0.068, 0.090, 0.050),  # sole
]
FAR_HIND = (0, 1, 2, 3, 5, 6)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs stand ahead, as painted
    stride, top = ((0.0, 0.5) if side < 0 else (-0.17, 0.5)) if fore else ((0.0, 0.5) if side < 0 else (-0.24, 0.5))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:  # the sole flat on the ground
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:  # the toes, pale claws painted at the front
            return CLAW if c[2] < path[-1][2] - 0.055 else mix(LEG, CLAW, 0.30)
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 0.42), c[2]])), smooth(0.25, 0.45, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (frill and horn) about the base of the neck, the neck by a
    share that grows toward the head."""
    pivot = np.array([0.0, 0.50, -0.30])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.34, -0.52, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck 1.3 rad and the head 0.55 more. The
# neck joint sits low in the chest, so the beak comes down ahead of the fore
# feet.
FEED = {"feed_head": -0.20, "feed_crouch": 0.05}

BONES = [
    ("body", None, (0.0, 0.50, 0.02), 0.0),
    ("neck", "body", (0.0, 0.46, -0.30), 0.10),
    ("head", "neck", (0.0, 0.53, -0.49), 0.035),
    ("frill", "head", (0.0, 0.62, -0.50), 0.01),
    ("tail_1", "body", (0.0, 0.50, 0.44), 0.07),
    ("tail_2", "tail_1", (0.0, 0.40, 0.68), 0.07),
    ("leg_fl", "body", (-0.17, 0.48, -0.22), 0.07),
    ("leg_fl_low", "leg_fl", (-0.195, 0.22, -0.19), 0.035),
    ("leg_fr", "body", (0.17, 0.48, -0.22), 0.07),
    ("leg_fr_low", "leg_fr", (0.195, 0.22, -0.19), 0.035),
    ("leg_hl", "body", (-0.17, 0.50, 0.21), 0.07),
    ("leg_hl_low", "leg_hl", (-0.19, 0.22, 0.26), 0.035),
    ("leg_hr", "body", (0.17, 0.50, 0.21), 0.07),
    ("leg_hr_low", "leg_hr", (0.19, 0.22, 0.26), 0.035),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck", neck, ()), ("head", "head", head, ()),
             ("nose", "head:rigid", nose_horn, ()), ("beak", "head:rigid", beak, ()),
             ("jugal_l", "head:rigid", jugal, (-1,)), ("jugal_r", "head:rigid", jugal, (1,)),
             ("frill", "frill:rigid", frill, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["frill"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

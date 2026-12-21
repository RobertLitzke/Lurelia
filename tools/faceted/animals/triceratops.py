"""Triceratops, traced from refs/triceratops_sheet.jpg (the user's four-view sheet).

Started from the bison (bison.py): the same body, neck, head and leg tables
and two-bone legs. Traced from the side panel at 8.0 m from the beak to the
tail tip, which puts the back at 3.5 m. Widths from the top panel and the
front panel (both at about the side panel's scale). A heavy four-legged body
with a deep tail, a long head ending in a hooked beak, a short nose horn,
two long brow horns sweeping forward and up, and a great frill behind the
skull edged with points.

The game's rig (library/creatures/triceratops.json) has a neck, a rigid
`frill` bone on the head, two tail bones and two-bone legs.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "triceratops"
TITLE = "Triceratops"
GAME_CREATURE = "triceratops"
HEAD_FOCUS = (0.0, 2.9, -3.0)  # after SCALE
REFS = {
    "side": dict(image="refs/triceratops_sheet.jpg", crop=(1390, 150, 2620, 780), nose_px=80, rump_px=1196,
                 ground_px=615, nose_z=-3.80, length=8.0, floor_cut=600),
    "top": dict(image="refs/triceratops_sheet.jpg", crop=(170, 950, 1360, 1320), nose_px=35, rump_px=1165,
                mid_px=205, nose_z=-3.80, length=8.0, bg="rows"),
}
SCALE = 1.0
ORGANIC = 1.0


# The sheet paints it all tan; the user asked for some green on the body and red
# on the frill.
HIDE = rgb(150, 146, 98)       # olive flanks
HIDE_TOP = rgb(112, 124, 76)   # the darker green back
HIDE_DARK = rgb(108, 102, 70)  # creases, under the tail
BELLY = rgb(206, 190, 148)     # the pale underside
FRILL = rgb(190, 136, 90)      # tan in the middle of the frill
FRILL_IN = rgb(150, 138, 94)   # behind the skull, the body's olive
FRILL_RED = rgb(172, 82, 58)   # the red band toward the edge
FRILL_RIM = rgb(138, 50, 36)
SPIKE = rgb(226, 206, 168)     # the points along the frill's edge
FACE = rgb(162, 150, 104)
JAW = rgb(150, 136, 94)
HORN = rgb(230, 216, 186)
HORN_BASE = rgb(190, 170, 132)
BEAK = rgb(178, 170, 150)
BEAK_TIP = rgb(96, 88, 76)
MOUTH = rgb(72, 50, 36)
CLAW = rgb(222, 204, 172)
LEG = rgb(128, 122, 84)
LID = rgb(86, 58, 38)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, MOUTH, BEAK_TIP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top view
    (-1.75, 2.95, 1.45, 0.55, 0.50),  # chest front, inside the neck
    (-1.45, 3.15, 1.25, 0.72, 0.45),
    (-1.10, 3.22, 1.15, 0.86, 0.45),  # over the shoulders
    (-0.70, 3.36, 1.10, 0.96, 0.50),
    (-0.30, 3.46, 1.08, 1.00, 0.55),
    (0.10, 3.52, 1.08, 1.02, 0.58),
    (0.50, 3.50, 1.12, 1.02, 0.58),
    (0.90, 3.45, 1.22, 0.98, 0.55),   # the haunch
    (1.30, 3.28, 1.35, 0.85, 0.50),
    (1.65, 3.08, 1.46, 0.66, 0.50),
    (1.95, 2.88, 1.52, 0.48, 0.55),   # into the tail
]
FAR_BODY = (0, 2, 4, 6, 8, 10)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
           (0.92 * w, top - 0.70 * d), (keel * w, top - 0.91 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, HIDE, smooth(1.35, 1.85, y))
    col = mix(col, HIDE_TOP, smooth(2.9, 3.4, y))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 2.2, -1.85), end=(0, 2.25, 2.05), jitter=0.02 if level == 0 else 0.015,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip
    (1.80, 2.95, 1.55, 0.50),
    (2.20, 2.60, 1.46, 0.38),
    (2.60, 2.20, 1.32, 0.28),
    (3.00, 1.82, 1.22, 0.19),
    (3.40, 1.62, 1.19, 0.13),
    (3.80, 1.50, 1.24, 0.08),
]
TAIL_TIP = (0.0, 1.38, 4.18)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 5)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.75 * w, top - 0.15 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.88 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.015 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: under the frill, from inside the chest into the back of the head
    (-1.55, 3.05, 1.40, 0.58),
    (-1.80, 3.00, 1.58, 0.56),
    (-2.05, 2.95, 1.68, 0.50),
    (-2.28, 2.88, 1.80, 0.42),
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
    skin(m, rings, lambda c, *_: mix(BELLY, HIDE, smooth(1.8, 2.3, c[1])), start="flat", end=(0, 2.4, -2.40),
         jitter=0.015 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.55, -2.20])
HEAD_NOSE = np.array([0.0, 2.05, -3.78])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.86 * a), (brow * w, 0.62 * a), (w, 0.15 * a), (0.99 * w, -0.30 * b),
           (jaw * w, -0.64 * b), (0.72 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. From the side panel's profile
    # (the face slopes down from the brow to the nose horn) and the front panel's widths
    (0.00, (0.46, 0.50, 0.72, 0.92, 0.95)),
    (0.14, (0.54, 0.57, 0.72, 0.94, 1.02)),
    (0.30, (0.56, 0.57, 0.68, 0.94, 1.14)),  # the eyes; the cheeks flare below them, widest
    (0.50, (0.46, 0.50, 0.62, 0.92, 1.08)),
    (0.70, (0.32, 0.40, 0.52, 0.92, 0.90)),
    (0.85, (0.27, 0.37, 0.40, 0.90, 0.72)),  # the nostrils, under the nose horn; the beak a V below
    (0.95, (0.14, 0.18, 0.18, 0.86, 0.55)),  # inside the beak
]
FAR_HEAD = (0, 2, 3, 4, 5, 6)


EYE_S = 0.35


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
        if s >= 0.80 and p == 3:
            return mix(FACE, MOUTH, 0.55)  # the nostril
        if s >= 0.80 and p >= 4:
            return mix(JAW, MOUTH, 0.6) if p == 5 else JAW
        if p == 5 and s >= 0.62:
            return mix(JAW, MOUTH, 0.6)  # the mouth line back toward the cheek
        if p >= 5:
            return JAW
        return mix(FACE, HIDE_TOP, 0.4 * smooth(0.3, 0.0, s)) if p <= 1 else FACE

    skin(m, rings, col, start=head_at(-0.05) + np.array([0, 0.1, 0.0]),
         end=np.array([0.0, 1.98, -3.74]),  # inside the beak jitter=0.012 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under the brow horn, looking out and a little forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[0.30]
    a = 0.57
    n_lid = 6
    for side in (-1, 1):
        look = unit(u * side * 0.70 - t * 0.50 + v * 0.05)  # forward enough to show head-on, as the front panel has them
        c0 = head_at(EYE_S) + v * (0.55 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 2.0, -u * side)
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
            ring.append((x * 0.12, y * 0.075 - 0.012 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.008, sink=0.006, depth=0.012)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.006)
    return t, u, v


# ------------------------------------------------------------------ horns


def blade(m, pts, sizes, sides, tip_len, col, tip_col):
    """A tapered tube (sizes: front-to-back and side half-widths per point),
    closed in a point; darker at the base, pale at the tip."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        rings.append(place(p, u, v, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(col, tip_col, smooth(0.0, n - 1.0, i)), start=pts[0] - fr[0][0] * 0.05,
         end=pts[-1] + fr[-1][0] * tip_len)


BROW_HORN = [  # from above the eye, broad at the base (the front panel), up and out, then forward
    ((0.33, 2.88, -2.64), 0.19),
    ((0.44, 3.16, -2.93), 0.16),
    ((0.57, 3.40, -3.27), 0.125),
    ((0.70, 3.59, -3.62), 0.09),
    ((0.81, 3.74, -3.92), 0.06),
    ((0.91, 3.84, -4.10), 0.03),
]


def brow_horn(m, level, side):
    rows = BROW_HORN if level == 0 else [BROW_HORN[i] for i in (0, 2, 4, 5)]
    s = np.array([side, 1.0, 1.0])
    blade(m, [s * np.array(p) for p, _ in rows], [(w, w * 0.9) for _, w in rows], 6 if level == 0 else 4, 0.08,
          HORN_BASE, HORN)


NOSE_HORN = [  # a stout cone on top of the snout, rising and leaning a little forward
    ((0.0, 2.36, -3.54), 0.14),
    ((0.0, 2.52, -3.60), 0.12),
    ((0.0, 2.66, -3.67), 0.08),
    ((0.0, 2.78, -3.73), 0.04),
]


def nose_horn(m, level):
    rows = NOSE_HORN if level == 0 else [NOSE_HORN[i] for i in (0, 2, 3)]
    blade(m, [np.array(p) for p, _ in rows], [(w, w * 0.75) for _, w in rows], 6 if level == 0 else 4,
          0.07, HORN_BASE, HORN)


def beak_ring(w, h):
    """Half of a beak's section, top to keel: a rounded top, the sides
    falling to a sharp edge underneath."""
    return [(0.0, h), (0.62 * w, 0.82 * h), (w, 0.15 * h), (0.55 * w, -0.65 * h), (0.0, -h)]


def beak(m, level):
    """The upper beak, a parrot's hook from the snout's front, and the lower
    beak under it, pale grey horn as painted."""
    path = [np.array(p) for p in ((0.0, 2.14, -3.40), (0.0, 2.12, -3.66), (0.0, 2.00, -3.83), (0.0, 1.84, -3.85))]
    sizes = [(0.24, 0.21), (0.22, 0.20), (0.16, 0.15), (0.09, 0.09)]
    if level:
        path, sizes = [path[i] for i in (0, 2, 3)], [sizes[i] for i in (0, 2, 3)]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: mix(BEAK, BEAK_TIP, 0.5 * smooth(n - 2.0, n - 0.5, i)), start="flat",
         end=np.array([0.0, 1.70, -3.74]))
    # the lower beak: a wedge under the hook, its point inside the upper one
    path = [np.array(p) for p in ((0.0, 1.86, -3.20), (0.0, 1.82, -3.45), (0.0, 1.82, -3.62))]
    sizes = [(0.22, 0.14), (0.17, 0.12), (0.09, 0.07)]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    skin(m, rings, lambda *_: mix(BEAK, JAW, 0.25), start="flat", end=np.array([0.0, 1.86, -3.68]))


def jugal(m, level, side):
    """The cheek point under the eye, out to the side and down (the front panel)."""
    pts = [(0.44 * side, 2.44, -2.46), (0.64 * side, 2.38, -2.41), (0.82 * side, 2.28, -2.35)]
    blade(m, pts, [(0.13, 0.11), (0.09, 0.08), (0.04, 0.04)], 4, 0.06, FACE, mix(FACE, HORN, 0.5))


# ------------------------------------------------------------------ frill

FRILL_C = np.array([0.0, 2.85, 0.0])  # the rim's centre (y); z comes from frill_z
FRILL_RX, FRILL_RY = 1.36, 1.45
FRILL_SPAN = math.radians(118)        # from the top round to the lower corners, as the front panel has it


def frill_z(phi):
    """The plate leans back and its sides sweep back further (the side panel)."""
    s2 = math.sin(phi) ** 2
    return -1.85 + 0.62 * s2 - 0.30 * max(0.0, -math.cos(phi))


def frill(m, level):
    """A curved plate behind the skull: lens sections from inside the head out
    to the rim, carried round the rim from one lower corner to the other, with
    a point on every other section."""
    n = 25 if level == 0 else 11
    spikes = level == 0
    nf = unit(np.array([0.0, 0.30, -1.0]))  # the plate's front face
    rings = []
    for q in range(n):
        phi = -FRILL_SPAN + 2 * FRILL_SPAN * q / (n - 1)
        out = np.array([math.sin(phi), math.cos(phi), 0.0])
        rim = np.array([FRILL_RX * math.sin(phi), FRILL_C[1] + FRILL_RY * math.cos(phi), frill_z(phi)])
        # a point on every other section, in a band outside the rim, so the
        # plate itself stays smooth
        tip = rim + out * (0.22 if spikes and q % 2 == 1 else 0.02)
        inner = np.array([0.30 * FRILL_RX * math.sin(phi), 2.75 + 0.30 * FRILL_RY * math.cos(phi), -2.20])
        # uneven rows, mirrored about the top, so the plate breaks into
        # irregular facets (kit.skin's organic pass assumes rings that cross
        # the midline, and these run round the rim)
        h = math.sin(abs(q - (n - 1) / 2) * 2.39 + 0.7)
        f1, f2 = 0.35 + 0.08 * h, 0.70 - 0.07 * math.sin(abs(q - (n - 1) / 2) * 1.71 + 2.1)
        m1, m2 = inner * (1 - f1) + rim * f1, inner * (1 - f2) + rim * f2
        if level == 0:
            rings.append(np.array([inner, m1 - nf * 0.09, rim - nf * 0.04, tip, rim + nf * 0.04, m2 + nf * 0.07]))
        else:
            rings.append(np.array([inner, m2 - nf * 0.07, tip, m2 + nf * 0.07]))

    def col(c, i, j):
        r = (c[0] / FRILL_RX) ** 2 + ((c[1] - FRILL_C[1]) / FRILL_RY) ** 2
        if r > 1.06:  # the points beyond the rim
            return SPIKE
        base = mix(FRILL_IN, FRILL, smooth(0.15, 0.40, r))
        base = mix(base, FRILL_RED, smooth(0.50, 0.72, r))
        return mix(base, FRILL_RIM, smooth(0.88, 1.0, r))

    skin(m, rings, col, start="flat", end="flat")


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs, as
# painted; the far ones step forward (leg()).


FORE = [
    (0.66, -1.05, 2.70, 0.24, 0.36, 0.36),  # inside the shoulder
    (0.86, -1.05, 1.95, 0.30, 0.46, 0.42),  # shoulder mass
    (0.94, -0.95, 1.32, 0.28, 0.38, 0.34),  # upper arm
    (0.97, -0.85, 0.95, 0.24, 0.31, 0.30),  # elbow
    (0.98, -0.80, 0.25, 0.22, 0.27, 0.25),  # wrist
    (0.98, -0.84, 0.08, 0.27, 0.44, 0.26),  # foot
    (0.98, -0.86, 0.0, 0.28, 0.47, 0.26),   # sole
]
FAR_FORE = (0, 1, 3, 4, 5, 6)


HIND = [
    (0.62, 1.10, 2.80, 0.26, 0.46, 0.46),  # inside the hip
    (0.82, 1.15, 2.12, 0.34, 0.68, 0.60),  # haunch
    (0.88, 1.25, 1.50, 0.32, 0.58, 0.45),  # thigh, the knee in front
    (0.92, 1.45, 1.00, 0.26, 0.36, 0.36),  # shin
    (0.92, 1.55, 0.60, 0.24, 0.32, 0.30),  # ankle
    (0.92, 1.45, 0.08, 0.28, 0.48, 0.28),  # foot
    (0.92, 1.43, 0.0, 0.29, 0.50, 0.28),   # sole
]
FAR_HIND = (0, 1, 2, 3, 5, 6)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs stand ahead, as painted
    stride, top = ((0.0, 2.0) if side < 0 else (-0.80, 2.4)) if fore else ((0.0, 2.0) if side < 0 else (-0.85, 2.4))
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
            return CLAW if c[2] < path[-1][2] - 0.25 else mix(LEG, CLAW, 0.35)
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 1.6), c[2]])), smooth(1.0, 2.0, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.08, end="flat", jitter=0.012 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (frill and horns) about the base of the neck, the neck by a
    share that grows toward the head."""
    pivot = np.array([0.0, 2.4, -1.5])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-1.6, -2.2, p[2])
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
# feet; feed_head lifts the head back a little so the beak, not the horns,
# meets the ground.
FEED = {"feed_head": -0.92, "feed_crouch": 0.05}  # -0.20 put the beak 0.6 m underground (found 2026-12-17); -0.92 rests it on the grass

BONES = [
    ("body", None, (0.0, 2.30, 0.10), 0.0),
    ("neck", "body", (0.0, 2.10, -1.30), 0.45),
    ("head", "neck", (0.0, 2.45, -2.15), 0.15),
    ("frill", "head", (0.0, 2.75, -2.15), 0.05),
    ("tail_1", "body", (0.0, 2.35, 1.95), 0.30),
    ("tail_2", "tail_1", (0.0, 1.55, 3.05), 0.30),
    ("leg_fl", "body", (-0.80, 2.20, -1.00), 0.30),
    ("leg_fl_low", "leg_fl", (-0.97, 0.95, -0.85), 0.15),
    ("leg_fr", "body", (0.80, 2.20, -1.00), 0.30),
    ("leg_fr_low", "leg_fr", (0.97, 0.95, -0.85), 0.15),
    ("leg_hl", "body", (-0.80, 2.30, 1.15), 0.30),
    ("leg_hl_low", "leg_hl", (-0.92, 1.00, 1.45), 0.15),
    ("leg_hr", "body", (0.80, 2.30, 1.15), 0.30),
    ("leg_hr_low", "leg_hr", (0.92, 1.00, 1.45), 0.15),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck", neck, ()), ("head", "head", head, ()),
             ("brow_l", "head:rigid", brow_horn, (-1,)), ("brow_r", "head:rigid", brow_horn, (1,)),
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

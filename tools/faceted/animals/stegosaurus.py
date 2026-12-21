"""Stegosaurus, traced from refs/stegosaurus_sheet.jpg (the user's four-view sheet).

Started from the triceratops (triceratops.py) and the protoceratops (its
eye socket): the same body, neck, head and two-bone leg code, retraced.
Traced from the side panel at 8.5 m from the snout to the tail tip (the
library's length), which puts the back at 3.4 m over the hips and the
tallest plate at 4.45 m. Widths from the top and front panels. A back
arched high over the hips, short fore legs under long hind legs, a small
low head on a long neck, two staggered rows of plates and four spikes near
the tail's tip.

The user's budget: under the voxel stegosaurus's 2,248 triangles.

The sheet's backdrop is the protoceratops sheet's radial gradient: every
panel is cut with `--bg sat`. The plates are thin lenses (a rim and a
point each side), so each is 14 triangles near.

The game's rig (library/creatures/stegosaurus.json) has a `hips` bone the
body skin blends into and the tail hangs from, a neck, two tail bones and
two-bone legs.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "stegosaurus"
TITLE = "Stegosaurus"
GAME_CREATURE = "stegosaurus"
HEAD_FOCUS = (0.0, 2.2, -3.4)  # after SCALE
REFS = {
    "side": dict(image="refs/stegosaurus_sheet.jpg", crop=(960, 60, 1900, 585), nose_px=25, rump_px=913,
                 ground_px=508, nose_z=-4.0, length=8.5, bg="sat"),
    "top": dict(image="refs/stegosaurus_sheet.jpg", crop=(130, 720, 1000, 985), nose_px=28, rump_px=837,
                mid_px=132, nose_z=-4.0, length=8.5, bg="sat"),
}
SCALE = 1.0
ORGANIC = 1.0


# From the sheet: a warm tan hide, darker along the back, a pale underside,
# rust plates and cream spikes.
HIDE = rgb(166, 114, 78)
HIDE_TOP = rgb(136, 90, 64)    # the back between the plates
BELLY = rgb(204, 180, 140)     # the pale underside
FACE = rgb(162, 110, 76)
JAW = rgb(186, 150, 112)
BEAK = rgb(150, 122, 96)
BEAK_TIP = rgb(90, 74, 60)
MOUTH = rgb(80, 52, 40)
PLATE = rgb(146, 76, 48)       # rust
PLATE_LIGHT = rgb(178, 108, 66)
PLATE_BASE = rgb(112, 70, 50)  # where a plate leaves the back
SPIKE = rgb(228, 214, 184)
SPIKE_BASE = rgb(186, 160, 124)
CLAW = rgb(214, 196, 168)
LEG = rgb(146, 100, 72)
LID = rgb(88, 56, 40)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, MOUTH, BEAK_TIP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns (the back under the plates), widths from the top and front views
    (-2.05, 2.75, 1.45, 0.55, 0.50),  # chest front, inside the neck
    (-1.75, 2.92, 1.28, 0.75, 0.45),
    (-1.40, 3.07, 1.18, 0.88, 0.45),  # over the shoulders
    (-1.00, 3.25, 1.10, 0.95, 0.50),
    (-0.55, 3.38, 1.06, 0.99, 0.55),
    (-0.10, 3.42, 1.06, 1.01, 0.58),
    (0.35, 3.38, 1.10, 1.03, 0.58),
    (0.80, 3.22, 1.22, 1.03, 0.55),   # the haunch
    (1.20, 3.02, 1.38, 0.93, 0.50),
    (1.55, 2.82, 1.55, 0.72, 0.50),
    (1.85, 2.66, 1.66, 0.55, 0.55),   # into the tail
]
FAR_BODY = (0, 2, 4, 6, 8, 10)


def back_top(z):
    """The top of the back (and the tail) under the plates, for seating them."""
    zs = [r[0] for r in NECK[:0:-1]] + [r[0] for r in BODY[1:]] + [r[0] for r in TAIL[1:]] + [TAIL_TIP[2]]
    ys = [r[1] for r in NECK[:0:-1]] + [r[1] for r in BODY[1:]] + [r[1] for r in TAIL[1:]] + [TAIL_TIP[1]]
    return float(np.interp(z, zs, ys))


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
           (0.92 * w, top - 0.70 * d), (keel * w, top - 0.91 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    y = c[1] - 0.12 * max(0.0, c[2] - 1.6)  # the tail runs lower: its belly line too
    col = mix(BELLY, HIDE, smooth(1.35, 1.80, y))
    col = mix(col, HIDE_TOP, smooth(2.95, 3.35, c[1]))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 2.15, -2.15), end=(0, 2.20, 1.95), jitter=0.015 if level == 0 else 0.01,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip
    (1.80, 2.70, 1.70, 0.52),
    (2.20, 2.48, 1.65, 0.42),
    (2.60, 2.33, 1.62, 0.34),
    (3.00, 2.22, 1.63, 0.27),
    (3.40, 2.14, 1.69, 0.20),
    (3.80, 2.08, 1.80, 0.13),
    (4.20, 2.04, 1.91, 0.07),
]
TAIL_TIP = (0.0, 1.99, 4.45)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.75 * w, top - 0.15 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.88 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.012 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the chest into the back of the head
    (-1.85, 2.85, 1.40, 0.55),
    (-2.15, 2.68, 1.58, 0.42),
    (-2.45, 2.57, 1.68, 0.35),
    (-2.75, 2.50, 1.76, 0.32),
    (-3.06, 2.40, 1.86, 0.27),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))
    skin(m, rings, lambda c, *_: mix(BELLY, HIDE, smooth(1.85, 2.15, c[1])), start="flat", end=(0, 2.12, -3.14),
         jitter=0.012 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.12, -3.00])
HEAD_NOSE = np.array([0.0, 1.90, -4.00])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.86 * a), (brow * w, 0.62 * a), (w, 0.15 * a), (0.99 * w, -0.30 * b),
           (jaw * w, -0.64 * b), (0.72 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A small, long, low head: a flat
    # crown, the snout tapering to a narrow beak, a long straight jaw
    (0.00, (0.26, 0.28, 0.25, 0.92, 0.95)),  # inside the neck's end
    (0.20, (0.33, 0.37, 0.29, 0.92, 1.00)),
    (0.40, (0.29, 0.36, 0.26, 0.90, 0.98)),  # the eyes
    (0.60, (0.23, 0.30, 0.23, 0.88, 0.92)),
    (0.80, (0.17, 0.19, 0.16, 0.86, 0.85)),
    (0.95, (0.09, 0.08, 0.07, 0.86, 0.70)),  # the beak
]
FAR_HEAD = (0, 2, 3, 4, 5)


EYE_S = 0.38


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
        if s >= 0.80:
            return mix(BEAK, BEAK_TIP, 0.3) if i >= len(rows) - 1 else (mix(JAW, MOUTH, 0.6) if p == 5 else BEAK)
        if p == 5 and s >= 0.45:
            return mix(JAW, MOUTH, 0.6)  # the mouth line back toward the cheek
        if p >= 5:
            return JAW
        return mix(FACE, HIDE_TOP, 0.4 * smooth(0.3, 0.0, s)) if p <= 1 else FACE

    skin(m, rings, col, start=head_at(-0.05) + np.array([0, 0.03, 0.0]), end=head_at(1.0),
         jitter=0.008 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a small almond set deep under a brow (the protoceratops's socket),
    # looking out and a little forward.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[0.40][1]
    n_lid = 6
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.30 + v * 0.05)
        c0 = head_at(EYE_S) + v * (0.50 * a)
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
            ring.append((x * 0.060, y * 0.038 - 0.006 * max(0.0, x)))
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.010, sink=0.004, depth=0.0)
        level_ = float((ball - c) @ o)
        rim = np.array([r + o * (0.012 * max(0.0, float((r - c) @ vv)) / 0.038) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.024) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.35) if i == 0 else LID)
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.016))
    return t, u, v


# ------------------------------------------------------------------ plates, spikes

# z of the plate's middle, height above the back, length along the back. Two
# staggered rows as the side panel paints them: the near row (x < 0) dark
# and in front, the far row (x > 0) between and behind.
PLATES_NEAR = [
    (-3.05, 0.22, 0.17),
    (-2.45, 0.30, 0.22),
    (-1.95, 0.48, 0.38),
    (-1.45, 0.92, 0.58),
    (-0.40, 1.08, 0.80),
    (0.90, 1.05, 0.92),
    (1.95, 0.80, 0.70),
    (2.65, 0.42, 0.42),
    (3.15, 0.24, 0.22),
]
PLATES_FAR = [
    (-2.75, 0.24, 0.18),
    (-2.15, 0.40, 0.28),
    (-1.75, 0.72, 0.45),
    (-0.95, 1.02, 0.70),
    (0.30, 1.05, 0.80),
    (1.45, 0.88, 0.75),
    (2.30, 0.56, 0.50),
    (2.88, 0.32, 0.30),
]
PLATE_LEAN = math.radians(10)   # the tip leans back
PLATE_SPLAY = math.radians(30)  # each row leans out from the spine, a wide V in the front panel


def plate(m, level, z, h, w, side, seed):
    """A thin plate: a seven-point outline (five far), widest low and pointed
    above, its base sunk in the back, and a point each side of its middle,
    so it is a lens 14 triangles round (10 far)."""
    outline = [(-0.40, -0.08), (-0.52, 0.42), (-0.24, 0.90), (0.04, 1.0), (0.46, 0.70), (0.52, 0.30),
               (0.38, -0.08)]
    if level:
        outline = [outline[i] for i in (0, 1, 3, 5, 6)]
    base = np.array([0.08 * side, back_top(z) - 0.06, z])
    h = (h + 0.06) / math.cos(PLATE_SPLAY)  # the painted height, less the splay and the sunk base
    up = np.array([side * math.sin(PLATE_SPLAY), math.cos(PLATE_SPLAY), 0.0])
    across = np.array([side * math.cos(PLATE_SPLAY), -math.sin(PLATE_SPLAY), 0.0])  # the plate's normal
    back = np.array([0.0, 0.0, 1.0])
    rim = np.array([base + back * (s * w + t * h * math.tan(PLATE_LEAN)) + up * (t * h) for s, t in outline])
    th = 0.018 + 0.018 * h  # thin: a lens any thicker reads as a rounded lump
    mid = base + back * (0.45 * h * math.tan(PLATE_LEAN)) + up * (0.42 * h)
    tone = 0.5 + 0.5 * math.sin(seed * 2.7 + 1.1)

    def col(c, i, j):
        f = float((c - base) @ up) / h
        if f < 0.16:
            return PLATE_BASE
        return mix(mix(PLATE, PLATE_LIGHT, tone * 0.6), PLATE_BASE, 0.25 * smooth(0.5, 0.95, f))

    skin(m, [rim], col, start=mid + across * th, end=mid - across * th)


def plates(m, level):
    for q, (z, h, w) in enumerate(PLATES_NEAR):
        plate(m, level, z, h, w, -1, q)
    for q, (z, h, w) in enumerate(PLATES_FAR):
        plate(m, level, z, h, w, 1, q + 20)


SPIKES = [  # base, tip: two pairs near the tail's tip, out, up and back (the top and side panels)
    ((0.10, 2.10, 3.62), (0.48, 2.58, 3.88)),
    ((0.09, 2.05, 3.92), (0.36, 2.44, 4.28)),
]


def spike(m, level, base, tip, side):
    s = np.array([side, 1.0, 1.0])
    b, t = s * np.array(base), s * np.array(tip)
    d = unit(t - b)
    pts = [b - d * 0.06, b + (t - b) * 0.40]
    fr = transport(np.array(pts))
    r = [0.10, 0.07]
    rings = [place(p, u, v, poly(4 if level == 0 else 3, rr, rr, 0.0)) for p, (_, u, v), rr in zip(pts, fr, r)]
    skin(m, rings, lambda c, i, j: mix(SPIKE_BASE, SPIKE, 0.6 * i + 0.4), start="flat", end=t)


def spikes(m, level):
    for base, tip in SPIKES:
        for side in (-1, 1):
            spike(m, level, base, tip, side)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs, as
# painted; the far ones step forward (leg()).


FORE = [
    (0.55, -1.40, 2.55, 0.28, 0.40, 0.40),  # inside the shoulder
    (0.80, -1.42, 1.95, 0.32, 0.44, 0.42),  # shoulder mass
    (0.88, -1.40, 1.40, 0.28, 0.36, 0.34),  # upper arm
    (0.90, -1.30, 1.00, 0.25, 0.30, 0.32),  # elbow
    (0.90, -1.35, 0.35, 0.21, 0.23, 0.22),  # wrist
    (0.90, -1.40, 0.10, 0.27, 0.34, 0.24),  # foot
    (0.90, -1.42, 0.0, 0.28, 0.36, 0.24),   # sole
]
FAR_FORE = (0, 1, 3, 4, 5, 6)


HIND = [
    (0.55, 1.00, 2.70, 0.32, 0.55, 0.55),  # inside the hip
    (0.80, 1.00, 2.10, 0.38, 0.62, 0.52),  # haunch
    (0.88, 1.00, 1.45, 0.34, 0.45, 0.42),  # thigh
    (0.92, 1.10, 1.00, 0.28, 0.34, 0.32),  # knee
    (0.92, 1.15, 0.55, 0.25, 0.28, 0.27),  # shin
    (0.92, 1.12, 0.10, 0.29, 0.36, 0.26),  # foot
    (0.92, 1.12, 0.0, 0.30, 0.38, 0.26),   # sole
]
FAR_HIND = (0, 1, 2, 3, 5, 6)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs stand ahead, as painted
    stride, top = ((0.0, 2.4) if side < 0 else (-0.62, 2.4)) if fore else ((0.0, 2.4) if side < 0 else (-0.95, 2.6))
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
            return CLAW if c[2] < path[-1][2] - 0.20 else mix(LEG, CLAW, 0.30)
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 1.6), c[2]])), smooth(1.0, 2.0, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.08, end="flat", jitter=0.010 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 2.2, -1.9])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-1.9, -3.0, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck 1.3 rad and the head 0.55 more. The
# neck joint sits low at the chest's front, so the snout comes down ahead of
# the fore feet.
FEED = {"feed_head": -0.20, "feed_crouch": 0.04}

HIPS_Z = 0.62    # the hips joint: plates behind it ride the hips
TAIL1_Z = 2.10   # and behind this, the tail

BONES = [
    ("body", None, (0.0, 2.40, -0.30), 0.0),
    ("hips", "body", (0.0, 2.60, HIPS_Z), 0.45),
    ("neck", "body", (0.0, 2.05, -1.95), 0.35),
    ("head", "neck", (0.0, 2.15, -3.00), 0.12),
    ("tail_1", "hips", (0.0, 2.40, TAIL1_Z), 0.35),
    ("tail_2", "tail_1", (0.0, 2.05, 3.25), 0.30),
    ("leg_fl", "body", (-0.80, 2.05, -1.42), 0.30),
    ("leg_fl_low", "leg_fl", (-0.90, 1.00, -1.30), 0.15),
    ("leg_fr", "body", (0.80, 2.05, -1.42), 0.30),
    ("leg_fr_low", "leg_fr", (0.90, 1.00, -1.30), 0.15),
    ("leg_hl", "body", (-0.80, 2.30, 1.00), 0.30),
    ("leg_hl_low", "leg_hl", (-0.92, 1.05, 1.10), 0.15),
    ("leg_hr", "body", (0.80, 2.30, 1.00), 0.30),
    ("leg_hr_low", "leg_hr", (0.92, 1.05, 1.10), 0.15),
]


def plate_bone(z):
    if z >= 3.25:
        return "tail_2"
    if z >= TAIL1_Z:
        return "tail_1"
    if z >= HIPS_Z:
        return "hips"
    if z <= -1.95:
        return "neck"
    return "body"


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body+hips", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    # each plate and spike rides the bone under it, rigidly
    a = m.nv
    for row, side in ((PLATES_NEAR, -1), (PLATES_FAR, 1)):
        for q, (z, h, w) in enumerate(row):
            m.tag = plate_bone(z) + ":rigid"
            plate(m, level, z, h, w, side, q + (0 if side < 0 else 20))
    for base, tip in SPIKES:
        for side in (-1, 1):
            m.tag = "tail_2:rigid"
            spike(m, level, base, tip, side)
    RANGES["plates"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

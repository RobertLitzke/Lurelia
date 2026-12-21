"""Tyrannosaurus, traced from refs/tyrannosaurus_sheet.jpg (the user's four-view sheet, 2576x1449).

A copy of the utahraptor (utahraptor.py: the body under sprite feather cards,
the knee row, the far level's picks, the neck on a path), with every table
retraced: a massive deep skull with the lower jaw its own skin, a slight gape
and a row of teeth along each jaw; a thick neck; tiny two-fingered arms;
heavy legs with three forward toes; a tail held level.

Traced from the side panel at 12.0 m from the snout to the tail tip (a real
T. rex's length): the sheet's animal then stands 4.0 m at the hip joint, 4.85 m
over the back and 6.0 m at the crest. Widths from the top panel (at the same
12 m), checked against the front panel.

The voxel tyrannosaurus is 12.4 m long, as long as the trace, but crouched:
4.35 m tall against the trace's 6.0. Its length matches, so SCALE is 1.0 (as
on the utahraptor, whose voxel form was crouched the same way).

Feathers are sprite cards (utahraptor.py): the mesh is the smooth body under
them, painted in the mantle's dark brown where they go. `FEATHERS` lists the
cards, each seated by casting onto the bare mesh (`_feathers`): the crest over
the skull, the mantle down the neck, the back and the tail's top, cream fans on
the forearms and a cream fan round the tail's tip.

Panels (crop on the full sheet) and cuts: side 1320,140,2520,760 and top
160,920,1300,1300, both `--bg sat`. The masks include the feathers.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "tyrannosaurus"
TITLE = "Tyrannosaurus"
GAME_CREATURE = "tyrannosaurus"
# The voxel model is centred on its bounding box, its hips 0.85 m ahead of the
# middle; the trace's hips are 0.70 m ahead, so build() moves the model forward by Z0.
Z0 = 0.15
REFS = {
    "side": dict(image="refs/tyrannosaurus_sheet.jpg", crop=(1320, 140, 2520, 760), nose_px=27, rump_px=1175,
                 ground_px=605, nose_z=-6.0 - Z0, length=12.0, bg="sat", build=dict(pose="sheet")),
    "top": dict(image="refs/tyrannosaurus_sheet.jpg", crop=(160, 920, 1300, 1300), nose_px=18, rump_px=1098,
                mid_px=178, nose_z=-6.0 - Z0, length=12.0, bg="sat", build=dict(pose="sheet")),
}
SIZE = 1.0
SCALE = SIZE
HEAD_FOCUS = (0.0, 5.0, -4.6 - Z0)
ORGANIC = 1.0

# From the side panel: a red-orange hide in painted facets, lighter and
# darker; a dark brown mantle down the back of the neck, the back and the
# tail's top; cream jaw, throat, belly and tail underside; dark red shins.
HIDE = rgb(206, 92, 46)
HIDE_LIGHT = rgb(230, 130, 70)
HIDE_DARK = rgb(160, 52, 30)
MANTLE = rgb(104, 78, 66)
MANTLE_DARK = rgb(80, 62, 56)
CREST = rgb(84, 62, 54)
CREAM = rgb(222, 190, 136)
FEATHER_TIP = rgb(230, 204, 156)
PALE = rgb(206, 160, 108)
FACE = rgb(212, 100, 48)
MASK = rgb(158, 62, 40)
LEG = rgb(196, 86, 44)
SHIN = rgb(150, 50, 30)
SHIN_FAR = rgb(112, 54, 44)
FOOT = rgb(170, 92, 60)
CLAW = rgb(50, 42, 40)
MOUTH = rgb(86, 36, 30)
TOOTH = rgb(236, 226, 200)
LID = rgb(120, 46, 36)
EYE = rgb(22, 16, 12)
ACCENTS = [LID, EYE, CLAW, TOOTH, MOUTH]


def mottle(c, base, k=1.0):
    """The sheet's patchwork: some faces lighter, some darker."""
    h = hash3(np.asarray(c) * 0.95 + 2.3)
    if h > 0.45:
        return mix(base, HIDE_LIGHT, 0.6 * k)
    if h < -0.50:
        return mix(base, HIDE_DARK, 0.6 * k)
    return base


# ------------------------------------------------------------------ body

BODY = [  # z, top, bottom, half-width, keel: the skin under the mantle's feathers
    (-2.70, 4.45, 2.80, 0.55, 0.50),  # chest front, inside the neck
    (-2.35, 4.70, 2.52, 0.84, 0.42),
    (-1.80, 4.78, 2.40, 0.98, 0.45),
    (-1.20, 4.76, 2.36, 1.02, 0.55),
    (-0.60, 4.68, 2.44, 1.04, 0.58),  # the haunch
    (-0.05, 4.52, 2.64, 0.96, 0.58),
    (0.50, 4.40, 2.88, 0.84, 0.58),  # into the tail
]
NEAR_BODY = (0, 1, 2, 3, 4, 5, 6)
FAR_BODY = (0, 2, 4, 6)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.90 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip, held level
    (0.40, 4.42, 2.84, 0.86),
    (1.10, 4.20, 2.98, 0.64),
    (2.00, 4.04, 3.12, 0.47),
    (3.00, 3.98, 3.42, 0.32),
    (4.00, 3.92, 3.60, 0.22),
    (4.90, 3.78, 3.56, 0.13),
]
TAIL_TIP = (0.0, 3.52, 5.70)

_TOP_Z = [r[0] for r in BODY[1:6]] + [r[0] for r in TAIL[1:]] + [TAIL_TIP[2]]
_TOP_Y = [r[1] for r in BODY[1:6]] + [r[1] for r in TAIL[1:]] + [TAIL_TIP[1] + 0.06]
_BOT_Y = [r[2] for r in BODY[1:6]] + [r[2] for r in TAIL[1:]] + [TAIL_TIP[1] - 0.06]
_HW = [r[3] for r in BODY[1:6]] + [r[3] for r in TAIL[1:]] + [0.04]


def depth_t(c):
    """0 at the spine, 1 at the belly, along the body and tail."""
    top = float(np.interp(c[2], _TOP_Z, _TOP_Y))
    bot = float(np.interp(c[2], _TOP_Z, _BOT_Y))
    return (top - c[1]) / max(top - bot, 1e-6)


def body_colour(c, *_):
    z = c[2]
    t = depth_t(c)
    base = mix(HIDE, PALE, smooth(0.68, 0.88, t))
    base = mottle(c, base, 1.0 - smooth(0.68, 0.88, t))
    if z > 3.9 and t > 0.55:  # cream under the tail fan
        return mix(PALE, CREAM, 0.6)
    # the mantle: over the shoulders and back down to a third of the depth,
    # narrowing to a dorsal band along the tail, ending before the tip
    reach = float(np.interp(z, [-2.6, -1.6, -0.6, 0.4, 1.5, 2.5, 3.6], [0.40, 0.36, 0.30, 0.26, 0.20, 0.14, 0.0]))
    if t < reach:
        return mix(MANTLE, MANTLE_DARK, 0.5 + 0.5 * hash3(np.asarray(c) * 1.3))
    return base


def body(m, level):
    rows = [BODY[i] for i in (NEAR_BODY if level == 0 else FAR_BODY)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 3.60, -2.85), end=(0, 3.62, 0.60), jitter=0.016 if level == 0 else 0.010,
         organic=ORGANIC)


def tail(m, level):
    rows = [TAIL[i] for i in ((0, 1, 2, 3, 4, 5) if level == 0 else (0, 2, 4, 5))]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.72 * w, top - 0.16 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.86 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.012 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

# The neck along a path from deep in the chest to inside the head: centre
# (z, y), then half-width, the crest side and the throat side, square to the
# path. Short, thick and rising; the throat runs deep under it to the jaw.
NECK = [
    ((-2.30, 3.90), 0.80, 0.74, 0.95),  # deep in the chest
    ((-2.80, 4.15), 0.70, 0.62, 0.98),
    ((-3.25, 4.50), 0.62, 0.52, 0.86),
    ((-3.60, 4.80), 0.57, 0.48, 0.74),
    ((-3.88, 5.02), 0.54, 0.44, 0.56),  # inside the head's back
]
NEAR_NECK = (0, 1, 2, 3, 4)
FAR_NECK = (0, 2, 4)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.70, a * 0.74), (w, a * 0.05), (w * 0.88, -b * 0.52), (w * 0.50, -b * 0.90), (0.0, -b)]


def _neck_frame():
    path = [np.array([0.0, y, z]) for (z, y), *_ in NECK]
    return path, path_frames(path)


def _neck_at(c):
    """Share along the neck's path (0 at the chest) and height toward the crest (1) or throat (-1)."""
    c = np.asarray(c)
    path, fr = _neck_frame()
    best = None
    L = np.cumsum([0.0] + [float(np.linalg.norm(path[i + 1] - path[i])) for i in range(len(path) - 1)])
    for i in range(len(path) - 1):
        a, b = path[i], path[i + 1]
        t = float(np.clip((c - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1))
        p = a + (b - a) * t
        dist = float(np.linalg.norm(c - p))
        if best is None or dist < best[0]:
            v = fr[i][2] * (1 - t) + fr[i + 1][2] * t
            r = NECK[i][2] * (1 - t) + NECK[i + 1][2] * t
            best = (dist, (L[i] + (L[i + 1] - L[i]) * t) / L[-1], unit(v), p, r)
    _, s, v, p, r = best
    return s, float((c - p) @ v) / r


def neck_colour(c, *_):
    s, up = _neck_at(c)
    if up < -0.30:  # the cream throat
        return mix(CREAM, PALE, 0.35) if up < -0.55 else mix(PALE, HIDE, 0.4)
    if up > 0.30:  # the mantle down the back of the neck
        return mix(MANTLE, CREST, smooth(0.7, 0.95, s))
    return mottle(c, HIDE, 0.5)


def neck(m, level):
    rows = [NECK[i] for i in (NEAR_NECK if level == 0 else FAR_NECK)]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path), rows)]
    skin(m, rings, neck_colour, start=np.array([0.0, 3.55, -2.00]), end="flat",
         jitter=0.012 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# The skull: the upper jaw and cranium along this axis, ending at the upper
# lip; the lower jaw is its own skin under it, a little open (the sheet's
# gape, narrowed), with teeth along both lips.
HEAD_BACK = np.array([0.0, 5.10, -3.80])
HEAD_NOSE = np.array([0.0, 4.95, -6.02])


def _head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_at(s):
    """For views.py's eye.png: the axis point in the built model's frame (less Z0)."""
    return (_head_at(s) - np.array([0.0, 0.0, Z0])) * SCALE


def head_half(w, a, b, brow, lip, level=0):
    """Top, crown, brow ridge, eye line, cheek, upper lip, lip's inner edge,
    palate, midline. The crown flat out to the brow ridges; the bottom is the
    palate, seen in the gape."""
    pts = [(0, a), (0.60 * w, 0.97 * a), (brow * w, 0.70 * a), (w, 0.20 * a), (0.98 * w, -0.40 * b),
           (lip * w, -0.95 * b), (0.80 * lip * w, -1.0 * b), (0.42 * w, -0.86 * b), (0, -0.80 * b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it (to the lip), brow, lip. Heights from the
    # side panel's columns, square to the axis; widths from the top panel.
    (0.00, (0.55, 0.50, 0.55, 0.92, 0.92)),  # inside the neck's end
    (0.10, (0.75, 0.72, 0.44, 0.96, 0.92)),  # over the jaw muscles
    (0.28, (0.72, 0.74, 0.23, 0.98, 0.90)),  # the brow ridges and the eyes
    (0.45, (0.60, 0.70, 0.23, 0.96, 0.90)),
    (0.65, (0.43, 0.57, 0.21, 0.94, 0.92)),  # the deep snout, brow to nose straight
    (0.85, (0.35, 0.41, 0.18, 0.90, 0.92)),
    (0.97, (0.20, 0.22, 0.12, 0.84, 0.92)),
]
NEAR_HEAD = (0, 1, 2, 3, 4, 5, 6)
FAR_HEAD = (0, 2, 4, 6)
EYE_S = 0.37
EYE_UP = 0.375  # the eye's height above the axis, for views.py


def _upper_lip(s):
    """The upper lip's outer edge at s along the head: (half-width, y, z)."""
    ss = [h[0] for h in HEAD]
    w = float(np.interp(s, ss, [h[1][0] * h[1][4] for h in HEAD]))
    b = float(np.interp(s, ss, [h[1][2] for h in HEAD]))
    p = _head_at(s)
    return w, p[1] - 0.95 * b, p[2]


# The lower jaw: an axis from the hinge, inside the cheek, to the chin; rows
# of half-width, the lip above the axis and the jaw's underside below it.
JAW_BACK = np.array([0.0, 4.50, -3.90])
JAW_TIP = np.array([0.0, 4.34, -5.86])
JAW = [
    (0.00, (0.60, 0.30, 0.40)),  # inside the cheek, under the jaw muscles
    (0.20, (0.62, 0.34, 0.41)),  # the mouth's corner
    (0.45, (0.52, 0.19, 0.44)),
    (0.70, (0.38, 0.17, 0.36)),
    (0.92, (0.30, 0.16, 0.25)),
]
FAR_JAW = (0, 2, 4)


def _jaw_at(s):
    return JAW_BACK + (JAW_TIP - JAW_BACK) * s


def jaw_half(w, a, b, level=0):
    """The tongue's midline, the lip's inner edge, the lip, the jaw's side,
    its lower edge, the chin's underside."""
    pts = [(0, 0.35 * a), (0.78 * w, 0.92 * a), (w, a * 0.70), (0.98 * w, -0.35 * b), (0.66 * w, -0.88 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def head(m, level):
    rows = [HEAD[i] for i in (NEAR_HEAD if level == 0 else FAR_HEAD)]
    path = [_head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 5, 7, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if p >= 6:  # the palate, seen in the gape
            return MOUTH
        if p == 5:  # the lip, cream toward the front
            return mix(FACE, CREAM, 0.7) if s > 0.3 else mix(FACE, CREAM, 0.4)
        if p == 4:
            return mottle(c, mix(FACE, CREAM, 0.25), 0.3)
        if p <= 1 and s <= 0.22:  # the crest's dark patch on the crown
            return CREST
        if p in (2, 3) and 0.18 <= s <= 0.55:  # the dark red mask round the eye
            return MASK
        return mottle(c, FACE, 0.3)

    skin(m, rings, col, start=_head_at(-0.05) + np.array([0, 0.04, 0.0]),
         end=_head_at(1.005) + np.array([0, -0.02, 0]), jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: an almond seated on the face under the brow ridge, turned forward
    # (a T. rex looks well forward), a low cone whose top faces are the lid.
    t, u, v = path_frames([_head_at(EYE_S - 0.02), _head_at(EYE_S + 0.02)])[0]
    n_lid = 10 if level == 0 else 4  # far: a dark diamond, no lid
    for side in (-1, 1):
        look = unit(u * side * 0.55 - t * 0.85 + v * 0.10)
        c0 = _head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 3.0, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.150, y * 0.105 - 0.012 * max(0.0, x)))
        if level:
            inner = np.array([c + o * 0.008 + tt * x + vv * y for x, y in ring])
            skin(m, [inner], lambda *_: EYE, end=c + o * 0.012)
            continue
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.012, sink=0.008, depth=0.0)
        level_ = float((ball - c) @ o)
        skin(m, [rim], lambda c_, i, j: LID if float((c_ - c) @ vv) > 0.030 else EYE, start=c - o * 0.06,
             end=c + o * (level_ + 0.004))
    return t, u, v


def jaw(m, level):
    rows = JAW if level == 0 else [JAW[i] for i in FAR_JAW]
    path = [_jaw_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(jaw_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    k = len(rings[0])
    pick = list(range(6)) if level == 0 else [0, 2, 3, 5]

    def col(c, i, j):
        p = pick[min(j, k - j) if j else 0]
        if p <= 1:  # the inside of the mouth
            return MOUTH
        if p == 2:
            return mix(CREAM, PALE, 0.3)
        return mottle(c, CREAM, 0.15) if p >= 4 else mix(CREAM, PALE, 0.15)

    skin(m, rings, col, start=_jaw_at(-0.04), end=_jaw_at(1.0) + np.array([0.0, 0.02, 0.0]), jitter=0.0, seed=4,
         organic=0.5 * ORGANIC)


# Teeth: cones along the lips, the upper row hanging into the gape outside
# the lower jaw, the lower row standing up inside the upper lip. s along the
# head (upper) or the jaw (lower), and length.
UPPER_TEETH = [(0.30, 0.13), (0.40, 0.17), (0.50, 0.19), (0.60, 0.18), (0.70, 0.17), (0.80, 0.15), (0.89, 0.13),
               (0.96, 0.10)]
LOWER_TEETH = [(0.30, 0.10), (0.42, 0.13), (0.54, 0.14), (0.66, 0.13), (0.78, 0.12), (0.90, 0.10)]


def teeth(m, level):
    if level:
        return
    for side in (-1, 1):
        for s, ln in UPPER_TEETH:
            w, y, z = _upper_lip(s)
            base = np.array([side * (w - 0.02), y + 0.03, z])
            r = 0.035 + 0.10 * ln
            ring = [base + np.array([side * r * 0.4, 0.0, -r]), base + np.array([side * r * 0.4, 0.0, r]),
                    base + np.array([-side * r * 0.6, 0.0, 0.0])]
            tip = base + np.array([0.0, -ln - 0.03, -0.02])
            skin(m, [np.array(ring)], lambda *_: TOOTH, start=base + UP * 0.04, end=tip)
        for s, ln in LOWER_TEETH:
            p = _jaw_at(s)
            h = float(np.interp(s, [j[0] for j in JAW], [j[1][0] for j in JAW]))
            a = float(np.interp(s, [j[0] for j in JAW], [j[1][1] for j in JAW]))
            base = np.array([side * (0.80 * h), p[1] + 0.85 * a - 0.03, p[2]])
            r = 0.030 + 0.10 * ln
            ring = [base + np.array([side * r * 0.5, 0.0, r]), base + np.array([side * r * 0.5, 0.0, -r]),
                    base + np.array([-side * r * 0.5, 0.0, 0.0])]
            tip = base + np.array([0.0, ln + 0.03, -0.02])
            skin(m, [np.array(ring)], lambda *_: TOOTH, start=base - UP * 0.04, end=tip)


# ------------------------------------------------------------------ arms
# Tiny arms held under the chest: shoulder, the upper arm down to the elbow,
# the forearm forward to a small hand with two clawed fingers.
# x, z, y, half-width, half-depth along the arm's path.
ARM = [
    (0.58, -2.80, 3.30, 0.20, 0.22),  # inside the shoulder
    (0.80, -2.70, 2.86, 0.13, 0.15),  # elbow
    (0.83, -2.88, 2.62, 0.11, 0.12),  # forearm
    (0.83, -3.04, 2.46, 0.09, 0.10),  # wrist, the hand
]
NEAR_ARM = (0, 1, 2, 3)
FAR_ARM = (0, 1, 3)
# two fingers from the hand: x offset, end (z, y) and the claw's tip, hooked back
FINGERS = [(-0.04, (-3.16, 2.30), (-3.08, 2.12)), (0.05, (-3.12, 2.28), (-3.02, 2.11))]


def arm(m, level, side):
    rows = [ARM[i] for i in (NEAR_ARM if level == 0 else FAR_ARM)]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, d) in zip(path, path_frames(path, flip_up=False), rows):
        rings.append(place(p, u, v, [(w * math.cos(2 * math.pi * k / sides), d * math.sin(2 * math.pi * k / sides))
                                     for k in range(sides)]))

    def col(c, i, j):
        if c[1] < 2.80 and c[2] > -2.95:  # the forearm's trailing edge cream, under the fan
            return mix(CREAM, PALE, 0.3)
        return mottle(c, HIDE, 0.4)

    skin(m, rings, col, start=path[0] + UP * 0.08, end="flat", jitter=0.0, seed=8 + side, organic=0.8 * ORGANIC)
    hand = path[-1]
    for dx, (fz, fy), (cz, cy) in FINGERS:
        a = hand + np.array([dx * side, 0.03, 0.0])
        b = np.array([(rows[-1][0] + dx) * side, fy, fz])
        tip = np.array([(rows[-1][0] + dx) * side, cy, cz])
        fpath = [a, b]
        fr = path_frames(fpath, flip_up=False)
        frings = [place(q, u, v, [(0.045, 0.0), (-0.022, 0.045), (-0.022, -0.045)]) for q, (t, u, v) in zip(fpath, fr)]
        skin(m, frings, lambda c, i, j: CLAW if i >= 1 else SHIN, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: a massive thigh down
# to the knee, the shin back to the ankle, the long foot down to the ball of
# the toes. The near legs square under the body at rest; the sheet's pose
# steps the far leg forward.

HIND = [
    (0.55, -0.62, 3.95, 0.42, 0.80, 0.70),  # inside the hip
    (0.86, -0.66, 3.30, 0.42, 0.60, 0.60),  # the thigh's mass, standing a few cm proud of the haunch
    (0.88, -0.56, 2.80, 0.35, 0.48, 0.46),  # above the knee: keeps the thigh's faces on the thigh bone
    (0.88, -0.50, 2.55, 0.32, 0.44, 0.42),  # knee
    (0.88, -0.28, 1.95, 0.30, 0.52, 0.42),  # the shin's calf
    (0.88, 0.00, 1.30, 0.23, 0.30, 0.26),  # ankle
    (0.90, -0.06, 0.75, 0.21, 0.26, 0.22),  # the long foot
    (0.92, -0.16, 0.26, 0.21, 0.27, 0.22),  # ball of the toes
]
NEAR_HIND = (0, 1, 2, 3, 4, 5, 6, 7)
FAR_HIND = (0, 1, 2, 3, 5, 7)  # the same rows round the knee as the near level
# three toes forward (II, III, IV): yaw out from straight ahead, length
TOES = [(-0.32, 0.78), (0.0, 0.96), (0.30, 0.80)]


def leg(m, level, side, pose="rest"):
    keep = list(NEAR_HIND if level == 0 else FAR_HIND)
    rows = [HIND[i] for i in keep]
    stride = -1.40 if (pose == "sheet" and side > 0) else 0.0
    hip = HIND[0][2]
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / hip)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))
    lower = SHIN if side < 0 else SHIN_FAR

    def col(c, i, j):
        top = mottle(c, mix(LEG, body_colour(np.array([c[0], max(c[1], 3.8), c[2]])), smooth(3.4, 4.0, c[1])), 0.35)
        low = mix(FOOT, lower, smooth(0.5, 1.0, c[1]))
        return mix(low, top, smooth(1.6, 2.3, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.12, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    ball = path[-1]
    for k, (yaw, ln) in enumerate(TOES if level == 0 else TOES[::2]):
        yaw = yaw * side * -1.0  # the outer toe turns out
        d = np.array([math.sin(yaw), 0.0, -math.cos(yaw)])
        a = ball + np.array([0.0, -0.06, 0.0]) - d * 0.08
        end = ball + d * ln + np.array([0.0, -0.17, 0.0])
        tip = end + d * 0.20 + np.array([0.0, -0.08, 0.0])
        tpath = [a, end]
        fr = path_frames(tpath, flip_up=False)
        w0 = 0.13
        trings = [place(q, u, v, [(0.0, w0 * s), (w0 * s, -0.5 * w0 * s), (-w0 * s, -0.5 * w0 * s)])
                  for q, (t, u, v), s in zip(tpath, fr, (1.0, 0.6))]
        skin(m, trings, lambda c, i, j: CLAW if i >= 1 else FOOT, start="flat", end=tip)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 3.90, -2.40])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(4.0, 5.0, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Feeding at a kill (motors.rs graze: the neck down 1.3 rad, the head by
# feed_head more); see the measured numbers in the docstring of _feed below.
FEED = {"feed_head": -0.3, "feed_crouch": 0.04}

# The library rig's bones and parents (library/creatures/tyrannosaurus.json),
# in the trace's frame.
BONES = [
    ("body", None, (0.0, 3.90, -1.20), 0.0),
    ("neck", "body", (0.0, 3.55, -2.35), 0.90),
    ("head", "neck", (0.0, 4.85, -3.75), 0.60),
    ("arm_l", "body", (-0.62, 3.22, -2.80), 0.22),
    ("arm_r", "body", (0.62, 3.22, -2.80), 0.22),
    ("tail_1", "body", (0.0, 3.75, 0.45), 0.70),
    ("tail_2", "tail_1", (0.0, 3.72, 2.80), 0.80),
    ("leg_l", "body", (-0.75, 3.75, -0.62), 0.50),
    ("leg_l_low", "leg_l", (-0.88, 2.55, -0.50), 0.30),
    ("leg_r", "body", (0.75, 3.75, -0.62), 0.50),
    ("leg_r_low", "leg_r", (0.88, 2.55, -0.50), 0.30),
]


def marks(pose="rest"):
    out = [("body", "body", body, ()), ("tail", "tail_1+tail_2", tail, ()),
           ("neck", "neck+head", neck, ()), ("head", "head", head, ()), ("jaw", "head", jaw, ()),
           ("teeth", "head", teeth, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        out += [(f"arm_{s}", f"arm_{s}", arm, (side,)),
                (f"leg_{s}", f"leg_{s}+leg_{s}_low", leg, (side, pose))]
    return out


# ------------------------------------------------------------------ feathers
# Sprite feather cards (utahraptor.py), (bone, base, direction, length, width,
# colour, kind) in the trace's frame. Each base is cast onto the bare mesh:
# down from above on the back and tail, in along the crest side on the neck,
# so the cards sit on the skin wherever the tables put it.

FEATHER_DENSITY = 2


def _bare():
    """The rest-pose mesh's back and neck surfaces, for casting: {part: (V, T)}."""
    m = Model()
    for name, tag, fn, args in marks():
        if name in ("body", "tail", "neck", "head"):
            m.tag = tag
            fn(m, 0, *args)
    V, T, _ = m.arrays()
    return V, np.asarray(T)


def _feathers(dense=FEATHER_DENSITY):
    out = []
    two = dense >= 2
    V, T = _bare()

    def add(bone, base, d, ln, w, col, kind):
        out.append((bone, tuple(round(float(v), 3) for v in base), tuple(round(float(v), 3) for v in unit(np.array(d))),
                    round(ln, 3), round(w, 3), tuple(int(round(v * 255)) for v in col), kind))

    def down(x, z):
        return surface_hit(V, T, np.array([x, 9.0, z]), -UP)

    def along(p, n, d):
        """d laid along the surface at p (normal n)."""
        d = np.asarray(d, float)
        return unit(unit(d - n * (d @ n)) + n * 0.20)  # the tips stand a little off the skin

    def tail_bone(z):
        return "body" if z < 0.45 else ("tail_1" if z < 2.80 else "tail_2")

    # the crest: spiky feathers up and back from the crown over the skull's back
    for k, (s, up, ln) in enumerate([(0.30, 1.0, 0.36), (0.22, 0.9, 0.46), (0.14, 0.8, 0.52), (0.06, 0.6, 0.52),
                                     (-0.02, 0.45, 0.50)]):
        for xf in ((0.0,) if k % 2 == 0 else (-0.14, 0.14)):
            q = _head_at(s)
            p, n = down(xf, q[2])
            if p is None:
                continue
            add("head", p - n * 0.04, (xf * 1.5, up, 1.0), ln, 0.17, CREST, "crest")
    # the mantle on the neck: contour feathers lying back down the crest of the
    # neck, cast in along each slice's crest side
    path, fr = _neck_frame()
    for i in (1, 2, 3, 4):
        t, u, v = fr[i]
        for xf in ((-0.75, -0.38, 0.0, 0.38, 0.75) if two else (-0.6, 0.0, 0.6)):
            dirn = unit(v * math.cos(xf) + X * math.sin(xf))
            p, n = surface_hit(V, T, path[i] + dirn * 4.0, -dirn)
            if p is None:
                continue
            add("neck" if i < 4 else "head", p + n * 0.03, along(p, n, -t + X * xf * 0.5), 0.70, 0.32, MANTLE, "contour")
    # the mantle on the back: rows of contour feathers from the withers to the hips
    for z in (np.linspace(-2.40, 0.30, 11) if two else np.linspace(-2.4, 0.3, 6)):
        hw = float(np.interp(z, [b[0] for b in BODY], [b[3] for b in BODY]))
        for f in ((-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9) if two else (-0.9, -0.45, 0.0, 0.45, 0.9)):
            p, n = down(f * 0.62 * hw, z)
            if p is None:
                continue
            add(tail_bone(z), p + n * 0.04, along(p, n, (f * 0.35, -0.10 * abs(f), 1.0)), 0.66 if two else 0.80,
                0.28 if two else 0.36, MANTLE if abs(f) < 0.7 else MANTLE_DARK, "contour")
    # down the tail's top: a narrowing dorsal band of mantle to z 3.4
    for z in np.linspace(0.70, 3.40, 9 if two else 5):
        hw = float(np.interp(z, [t[0] for t in TAIL], [t[3] for t in TAIL]))
        for f in ((-0.5, 0.0, 0.5) if z < 2.2 else (-0.3, 0.3)):
            p, n = down(f * 0.6 * hw, z)
            if p is None:
                continue
            add(tail_bone(z), p + n * 0.03, along(p, n, (f * 0.3, 0.0, 1.0)), 0.60 - 0.08 * z / 3.4,
                0.26 - 0.06 * z / 3.4, MANTLE, "contour")
    # the forearm fans: small cream feathers off the forearm's trailing edge
    for side, bone in ((-1, "arm_l"), (1, "arm_r")):
        for f in np.linspace(0.0, 1.0, 6 if two else 4):
            z = -2.70 + (-3.04 + 2.70) * f
            y = 2.86 + (2.46 - 2.86) * f
            add(bone, (0.86 * side, y, z + 0.08), (0.20 * side, -1.0, 0.65 - 0.3 * f), 0.30 + 0.12 * f, 0.13,
                mix(PALE, FEATHER_TIP, 0.3 + 0.5 * f), "fan")
    # the tail fan: cream feathers spread either side of the last metres of the tail, longest at the tip
    for z in (np.linspace(3.60, 5.60, 11) if two else np.linspace(3.6, 5.6, 6)):
        f = (z - 3.60) / 2.0
        y = float(np.interp(z, [t[0] for t in TAIL] + [TAIL_TIP[2]], [(t[1] + t[2]) / 2 for t in TAIL] + [TAIL_TIP[1]]))
        hw = float(np.interp(z, [t[0] for t in TAIL] + [TAIL_TIP[2]], [t[3] for t in TAIL] + [0.03]))
        ln = 0.50 + 0.40 * f
        for side in (-1, 1):
            add("tail_2", (side * hw * 0.8, y - 0.04, z), (side * 0.9, -0.30, 0.55 + 0.35 * f), ln, 0.22,
                mix(CREAM, FEATHER_TIP, f), "fan")
        add("tail_2", (0.0, y - 0.10, z), (0.0, -1.0, 0.6), 0.40 + 0.20 * f, 0.20, mix(CREAM, FEATHER_TIP, f), "fan")
    add("tail_2", (0.0, TAIL_TIP[1], TAIL_TIP[2] - 0.05), (0.0, -0.1, 1.0), 0.70, 0.18, FEATHER_TIP, "fan")
    return out


# How a card is turned about its direction (utahraptor.py). The axes are the rest pose's.
CARD_AXIS = {
    "head": tuple(unit(HEAD_NOSE - HEAD_BACK)),
    "neck": tuple(unit(np.array([0.0, 4.80 - 4.15, -3.60 + 2.80]))),
    "body": (0.0, 0.0, 1.0),
    "arm_l": tuple(unit(np.array([0.0, 2.46 - 2.86, -3.04 + 2.70]))),
    "arm_r": tuple(unit(np.array([0.0, 2.46 - 2.86, -3.04 + 2.70]))),
    "tail_1": (0.0, 0.0, 1.0),
    "tail_2": (0.0, 0.0, 1.0),
}


def feather_quads():
    """Each card as four corners (base left, base right, tip right, tip left) in the
    trace's frame, with its rgb 0-255 and kind, for previews."""
    out = []
    for bone, base, d, ln, w, col, kind in FEATHERS:
        b, d = np.array(base, float), np.array(d, float)
        ax = np.array(CARD_AXIS[bone], float)
        if kind == "contour":
            n = unit(np.array([b[0], 1.0, 0.0]) - d * (d @ np.array([b[0], 1.0, 0.0])))
            side = unit(np.cross(d, n))
        else:
            side = unit(np.cross(d, np.cross(ax, d))) if abs(ax @ d) < 0.98 else unit(np.cross(d, X))
        tipw = w * (0.55 if kind == "crest" else 0.85)
        out.append((np.array([b - side * w / 2, b + side * w / 2, b + d * ln + side * tipw / 2,
                              b + d * ln - side * tipw / 2]), col, kind))
    return out


def build(level=0, head_turn=0.0, rest=False, pose="rest"):
    if rest:
        head_turn, pose = 0.0, "rest"
    m = Model()
    for name, tag, fn, args in marks(pose):
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["teeth"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    shift = np.array([0.0, 0.0, Z0])
    JOINTS.update({b: (np.array(j) - shift) * SCALE for b, _, j, _ in BONES})
    return (V - shift) * SCALE, T, C


FEATHERS = _feathers()
HEAD_FOCUS = tuple(np.array(HEAD_FOCUS) * SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
    print(len(FEATHERS), "feather cards")

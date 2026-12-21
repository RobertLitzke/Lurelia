"""Bighorn ram, traced from refs/bighorn_sheet.jpg (the user's four-view sheet).

Started from the steppe sheep ram (steppe_sheep.py): the same section, head,
eye, ear, leg, tail and curled-horn code, with the bighorn's own tables. A
stocky, deep-chested wild ram in a rich brown coat, darker on the underside
and lower legs, with a big pale rump patch round a short dark tail, a white
muzzle, dark hooves and massive horns that curl a full turn round the ears,
the tips coming forward beside the face. Traced at 1.6 m nose to rump.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bighorn"
TITLE = "Bighorn (ram)"
GAME_CREATURE = "bighorn"  # the library creature compare.py sets it against
REFS = {
    "side": dict(image="refs/bighorn_sheet.jpg", crop=(1100, 40, 1740, 590), nose_px=39, rump_px=597,
                 ground_px=530, nose_z=-0.99, length=1.6, bg="corner"),
    "top": dict(image="refs/bighorn_sheet.jpg", crop=(200, 700, 860, 1000), nose_px=20, rump_px=631,
                mid_px=152, nose_z=-0.99, length=1.6, bg="rows"),
}
# The voxel bighorn stands 1.10 m at the back and is 1.56 m nose to tail; the
# trace is 1.05 m and 1.62 m. Split between the two.
SCALE = 1.03
HEAD_FOCUS = (0.0, 1.12 * SCALE, -0.80 * SCALE)  # where views.py and compare.py aim their head shots (after SCALE)

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


# medians over patches of the side panel
COAT = rgb(160, 120, 88)
COAT_TOP = rgb(178, 138, 102)
COAT_SHADE = rgb(108, 78, 58)
BELLY = rgb(100, 70, 50)     # the dark underside
WHITE = rgb(226, 212, 186)   # rump patch
FACE = rgb(142, 102, 72)
FACE_SHADE = rgb(108, 78, 56)
MUZZLE = rgb(214, 202, 182)
CHIN = rgb(232, 224, 208)    # the muzzle's underside, lighter so its shade reads white
NOSE = rgb(50, 42, 38)
LEG = rgb(108, 82, 64)
LEG_SHADE = rgb(88, 68, 56)
HOOF = rgb(56, 46, 42)
EAR_IN = rgb(176, 136, 104)
EYE = rgb(30, 22, 16)
TAIL = rgb(110, 76, 50)
HORN = rgb(178, 142, 98)
HORN_RIDGE = rgb(166, 130, 90)
HORN_TIP = rgb(204, 176, 132)
ACCENTS = [NOSE, HOOF, EYE]  # export.py keeps these exact; HORN_RIDGE left out: within 0.06 of the coat, it took a third of the body faces (2026-12-17)


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns between the legs, widths from the top and front views
    (-0.63, 0.95, 0.70, 0.10, 0.5),
    (-0.57, 1.03, 0.58, 0.17, 0.45),
    (-0.46, 1.085, 0.52, 0.205, 0.42),
    (-0.31, 1.10, 0.50, 0.225, 0.45),
    (-0.15, 1.075, 0.50, 0.215, 0.5),
    (0.01, 1.04, 0.495, 0.232, 0.55),
    (0.16, 1.05, 0.505, 0.22, 0.55),
    (0.30, 1.06, 0.56, 0.222, 0.6),
    (0.43, 1.03, 0.63, 0.205, 0.6),
    (0.52, 0.975, 0.69, 0.17, 0.6),
    (0.585, 0.89, 0.76, 0.09, 0.6),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a short coat over a deep barrel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.22 * d), (w, top - 0.46 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.96, 1.06, y))
    col = mix(col, COAT_SHADE, 0.7 * smooth(0.74, 0.60, y))
    col = mix(col, BELLY, smooth(0.60, 0.53, y))  # the dark underside
    if z > 0.40 and 0.60 < y < 1.02:  # the rump patch, round the tail
        col = mix(col, WHITE, smooth(0.43, 0.50, z) * smooth(0.06, 0.13, 1.02 - y + 0.35 * abs(x)))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.80, -0.655), end=(0, 0.82, 0.605), jitter=0.007 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices from the side view; the crest is hidden by the horn
    (-0.42, 1.10, 0.53, 0.18),   # inside the chest
    (-0.52, 1.15, 0.60, 0.16),
    (-0.60, 1.19, 0.70, 0.14),
    (-0.67, 1.21, 0.79, 0.12),
    (-0.73, 1.21, 0.90, 0.10),   # into the back of the head
]


def neck_half(a, w, b, shag=0.0):
    """Crest to throat; shag pushes the throat points in and out."""
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * (0.92 + shag), -b * 0.45),
            (w * (0.55 - shag), -b * (0.88 + shag)), (0.0, -b)]


def neck(m, level):
    rings = []
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        x, y, z = c
        col = mix(COAT, COAT_TOP, smooth(1.08, 1.18, y))
        # darker down the throat and the chest's front
        line = 0.78 + 0.16 * smooth(-0.50, -0.72, z)
        return mix(col, COAT_SHADE, smooth(line + 0.06, line - 0.06, y))

    skin(m, rings, col, start="flat", end=(0, 1.08, -0.77), jitter=0.008 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.16, -0.70])
HEAD_NOSE = np.array([0.0, 1.025, -0.985])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0, tent=0.0):
    """Top, bridge, brow, upper side, cheek, lower cheek, jaw, lower jaw, chin. The side is flat from the
    upper side down to the cheek, so the eye (just over the axis) sits on a plane, not a crease. `tent`
    (0-1) narrows the bridge into a ridge down the muzzle, the Roman nose."""
    pts = [(0, a), ((0.45 - 0.10 * tent) * w, (0.97 - 0.08 * tent) * a), (brow * w, (0.76 - 0.08 * tent) * a),
           (w, 0.42 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Above and
# below cast square to the axis onto the side view's outline (the forehead
# under the horns from the painted brow line, the skull kept low behind the
# eyes where the horn bases cover it, so the eyes sit near its top corner);
# widths from the front panel, widest at the eyes and narrowing ahead of them.
HEAD = [
    (-0.15, (0.090, 0.085, 0.090, 0.85, 0.85)),
    (0.0, (0.108, 0.098, 0.105, 0.9, 0.95)),
    (0.15, (0.122, 0.106, 0.115, 0.97, 1.0)),
    (0.30, (0.098, 0.118, 0.122, 0.95, 0.95)),
    (0.45, (0.086, 0.106, 0.124, 0.9, 0.88)),
    (0.60, (0.074, 0.090, 0.118, 0.85, 0.8)),
    (0.75, (0.060, 0.076, 0.104, 0.85, 0.75)),
    (0.88, (0.052, 0.054, 0.074, 0.85, 0.75)),
    (0.97, (0.046, 0.030, 0.036, 0.85, 0.75)),
]


def TENT(s):
    """How far the bridge narrows into a ridge at s: none behind the eyes, most down the muzzle."""
    return smooth(0.30, 0.70, s)


EYE_S = 0.15
EYE_SHARE = 0.45  # the eye's height over the axis, a share of the head's height above it there
EYE_UP = 0.045  # about that in metres, for views.py's eye.png
EYE_SIZE = (0.036, 0.024)
EYE_LOOK = (0.55, 0.85)  # the eye's facing: side and forward shares
EYE_TURN = (0.4, 0.6)  # the face's normal and that facing, mixed  # the lid's half-length and half-height


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1, tent=TENT(sv))))
             for p, (t, u, v), (sv, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        side_j = min(j, k - j)  # 0 on top, k/2 at the chin
        if i >= len(rows) - 1:
            return NOSE if side_j <= 2 else (MUZZLE if side_j <= 3 else CHIN)  # the pad, white lips round it
        if s >= 0.88 and side_j == 0:
            return NOSE  # the pad wraps over the nose's front
        if s >= 0.88 or (s >= 0.74 and side_j >= 2) or (s >= 0.62 and side_j >= 4):
            if 0.80 <= s < 0.87 and side_j == 3:
                return mix(MUZZLE, NOSE, 0.35)  # the mouth line, along the sides only
            return CHIN if side_j >= 4 else MUZZLE  # the white muzzle, wrapping under the chin
        base = FACE if side_j <= 2 else FACE_SHADE
        if side_j >= 5:  # the dark throat under the jaw
            base = mix(base, COAT_SHADE, 0.6)
        return base

    skin(m, rings, col, start=head_at(-0.20), end=head_at(1.0) + fr[-1][2] * 0.006, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: a six-point almond lens standing on the face near the brow's corner.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = float(np.interp(EYE_S, [s for s, _ in HEAD], [h[1] for _, h in HEAD]))
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # prey, but the sheet's front panel shows both eyes: they sit high on the side by the brow's
        # corner, at the head's widest row with the face narrowing ahead of them, seated by a ray in
        # from the side, then turned half forward so they read head-on and at 3/4
        look = unit(u * side * EYE_LOOK[0] + t * EYE_LOOK[1] + v * 0.12)  # t points to the nose
        c0 = head_at(EYE_S) + v * (EYE_SHARE * a)
        ray = u * side
        c, n = surface_hit(HV, HT, c0 + ray * 0.4, -ray)
        o = unit(n * EYE_TURN[0] + look * EYE_TURN[1])
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * EYE_SIZE[0], y * EYE_SIZE[1] - 0.003 * max(0.0, x)))
        # A lens standing on the face rather than kit.seat_eye: turned this far forward, seat_eye's
        # skirt followed the face out ahead of the eye in a long dark wedge. The lens's face is
        # levelled 3 mm over the highest point of the face under it; its back ring is sunk in the head.
        top = -1.0
        for x, y in ring + [(0.0, 0.0)]:
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.3, -o)
            if hit is not None:
                top = max(top, float((hit - c) @ o))
        top = max(top, 0.0) + 0.003
        front = np.array([c + tt * x + vv * y + o * top for x, y in ring])
        back = np.array([c + tt * x * 0.8 + vv * y * 0.8 - o * 0.03 for x, y in ring])
        skin(m, [back, front], lambda c, i, j: FACE_SHADE * 0.6 if i <= 0 else EYE, start="flat",
             end=c + o * (top + 0.004))
    return t, u, v


EAR_BASE = np.array([0.075, 1.20, -0.665])
EAR_TIP = np.array([0.225, 1.25, -0.63])  # front panel: tips at +-0.23; side: up inside the horn's curl
EAR_W = 1.0  # the ear's width, for the forms


def ear(m, level, side):
    """Small pointed ears set inside the horn's curl, out, up and a little
    back: a spoon (rabbit.py) whose pale hollow opens forward and out."""
    sx = -side  # the head frame's u points to -x
    base = EAR_BASE * np.array([sx, 1.0, 1.0])
    tip = EAR_TIP * np.array([sx, 1.0, 1.0])
    axis = unit(tip - base)
    face = unit(np.array([0.45 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.011, 0.009), (0.05, 0.030, 0.013), (0.40, 0.038, 0.014), (0.72, 0.029, 0.011),
            (0.99, 0.007, 0.005)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w *= EAR_W
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.08 < f < 0.92:
            return EAR_IN
        return FACE_SHADE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02)
    return base


# Horn centreline (one side, +x) and radius, from inside the skull: up and back
# over the ear, down behind it and forward under it, the curl a cone that
# opens outward as it comes down (the top just over the crown, the lower half
# flaring out), the tip coming up and out beside the cheek. Side panel for y and z, front and top panels for x; radius from
# the band's depth in the side panel.
HORN_PATH = [
    (0.030, 1.15, -0.800, 0.060),  # rooted deep in the skull: a base resting on the crown floated
    (0.050, 1.225, -0.780, 0.072),
    (0.095, 1.320, -0.738, 0.078),
    (0.155, 1.382, -0.660, 0.073),
    (0.215, 1.368, -0.575, 0.067),
    (0.235, 1.318, -0.505, 0.061),
    (0.252, 1.235, -0.468, 0.056),
    (0.268, 1.145, -0.472, 0.050),
    (0.284, 1.075, -0.512, 0.044),
    (0.302, 1.040, -0.572, 0.038),
    (0.322, 1.045, -0.635, 0.031),
    (0.346, 1.075, -0.688, 0.023),
    (0.376, 1.120, -0.722, 0.013),
]


RIDGE = 1.07  # how much fatter every other ring is: more read as stripes


def horns(m, level, side):
    """A ridged horn of five (far: four) sides, every other ring fatter and
    darker for the ridges, the tip smooth and paler."""
    s = np.array([side, 1.0, 1.0])
    P = np.array([s * np.array(p[:3]) for p in HORN_PATH])
    R = np.array([p[3] for p in HORN_PATH])
    per = 2 if level == 0 else 1
    pts = catmull(P, per)
    rad = np.interp(np.linspace(0, len(R) - 1, len(pts)), np.arange(len(R)), R)
    nr = len(pts)
    fr = transport(pts)
    sides = 5 if level == 0 else 4
    rings, cols = [], []
    for i, (p, (t, u, v)) in enumerate(zip(pts, fr)):
        f = i / (nr - 1)
        r = rad[i]
        ridged = 0.06 < f < 0.85
        if ridged and level == 0 and i % 2 == 1:
            r *= RIDGE
        rings.append(place(p, u, v, poly(sides, r, r, 0.3)))
        cols.append(HORN_TIP if f > 0.88 else (HORN_RIDGE if ridged and i % 2 == 1 else HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * 0.03)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.14, -0.33, 0.96, 0.05, 0.07, 0.07),      # top of the shoulder blade, inside the body
    (0.165, -0.40, 0.73, 0.08, 0.12, 0.12),     # shoulder
    (0.15, -0.35, 0.52, 0.065, 0.08, 0.075),    # elbow
    (0.13, -0.36, 0.39, 0.05, 0.055, 0.05),     # forearm
    (0.12, -0.36, 0.26, 0.042, 0.046, 0.042),   # knee
    (0.115, -0.36, 0.14, 0.031, 0.033, 0.031),  # cannon
    (0.115, -0.365, 0.06, 0.034, 0.040, 0.034),  # fetlock
    (0.115, -0.385, 0.0, 0.037, 0.054, 0.034),  # hoof
]


HIND = [
    (0.14, 0.36, 0.94, 0.06, 0.10, 0.10),       # hip
    (0.165, 0.40, 0.73, 0.08, 0.15, 0.16),      # haunch
    (0.165, 0.44, 0.54, 0.07, 0.10, 0.10),      # stifle
    (0.145, 0.52, 0.44, 0.053, 0.06, 0.066),    # gaskin
    (0.133, 0.595, 0.355, 0.042, 0.046, 0.05),  # hock, pointed behind
    (0.128, 0.60, 0.20, 0.030, 0.032, 0.032),   # cannon
    (0.128, 0.59, 0.07, 0.034, 0.040, 0.036),   # fetlock
    (0.128, 0.57, 0.0, 0.037, 0.054, 0.034),    # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = tuple(range(len(rows))) if level == 0 else (0, 1, 3, 4, 6, 7)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far fore steps back and the far hind forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.08, 0.9)) if fore else ((0.0, 1.0) if side < 0 else (-0.27, 0.9))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # hoof sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    sock = 0.40 if fore else 0.42  # dark grey-brown below the elbow and the stifle

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.05:
            return HOOF
        lower = mix(LEG, LEG_SHADE, 0.5 * smooth(0.20, 0.05, c[1]))
        upper = mix(COAT_SHADE, COAT, smooth(0.45, 0.70, c[1]))
        if not fore and c[1] > 0.6 and c[2] > 0.50:
            upper = mix(upper, WHITE, 0.8)  # the rump patch runs down the back of the thigh
        col = mix(lower, upper, smooth(sock - 0.06, sock + 0.06, c[1]))
        return mix(col, body_colour(c), smooth(0.64, 0.72, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """A short dark tail hanging from inside the rump patch."""
    path = [np.array(p) for p in [(0, 0.955, 0.50), (0, 0.95, 0.565), (0, 0.885, 0.59), (0, 0.81, 0.588)]]
    fr = path_frames(path, flip_up=False)
    ws = (0.045, 0.05, 0.045, 0.028)
    rings = [place(p, u, v, poly(5, w, w * 0.7, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, ws)]
    skin(m, rings, lambda *_: TAIL, start="flat", end=(0, 0.785, 0.582), organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.00, -0.52])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.00, 1.18, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bighorn.json): bone, parent, joint in
# metres on the rest pose (standing square, head forward), and how far past
# the joint the surface blends from the parent's turn into the bone's own
# (game metres, on the scaled model). The rig has no ear, horn or tail bones:
# ears and horns ride the head and the tail the body.
BONES = [
    ("body", None, (0.0, 0.72, 0.0), 0.0),
    ("neck", "body", (0.0, 0.70, -0.25), 0.25),  # low in the chest, so the 1.3 rad graze turn lands the head before the fore hooves
    ("head", "neck", (0.0, 1.16, -0.70), 0.07),
    ("leg_fl", "body", (-0.16, 0.70, -0.39), 0.14),
    ("leg_fl_low", "leg_fl", (-0.12, 0.26, -0.36), 0.06),
    ("leg_fr", "body", (0.16, 0.70, -0.39), 0.14),
    ("leg_fr_low", "leg_fr", (0.12, 0.26, -0.36), 0.06),
    ("leg_hl", "body", (-0.17, 0.70, 0.38), 0.14),
    ("leg_hl_low", "leg_hl", (-0.133, 0.355, 0.595), 0.06),
    ("leg_hr", "body", (0.17, 0.70, 0.38), 0.14),
    ("leg_hr_low", "leg_hr", (0.133, 0.355, 0.595), 0.06),
]

FEED = {"feed_head": -0.1, "feed_crouch": 0.06}


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
    m.tag = "head:rigid"
    for side in (-1, 1):
        horns(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "body"
    tail(m, level)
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

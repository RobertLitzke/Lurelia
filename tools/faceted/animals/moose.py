"""Bull moose, traced from refs/moose_sheet.jpg (the user's four-view sheet).

Started from the bull elk (elk.py) with the cow elk's eye and ear code and
organic facets. Traced at 3.1 m nose to rump. The side panel's pale lower legs
are the backdrop's colour, so its mask (refs/moose_side_mask.png) was cut by
flood-filling the backdrop up to the painted outline strokes. Palmate antlers:
a thin lens plate per side with short tines on its rim, a brow palm forward.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "moose"
TITLE = "Bull moose"
GAME_CREATURE = "moose"  # the library creature compare.py sets it against (like: elk, scale 1.15)
HEAD_FOCUS = (0.0, 1.62, -1.60)  # where views.py and compare.py aim their head shots
SCALE = 1.0  # final size is set in sizes.json
REFS = {
    "side": dict(image="refs/moose_sheet.jpg", crop=(1060, 50, 1760, 570), mask="refs/moose_side_mask.png",
                 nose_px=25, rump_px=660, ground_px=517, nose_z=-1.95, length=3.1),
    "top": dict(image="refs/moose_sheet.jpg", crop=(150, 640, 870, 1040), bg="sat", nose_px=15, rump_px=692,
                mid_px=211, nose_z=-1.95, length=3.1),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0

COAT = rgb(92, 72, 58)
COAT_TOP = rgb(112, 92, 78)
COAT_DARK = rgb(52, 40, 33)
MANE = rgb(66, 52, 42)
FACE = rgb(98, 76, 60)
MUZZLE = rgb(118, 94, 76)
NOSE_PAD = rgb(58, 43, 34)
NOSE = rgb(24, 19, 16)
LEG_UP = rgb(86, 72, 61)
LEG = rgb(168, 152, 128)
HOOF = rgb(64, 55, 48)
RUMP = rgb(78, 60, 48)
ANT_BASE = rgb(128, 102, 74)
ANT_MID = rgb(196, 172, 136)
ANT_TIP = rgb(226, 212, 182)
EAR_IN = rgb(62, 46, 37)
BELL = rgb(72, 56, 44)  # the neck's dark brown (side panel median)
BELL_TIP = rgb(104, 84, 66)  # lighter hair tips

# ------------------------------------------------------------------ body

BODY = [  # z, top, bottom, half-width, keel: side columns at 3.1 m, widths from the top and front panels
    (-0.88, 1.76, 1.05, 0.17, 0.45),  # brisket
    (-0.78, 1.90, 0.93, 0.27, 0.30),
    (-0.62, 1.96, 0.87, 0.35, 0.28),  # under the shoulder mass, the hump
    (-0.42, 1.97, 0.88, 0.38, 0.34),
    (-0.22, 1.90, 0.89, 0.41, 0.42),  # the crease behind the shoulder
    (0.00, 1.82, 0.86, 0.45, 0.52),   # ribcage, full
    (0.20, 1.81, 0.86, 0.46, 0.55),
    (0.45, 1.82, 0.89, 0.37, 0.50),   # flank hollow
    (0.66, 1.85, 0.98, 0.38, 0.45),   # under the haunch mass
    (0.86, 1.78, 1.08, 0.35, 0.42),
    (1.01, 1.69, 1.22, 0.28, 0.42),
    (1.11, 1.58, 1.38, 0.13, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: flat back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.55, 1.90, c[1]))
    col = mix(col, COAT_DARK, 0.8 * smooth(1.20, 0.92, c[1]))
    zb = -0.68 - (1.90 - c[1]) * 0.22
    return mix(col, mix(MANE, COAT, 0.4), smooth(zb + 0.08, zb - 0.08, c[2]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.42, -0.96), end=(0, 1.48, 1.15), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view
    (-0.78, 1.93, 0.98, 0.31),
    (-0.95, 1.94, 1.08, 0.28),
    (-1.10, 1.91, 1.17, 0.24),
    (-1.24, 1.87, 1.26, 0.19),
    (-1.36, 1.80, 1.36, 0.145),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in (0, 2, 3, 4)]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(MANE, COAT, smooth(1.30, 1.70, c[1]))
        col = mix(col, COAT_TOP, 0.5 * smooth(1.75, 1.95, c[1]))
        return mix(col, mix(MANE, FACE, 0.5), smooth(-1.25, -1.40, c[2]))

    skin(m, rings, col, start="flat", end=(0, 1.60, -1.44), jitter=0.018 if level == 0 else 0.01, seed=1,
         organic=ORGANIC)


def bell(m, level):
    """The dewlap: a shaggy flap of hair hanging from the throat behind the jaw.
    Its rings are stars, points pushed alternately out and in, so it reads as
    locks rather than a plate; the hair lightens toward the tip."""
    path = [np.array(p) for p in [(0, 1.33, -1.47), (0, 1.24, -1.455), (0, 1.15, -1.43), (0, 1.08, -1.41)]]
    fr = path_frames(path, lateral=X, flip_up=False)
    dims = [(0.055, 0.13), (0.05, 0.115), (0.04, 0.09), (0.03, 0.06)]
    n = 6 if level == 0 else 4
    rings = []
    for i, (p, (t, u, v), (w, d)) in enumerate(zip(path, fr, dims)):
        pts = [(x * (1.25 if (q + i) % 2 else 0.8), y * (1.15 if (q + i) % 2 else 0.85))
               for q, (x, y) in enumerate(poly(n, w, d, 0.3 * i))] if level == 0 else poly(n, w, d)
        rings.append(place(p, u, v, pts))

    def col(c, i, j):
        return mix(BELL, BELL_TIP, smooth(1.25, 1.02, c[1]) * (1.0 if j % 2 else 0.6))

    skin(m, rings, col, start="flat", end=(0, 1.01, -1.40), organic=0.5 * ORGANIC, seed=7)


HEAD_BACK = np.array([0.0, 1.60, -1.38])
HEAD_NOSE = np.array([0.0, 1.37, -1.965])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Heights
# measured square to the axis from the side panel, widths from the front panel.
HEAD = [
    (-0.04, (0.14, 0.19, 0.21, 0.85, 0.85)),
    (0.13, (0.165, 0.215, 0.23, 0.92, 1.02)),
    (0.27, (0.175, 0.21, 0.21, 1.00, 0.98)),
    (0.40, (0.17, 0.19, 0.18, 1.06, 0.90)),
    (0.54, (0.135, 0.165, 0.18, 0.90, 0.85)),
    (0.68, (0.115, 0.15, 0.19, 0.86, 0.80)),
    (0.81, (0.12, 0.14, 0.165, 0.88, 0.78)),
    (0.91, (0.125, 0.105, 0.125, 0.90, 0.76)),
    (0.98, (0.10, 0.06, 0.07, 0.90, 0.72)),
]

EYE_S = 0.40


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 5, 7, 8)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE_PAD
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.88 and 2 <= side_j <= 4:
            return mix(NOSE_PAD, NOSE, 0.4)  # the nostrils, painted
        low = 4 <= side_j <= half - 1 if level == 0 else 3 <= side_j <= half - 1
        base = mix(mix(MANE, FACE, 0.5), FACE, smooth(0.04, 0.16, s) if low else smooth(0.08, 0.30, s))
        base = mix(base, MUZZLE, smooth(0.55, 0.80, s))
        if s >= 0.75 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.55)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.12), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.2 + v * 0.1)  # the eye looks a little forward
        c0 = head_at(EYE_S) + v * (0.50 * a)
        c, n = surface_hit(HV, HT, c0 + look * 0.5, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.044, y * 0.027 - 0.006 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        # one closed skin: the lid band, then the eyeball as its end cap (a flat cap hid the eye)
        skin(m, [outer, lid], lambda c, i, j: NOSE * 0.8 if i >= 1 else FACE * 0.62, start="flat", end=ball)
    return t, u, v


def ear(m, level, side):
    """A big ear on the back corner of the skull, out, up and back (traced in
    world terms from the side, front and top panels)."""
    sx = -side  # side 1 is the left ear, at -x
    base = np.array([sx * 0.125, 1.78, -1.37])
    axis = unit(np.array([sx * 0.67, 0.47, 0.58]))
    fwd = np.array([0.0, 0.0, -1.0])
    across = unit(np.cross(axis, unit(fwd + UP * 0.3)))  # the ear's broad direction
    face = unit(np.cross(across, axis))  # its opening faces forward-out
    if face @ fwd < 0:
        face = -face
    L = 0.36
    rows = [(-0.30, 0.035, 0.03), (0.0, 0.06, 0.045), (0.30, 0.125, 0.05), (0.60, 0.115, 0.04), (0.86, 0.05, 0.025)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and i >= 2 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).

FORE = [
    (0.22, -0.55, 1.85, 0.05, 0.10, 0.10),    # top of the shoulder blade
    (0.25, -0.66, 1.50, 0.12, 0.25, 0.20),    # shoulder mass
    (0.255, -0.72, 1.20, 0.115, 0.17, 0.20),    # point of the shoulder, upper arm
    (0.24, -0.60, 0.95, 0.12, 0.13, 0.16),    # elbow
    (0.22, -0.60, 0.74, 0.095, 0.10, 0.10),   # forearm
    (0.21, -0.60, 0.48, 0.065, 0.065, 0.06),  # knee
    (0.21, -0.60, 0.30, 0.05, 0.05, 0.05),    # cannon
    (0.21, -0.62, 0.12, 0.055, 0.06, 0.055),  # fetlock
    (0.21, -0.65, 0.05, 0.05, 0.06, 0.045),   # pastern
    (0.21, -0.69, 0.0, 0.065, 0.10, 0.05),    # hoof
]

HIND = [
    (0.20, 0.72, 1.80, 0.06, 0.18, 0.18),     # hip
    (0.26, 0.82, 1.45, 0.13, 0.28, 0.25),     # haunch
    (0.265, 0.88, 1.15, 0.12, 0.27, 0.24),     # thigh
    (0.25, 0.96, 0.90, 0.11, 0.15, 0.15),     # stifle
    (0.22, 1.02, 0.72, 0.09, 0.11, 0.13),     # gaskin
    (0.21, 1.08, 0.55, 0.06, 0.06, 0.09),     # hock, pointed behind
    (0.21, 1.10, 0.42, 0.055, 0.06, 0.065),
    (0.21, 1.10, 0.22, 0.05, 0.06, 0.06),     # cannon
    (0.21, 1.08, 0.12, 0.058, 0.07, 0.06),    # fetlock
    (0.21, 1.05, 0.05, 0.05, 0.06, 0.045),
    (0.21, 1.02, 0.0, 0.065, 0.10, 0.05),     # hoof
]

LEG_SIDES = 6


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 2, 3, 4, 5, 6, 7, 9) if fore else (0, 1, 2, 3, 4, 5, 7, 8, 10)
        rows = [rows[i] for i in keep]
    # stride from the hip, as in the painting: the far fore a step back, the far hind forward
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.17, 1.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.45, 1.6))
    if rest:  # standing square, for the game's rig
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
        if y <= 0.001:  # hoof sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return HOOF
        body_c = body_colour(np.array([c[0], max(c[1], 1.15), c[2]]))
        knee = 0.50 if fore else 0.56
        upper = mix(LEG_UP, body_c, smooth(0.80, 1.05, c[1]))
        return mix(LEG, upper, smooth(knee - 0.06, knee + 0.06, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 1.60, 1.02), (0, 1.56, 1.12), (0, 1.46, 1.16)]]  # rooted inside the rump
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, w * 0.8, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, (0.06, 0.055, 0.04))]
    skin(m, rings, lambda *_: RUMP, start="flat", end=(0, 1.36, 1.17), organic=ORGANIC)


# ------------------------------------------------------------------ antlers

# The right palm's outline (x > 0), from the side, front and top panels: root,
# the brow palm forward, the cleft, the main palm's rim up and back, its rear
# tip, and the lower edge back to the root.
PALM = [
    (0.40, 1.90, -1.50),
    (0.52, 1.97, -1.66),
    (0.72, 2.02, -1.60),
    (0.92, 2.07, -1.42),
    (0.99, 2.16, -1.28),
    (0.97, 2.30, -1.12),
    (0.86, 2.34, -0.98),
    (0.68, 2.36, -0.78),
    (0.60, 2.06, -0.98),
    (0.46, 1.93, -1.30),
]
# tines: from an outline point (or between two), direction, length, base radius
TINES = [
    (1, (0.05, 0.35, -1.0), 0.30, 0.036),   # brow tines, forward
    (2, (0.45, 0.50, -1.0), 0.26, 0.034),
    (4, (1.0, 0.45, -0.2), 0.15, 0.032),    # along the main palm's rim
    (4.5, (1.0, 0.9, 0.0), 0.16, 0.032),
    (5, (0.6, 1.0, 0.1), 0.16, 0.032),
    (5.5, (0.3, 1.0, 0.3), 0.15, 0.030),
    (6, (0.1, 1.0, 0.45), 0.15, 0.030),
    (6.5, (-0.1, 0.8, 0.8), 0.14, 0.028),
    (7, (0.0, 0.5, 1.0), 0.14, 0.028),
]


def plate(m, outline, th, col):
    """A thin lens plate: the rim, an inset ring on each face, a point in the middle of each."""
    P = np.array(outline, float)
    c = P.mean(0)
    _, _, vt = np.linalg.svd(P - c)
    n = vt[2]
    inner = c + (P - c) * 0.55
    skin(m, [inner - n * th, P, inner + n * th], col, start=c - n * th * 1.15, end=c + n * th * 1.15)


def antler(m, level, side):
    sx = -side  # side 1 is the left antler, at -x
    s = np.array([sx, 1.0, 1.0])
    # the beam from inside the skull out to the palm's root, nearly level (front panel)
    beam = [s * np.array(p) for p in [(0.06, 1.76, -1.45), (0.15, 1.84, -1.45), (0.28, 1.87, -1.45), (0.41, 1.91, -1.42)]]
    horn(m, beam, 0.055, 0.045, 5 if level == 0 else 4, 0.03, ANT_BASE, tip_from=0.9, mid_col=mix(ANT_BASE, ANT_MID, 0.5),
         tip_col=ANT_MID)
    # a burr where the antler leaves the skull
    fr = transport(beam)
    burr = [place(beam[1] + fr[1][0] * kk, fr[1][1], fr[1][2], poly(6 if level == 0 else 5, r, r, 0.2))
            for kk, r in ((-0.025, 0.055), (0.0, 0.072), (0.025, 0.06))]
    skin(m, burr, lambda *_: ANT_BASE, start="flat", end="flat")
    outline = [s * np.array(p) for p in PALM]
    if level == 0:  # a point in the middle of each edge of the main palm's rim rounds it
        dense = []
        for i in range(len(outline)):
            a, b = outline[i], outline[(i + 1) % len(outline)]
            dense += [a, (a + b) / 2] if 3 <= i <= 7 else [a]
        outline = dense
    centre = np.mean([s * np.array(p) for p in PALM], 0)

    def palm_col(c, *_):
        f = np.linalg.norm(c - beam[-1]) / 0.6
        return mix(ANT_MID, mix(ANT_MID, ANT_TIP, 0.5), smooth(0.3, 1.0, f))

    plate(m, outline, 0.022, palm_col)
    P = [s * np.array(p) for p in PALM]
    for at, d, L, r in (TINES if level == 0 else [TINES[i] for i in (0, 1, 2, 4, 6, 8)]):
        i = int(at)
        p0 = P[i] if at == i else (P[i] + P[(i + 1) % len(P)]) / 2
        p0 = p0 + (centre - p0) * 0.06  # rooted a little inside the rim
        d = unit(s * np.array(d))
        up = unit(UP - d * (UP @ d))
        n = 2
        pts = [p0 + d * L * (q / (n - 1)) * 0.82 + up * L * 0.10 * (q / (n - 1)) ** 2 for q in range(n)]
        horn(m, pts, r * 1.1, r * 0.6, 3, L * 0.18, ANT_MID, tip_from=0.4, mid_col=ANT_MID, tip_col=ANT_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and antlers) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.60, -0.85])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.55, 1.95, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig for the moose (library/creatures/deer.json, through elk): bone,
# parent, joint in metres on the rest pose, blend distance. Ear joints are
# worked out in build().
BONES = [
    ("body", None, (0.0, 1.40, 0.10), 0.0),
    ("neck", "body", (0.0, 1.15, -0.60), 0.60),  # low in the chest: a long lever to the grass
    ("head", "neck", (0.0, 1.66, -1.36), 0.10),
    ("ear_l", "head", None, 0.06),
    ("ear_r", "head", None, 0.06),
    ("leg_fl", "body", (-0.26, 1.35, -0.68), 0.20),
    ("leg_fl_low", "leg_fl", (-0.21, 0.48, -0.60), 0.10),
    ("leg_fr", "body", (0.26, 1.35, -0.68), 0.20),
    ("leg_fr_low", "leg_fr", (0.21, 0.48, -0.60), 0.10),
    ("leg_hl", "body", (-0.27, 1.35, 0.84), 0.20),
    ("leg_hl_low", "leg_hl", (-0.21, 0.55, 1.08), 0.10),
    ("leg_hr", "body", (0.27, 1.35, 0.84), 0.20),
    ("leg_hr_low", "leg_hr", (0.21, 0.55, 1.08), 0.10),
    ("tail", "body", (0.0, 1.60, 1.04), 0.05),
]

FEED = {"feed_head": -0.25, "feed_crouch": 0.0, "feed_neck": 1.15}  # nose on the grass (lowest point 0.00 m, nose tip 0.05 m)


def build(level=0, head_turn=0.0, antlers=True, shape=None, rest=False):
    """rest: the pose the game's rig binds to (legs square under the body,
    head straight); otherwise the painting's stride."""
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    bell(m, level)  # on the head: it lies back along the throat when the head drops
    bases = {}
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"
        bases[m.tag] = ear(m, level, side)
    ne = m.nv
    m.tag = "head:rigid"
    if antlers:
        for side in (-1, 1):
            antler(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "tail"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, ne), antler=(ne, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) for b, _, j, _ in BONES if j is not None})
    JOINTS.update(bases)
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

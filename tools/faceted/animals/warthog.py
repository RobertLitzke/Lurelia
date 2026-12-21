"""Common warthog, traced from refs/warthog_sheet.jpg (the user's four-view sheet).

Built on the boar's code (boar.py): a long-legged grey-brown pig with a long
flat sloping face, a wide dark nose disc, big tusks curving out and up from
the upper lip, two pairs of facial warts (big ones under the eyes standing out
sideways, small ones on the snout), pointed ears at the back of the skull, a
long upright mane from the poll to mid-back, and a thin tail with a tuft.
Traced at 1.4 m nose to rump, 0.79 m at the withers (the mane to 0.91).

The warthog is `like: boar` in the library, so it takes the boar's rig: one
bone a leg, ear bones, a neck and a tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "warthog"
TITLE = "Warthog"
GAME_CREATURE = "warthog"
REFS = {
    "side": dict(image="refs/warthog_sheet.jpg", crop=(1040, 100, 1800, 590), nose_px=26, rump_px=713,
                 ground_px=469, nose_z=-0.868, length=1.4, bg="sat"),
    # widths only: the ears, warts and tusks widen the head
    "top": dict(image="refs/warthog_sheet.jpg", crop=(140, 730, 950, 990), nose_px=14, rump_px=678, mid_px=124,
                nose_z=-0.868, length=1.4, bg="sat"),
}
SCALE = 0.98  # set against the voxel warthog (the voxel boar at 1.05); see compare.py
HEAD_FOCUS = (0.0, 0.68 * SCALE, -0.62 * SCALE)

ORGANIC = 1.0

COAT = rgb(138, 110, 90)
COAT_TOP = rgb(166, 140, 116)
COAT_LOW = rgb(104, 84, 70)
BELLY = rgb(86, 70, 60)
CREST = rgb(98, 78, 62)        # the mane
CREST_LIGHT = rgb(132, 108, 86)
SHOULDER = rgb(156, 132, 110)
FACE = rgb(140, 113, 91)
BROW = rgb(170, 149, 126)
CHEEK = rgb(158, 134, 110)     # the pale jowl under the warts
SNOUT = rgb(164, 140, 116)
JAW = rgb(106, 84, 68)
WART = rgb(160, 134, 108)
PAD = rgb(128, 98, 84)         # the nose disc
PAD_SIDE = rgb(96, 74, 62)
EYE = rgb(20, 14, 10)
LEG = rgb(98, 80, 68)
HOOF = rgb(54, 45, 41)
TUSK = rgb(222, 210, 184)
TUSK_TIP = rgb(240, 232, 214)
EAR_IN = rgb(88, 62, 50)
TUFT = rgb(78, 62, 52)
ACCENTS = [PAD, EYE, HOOF, TUSK, TUSK_TIP]

# the sheet's browns a quarter of the way to grey: the warthog is a grey-brown pig
GREY = 0.25
for _n in ("COAT", "COAT_TOP", "COAT_LOW", "BELLY", "CREST", "CREST_LIGHT", "SHOULDER", "FACE", "BROW", "CHEEK",
           "SNOUT", "JAW", "WART", "LEG", "EAR_IN", "TUFT"):
    _c = globals()[_n]
    globals()[_n] = mix(_c, np.full(3, float(np.mean(_c))), GREY)


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel, crest): side columns between the legs, widths from the top panel
    (-0.46, 0.76, 0.49, 0.16, 0.35, 0.02),    # inside the neck
    (-0.40, 0.785, 0.41, 0.19, 0.35, 0.02),   # brisket
    (-0.31, 0.79, 0.36, 0.205, 0.40, 0.02),   # under the shoulder mass
    (-0.20, 0.785, 0.345, 0.215, 0.45, 0.02),
    (-0.10, 0.765, 0.34, 0.20, 0.50, 0.015),  # the crease behind the shoulder
    (0.00, 0.745, 0.325, 0.215, 0.56, 0.01),  # ribs
    (0.10, 0.75, 0.315, 0.22, 0.56, 0.005),
    (0.20, 0.77, 0.34, 0.195, 0.50, 0.0),     # flank hollow
    (0.30, 0.775, 0.385, 0.20, 0.45, 0.0),    # haunch
    (0.40, 0.745, 0.42, 0.19, 0.45, 0.0),
    (0.47, 0.70, 0.45, 0.16, 0.50, 0.0),
    (0.52, 0.63, 0.50, 0.10, 0.50, 0.0),
]


def section(top, bot, w, keel, crest, level):
    """Half-profile, spine to belly: a low ridge on the spine, a rounded barrel, a keel."""
    d = top - bot
    if level == 0:
        return [(0, top + crest), (0.22 * w, top - 0.03 * d), (0.80 * w, top - 0.15 * d), (w, top - 0.45 * d),
                (0.92 * w, top - 0.72 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top + crest), (0.75 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(0.62, 0.74, c[1]))
    col = mix(col, SHOULDER, smooth(-0.08, -0.30, c[2]) * smooth(0.50, 0.68, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.50, 0.40, c[1]))
    col = mix(col, BELLY, smooth(0.40, 0.34, c[1]))
    half = np.interp(c[2], [-0.5, -0.3, -0.1, 0.0, 0.1], [0.07, 0.06, 0.04, 0.02, 0.0])
    half = max(half, 1e-3)
    crest = smooth(half, half * 0.4, abs(c[0])) * smooth(0.70, 0.78, c[1])
    return mix(col, CREST, 0.7 * crest)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, cr, level))])
             for z, top, bot, w, k, cr in rows]
    skin(m, rings, body_colour, start=(0, 0.62, -0.50), end=(0, 0.57, 0.545), jitter=0.007 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, mane


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.36, 0.80, 0.44, 0.185),
    (-0.43, 0.80, 0.50, 0.16),
    (-0.50, 0.77, 0.55, 0.13),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.30, a * 0.86), (w, a * 0.15), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2) if level == 0 else (0, 2))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(COAT_LOW, COAT, smooth(0.55, 0.70, c[1]))
        return mix(col, CREST, 0.6 * smooth(0.07, 0.03, abs(c[0])) * smooth(0.74, 0.80, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.66, -0.54), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


# the top line the mane stands on (head, neck, then back), and the mane over it
CREST_LINE = [(-0.58, 0.79), (-0.52, 0.80), (-0.45, 0.80), (-0.36, 0.80), (-0.28, 0.79), (-0.20, 0.785),
              (-0.10, 0.765), (0.0, 0.745), (0.06, 0.745)]
MANE_ROWS = [  # z, height over the crest line, half-thickness at its root
    (-0.57, 0.08, 0.03),
    (-0.48, 0.13, 0.05),
    (-0.38, 0.135, 0.055),
    (-0.27, 0.105, 0.055),
    (-0.16, 0.075, 0.05),
    (-0.06, 0.045, 0.035),
    (0.04, 0.01, 0.015),
]


def crest_at(z):
    return float(np.interp(z, [p[0] for p in CREST_LINE], [p[1] for p in CREST_LINE]))


def mane(m, level):
    """An upright brush of bristles along the crest, the top ragged from slice to slice, swept back
    a little (each slice's top stands behind its root), the lower edge sunk in the skin."""
    zs = [r[0] for r in MANE_ROWS]
    n = 11 if level == 0 else 6
    rings = []
    for i, z in enumerate(np.linspace(MANE_ROWS[0][0], MANE_ROWS[-1][0], n)):
        h, t = (float(np.interp(z, zs, [r[k] for r in MANE_ROWS])) for k in (1, 2))
        if level == 0 and 0 < i < n - 1:
            h *= 1.0 if i % 2 == 0 else 0.7  # ragged top
        y0 = crest_at(z)
        back = 0.25 * h  # the bristles lean back
        half = [(0.0, y0 + h, back), (t * 0.35, y0 + h * 0.6, back * 0.6), (t, y0 + 0.004, 0.0),
                (t * 0.85, y0 - 0.04, 0.0), (0.0, y0 - 0.05, 0.0)]
        ring = [(x, y, z + dz) for x, y, dz in half] + [(-x, y, z + dz) for x, y, dz in reversed(half[1:-1])]
        rings.append(np.array(ring))

    def col(c, i, j):
        return mix(CREST, CREST_LIGHT, 0.6 if (i + j) % 3 == 0 else 0.0)

    skin(m, rings, col, start="flat", end="flat", jitter=0.003 if level == 0 else 0.0, seed=9, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 0.68, -0.47])
HEAD_NOSE = np.array([0.0, 0.51, -0.865])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, chin: a flat broad face over a deep jowl."""
    return [(0, a), (0.55 * w, 0.95 * a), (brow * w, 0.60 * a), (w, 0.05 * a), (0.96 * w, -0.45 * b),
            (jaw * w, -0.85 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths from the front panel at the side panel's scale.
HEAD = [
    (-0.12, (0.135, 0.13, 0.18, 0.90, 0.85)),
    (0.05, (0.145, 0.16, 0.18, 0.86, 0.85)),   # jowls under the ears
    (0.20, (0.135, 0.17, 0.13, 0.80, 0.82)),   # the eyes, on the face's corners
    (0.36, (0.115, 0.13, 0.095, 0.88, 0.85)),
    (0.54, (0.088, 0.086, 0.09, 0.95, 0.90)),
    (0.74, (0.074, 0.055, 0.085, 0.96, 0.94)),
    (0.92, (0.074, 0.036, 0.062, 0.98, 0.97)),  # the nose disc's rim
]


EYE_S = 0.155
EYE_UP = 0.112


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return PAD  # the disc's face
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)  # 0 top, 3 eye line, 6 chin
        if s >= 0.9:
            return PAD_SIDE
        if side_j >= 5:
            return JAW
        if side_j == 4 and 0.0 <= s < 0.5:
            return CHEEK
        if s >= 0.5:
            return SNOUT if side_j <= 2 else FACE
        if side_j <= 1:
            return BROW if s > 0.1 else mix(FACE, CREST, 0.4)
        return FACE

    skin(m, rings, col, start=head_at(-0.25), end=head_at(1.0) + fr[-1][0] * 0.004, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (prey: about 25 degrees)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.65 - t * 0.55 + v * 0.05)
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
            ring.append((x * 0.022, y * 0.014 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        skin(m, [outer, lid], lambda *_: FACE * 0.6)
        skin(m, [lid], lambda *_: EYE, end=ball)
    return HV, HT


def wart(m, level, HV, HT, side, at, out, r):
    """A faceted bump: a short cone seated where a ray from inside the head along `out` leaves the
    face, standing `out`'s length proud of it."""
    at = np.array(at) * np.array([side, 1, 1])
    out = np.array(out) * np.array([side, 1, 1])
    d = unit(out)
    hit, _ = surface_hit(HV, HT, at + d * 0.4, -d)
    base = at if hit is None else hit
    tip = base + out
    pts = [base - d * 0.025, base + d * 0.01, base + out * 0.55]
    fr = transport(pts)
    n = 5 if level == 0 else 4
    rings = [place(p, uu, vv, poly(n, w, w * 0.8, 0.3)) for p, (_, uu, vv), w in zip(pts, fr, (r * 0.8, r, r * 0.6))]
    if level:
        rings = [rings[0], rings[2]]
    skin(m, rings, lambda *_: WART, start="flat", end=tip)


WARTS = [  # a point inside the head, the wart out of the face (direction and length), base radius:
    # under the eyes standing out sideways to +-0.20 (front panel), small ones on the snout
    ((0.06, 0.705, -0.525), (0.085, -0.006, 0.03), 0.036),
    ((0.04, 0.626, -0.665), (0.034, 0.006, -0.004), 0.022),
]


EAR_BASE = np.array([0.10, 0.80, -0.475])
EAR_TIP = np.array([0.21, 0.915, -0.41])  # front panel: tips at +-0.21, 0.92 up; side: behind the eye


def ear(m, level, side):
    """Out, up and back from the back of the skull, pointed and broad, the hollow forward and out."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.35 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.02, 0.015), (0.10, 0.048, 0.022), (0.45, 0.050, 0.02), (0.80, 0.028, 0.012)]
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
        return EAR_IN if j in (0, 1, 2) and 0.08 < f < 0.95 else mix(FACE, CREST, 0.3)

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02)
    return base


TUSK_PATH = [(0.045, 0.528, -0.765), (0.095, 0.535, -0.768), (0.150, 0.565, -0.770), (0.188, 0.615, -0.765),
             (0.200, 0.660, -0.755), (0.188, 0.700, -0.742)]
TUSK_W = [0.022, 0.021, 0.018, 0.014, 0.010, 0.005]


def tusk(m, level, side):
    """A big curved cone out of the upper lip: out to the side, then up, the tip turning in."""
    s = np.array([side, 1.0, 1.0])
    pts, widths = TUSK_PATH, TUSK_W
    if level:
        pts, widths = [pts[i] for i in (0, 2, 3, 5)], [widths[i] for i in (0, 2, 3, 5)]
    pts = np.array([s * np.array(p) for p in pts])
    fr = transport(pts)
    rings = [place(p, u, v, poly(5 if level == 0 else 4, w, w)) for p, (t, u, v), w in zip(pts, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUSK_TIP if i >= n - 2 else TUSK, start="flat",
         end=pts[-1] + fr[-1][0] * 0.02)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.12, -0.28, 0.72, 0.065, 0.09, 0.09),    # top of the shoulder blade, inside the body
    (0.15, -0.28, 0.56, 0.085, 0.115, 0.11),   # shoulder mass
    (0.145, -0.265, 0.40, 0.07, 0.085, 0.085),  # upper arm, elbow
    (0.125, -0.27, 0.27, 0.05, 0.055, 0.058),  # forearm
    (0.115, -0.275, 0.17, 0.04, 0.042, 0.042),  # knee
    (0.11, -0.28, 0.09, 0.034, 0.034, 0.034),  # cannon
    (0.11, -0.29, 0.035, 0.038, 0.044, 0.038),  # pastern
    (0.11, -0.31, 0.0, 0.043, 0.052, 0.034),   # hoof
]


HIND = [
    (0.12, 0.38, 0.70, 0.065, 0.11, 0.11),     # hip, inside the body
    (0.14, 0.37, 0.52, 0.085, 0.14, 0.125),    # haunch
    (0.14, 0.42, 0.36, 0.068, 0.09, 0.08),     # stifle, gaskin
    (0.125, 0.455, 0.22, 0.043, 0.04, 0.045),  # hock
    (0.115, 0.45, 0.12, 0.034, 0.033, 0.033),  # cannon
    (0.115, 0.435, 0.04, 0.038, 0.044, 0.038),  # pastern
    (0.115, 0.415, 0.0, 0.043, 0.052, 0.034),  # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = range(len(rows))
    else:
        keep = (0, 1, 3, 5, 7) if fore else (0, 1, 2, 4, 6)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.07, 1.3)) if fore else ((0.0, 1.0) if side < 0 else (-0.18, 1.2))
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
        if i >= n - 2 and c[1] < 0.045:
            return HOOF
        return mix(LEG, body_colour(c), smooth(0.33, 0.48, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the haunch to a dark tuft."""
    path = [(0, 0.67, 0.47), (0, 0.65, 0.535), (0, 0.57, 0.56), (0, 0.47, 0.568), (0, 0.39, 0.575),
            (0, 0.33, 0.58)]
    widths = (0.03, 0.016, 0.012, 0.011, 0.026, 0.02)
    if level:
        path, widths = [path[i] for i in (0, 1, 3, 4)], [widths[i] for i in (0, 1, 3, 4)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 3 else mix(COAT, CREST, 0.5), start="flat", end=(0, 0.27, 0.585),
         organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.68, -0.34])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.36, -0.48, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The boar's rig (library/creatures/boar.json), which the warthog takes through `like`.
BONES = [
    ("body", None, (0.0, 0.58, 0.0), 0.0),
    ("neck", "body", (0.0, 0.58, -0.32), 0.18),
    ("head", "neck", (0.0, 0.70, -0.47), 0.07),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.15, 0.58, -0.27), 0.12),
    ("leg_fr", "body", (0.15, 0.58, -0.27), 0.12),
    ("leg_hl", "body", (-0.14, 0.60, 0.40), 0.12),
    ("leg_hr", "body", (0.14, 0.60, 0.40), 0.12),
    ("tail", "body", (0.0, 0.67, 0.50), 0.03),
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
    HV, HT = head(m, level)
    for side in (-1, 1):
        for at, out, r in WARTS:
            wart(m, level, HV, HT, side, at, out, r)
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # side 1 puts the ear at -x, the left
        ear(m, level, side)
    m.tag = "head:rigid"
    for side in (-1, 1):
        tusk(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}"
        leg(m, level, side, False, rest)
    m.tag = "tail"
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

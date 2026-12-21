"""Spotted hyena, traced from refs/hyena_sheet.jpeg (the user's four-view sheet).

Started from the wolf (wolf.py) for the canid-like head, with the rig, joint
names and feeding taken from the lion and sabretooth, since the game's hyena
is `like` the cougar and shares their rig. Traced at 1.30 m nose to rump: a
broad blunt muzzle, big round ears, a back that slopes from high shoulders
down to the rump, a short spiky mane along the neck and withers, thick fore
legs, and a short bushy tail, dark at the end. The spots are painted on by
position after the build (single dark facets, as the sheet paints them).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "spotted_hyena"
TITLE = "Spotted hyena"
GAME_CREATURE = "spotted_hyena"
# Traced at a large real hyena's length (1.30 m nose to rump), where the
# sheet's leggy animal stands 0.92 m at the withers (a real one is about
# 0.80). The voxel hyena (the cougar's voxels at 0.95) is 1.29 m nose to rump
# but only 0.75 m at the back: 0.9 splits the difference (1.17 m long, 0.83 m
# at the withers, the ear tips where its ears are).
SCALE = 0.90
HEAD_FOCUS = tuple(np.array([0.0, 0.84, -0.66]) * SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/hyena_sheet.jpeg", crop=(1480, 100, 2420, 790), nose_px=25, rump_px=845,
                 ground_px=673, nose_z=-0.80, length=1.30, bg="sat"),
    "top": dict(image="refs/hyena_sheet.jpeg", crop=(190, 1000, 1250, 1320), nose_px=27, rump_px=858,
                mid_px=154, nose_z=-0.80, length=1.30, bg="sat"),
}

COAT = rgb(190, 154, 104)      # sandy sides (sampled from the flank between spots)
COAT_TOP = rgb(178, 128, 78)   # the tawny back and mane
BELLY = rgb(196, 178, 142)     # the pale greyish belly and inner legs
CREAM = rgb(212, 194, 156)     # throat and chest, the pale cheeks
SPOT = rgb(92, 66, 44)
FACE = rgb(188, 150, 102)
MUZZLE = rgb(96, 80, 66)       # the dark muzzle, up to the eyes
LEG = rgb(132, 106, 80)        # grey-brown lower legs
PAW = rgb(98, 80, 64)
TAIL_END = rgb(50, 40, 32)
EAR_IN = rgb(64, 46, 34)
NOSE = rgb(34, 30, 28)
LID = rgb(40, 30, 24)
EYE = rgb(14, 11, 9)
ACCENTS = [NOSE, LID, EYE, TAIL_END]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the side view's back and belly lines, widths from the top view
    (-0.47, 0.84, 0.64, 0.090, 0.45),  # brisket, inside the neck
    (-0.42, 0.905, 0.54, 0.130, 0.34),
    (-0.35, 0.905, 0.46, 0.150, 0.30),  # under the shoulder mass
    (-0.27, 0.88, 0.42, 0.158, 0.32),
    (-0.19, 0.86, 0.405, 0.160, 0.36),  # the crease behind the shoulder
    (-0.09, 0.835, 0.395, 0.172, 0.46),  # ribs, full
    (0.01, 0.81, 0.385, 0.178, 0.50),
    (0.18, 0.79, 0.42, 0.150, 0.45),  # flank hollow, the belly tucked up
    (0.26, 0.77, 0.45, 0.170, 0.45),  # the haunch: the body fills it
    (0.34, 0.745, 0.47, 0.172, 0.45),
    (0.41, 0.70, 0.49, 0.150, 0.48),
    (0.47, 0.635, 0.52, 0.095, 0.52),
]


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.52 * w, top - 0.05 * d), (0.90 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    belly = np.interp(z, [-0.4, 0.0, 0.4], [0.50, 0.44, 0.52])
    col = mix(BELLY, COAT, smooth(belly, belly + 0.12, y))
    col = mix(col, COAT_TOP, smooth(0.74, 0.86, y) * smooth(0.40, 0.10, z))  # the tawny withers and back
    return mix(col, CREAM, smooth(-0.38, -0.46, z) * smooth(0.82, 0.62, y))  # the pale chest


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 4, 6, 7, 9, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.74, -0.49), end=(0, 0.58, 0.50), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ the mane: a spiky crest


# The surface line under the crest (z, y) and each spike's height over it:
# tall over the neck and withers, dying out along the back.
CREST_LINE = [(-0.54, 0.915), (-0.49, 0.93), (-0.44, 0.925), (-0.38, 0.915), (-0.30, 0.895), (-0.20, 0.865),
              (-0.10, 0.84), (-0.02, 0.815)]


def crest_y(z):
    zs, ys = zip(*CREST_LINE)
    return float(np.interp(z, zs, ys))


def crest(m, level, z0, z1, n):
    """A thin lens strip standing on the spine, its top a saw edge: the
    sheet's short shaggy mane, from behind the ears along the withers."""
    rings = []
    for q in range(n):
        z = z0 + (z1 - z0) * q / (n - 1)
        y = crest_y(z)
        fade = smooth(-0.02, -0.30, z)  # tall over the neck and withers, low along the back
        tall = (0.050 if q % 2 == 0 else 0.018) * (0.35 + 0.65 * fade)
        th = 0.016 * (0.5 + 0.5 * fade)
        rings.append(np.array([(0.0, y + tall, z), (th, y - 0.012, z), (0.0, y - 0.03, z), (-th, y - 0.012, z)]))

    def col(c, *_):
        up = c[1] - crest_y(c[2])
        return mix(COAT_TOP, mix(COAT_TOP, SPOT, 0.45), smooth(0.0, 0.03, up))

    skin(m, rings, col, start=(0.0, crest_y(z0) - 0.01, z0 - 0.02), end=(0.0, crest_y(z1) - 0.01, z1 + 0.02))


def crest_neck(m, level):
    crest(m, level, -0.545, -0.37, 4 if level == 0 else 3)


def crest_back(m, level):
    crest(m, level, -0.39, -0.06, 7 if level == 0 else 5)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices from the side view, from inside the shoulders
    (-0.34, 0.89, 0.52, 0.140),
    (-0.40, 0.91, 0.56, 0.135),
    (-0.49, 0.925, 0.66, 0.118),
    (-0.535, 0.905, 0.745, 0.098),  # into the back of the head
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3)]
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and 0 < i < len(rows) - 1:
            # shaggy sides, the pattern shifting each slice (small, or it spikes when the neck drops)
            half = [(x * (1 + 0.04 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    zs = [z for z, *_ in NECK][::-1]

    def col(c, *_):
        hi = np.interp(c[2], zs, [t for _, t, _, _ in NECK][::-1])
        lo = np.interp(c[2], zs, [b for _, _, b, _ in NECK][::-1])
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        col = mix(CREAM, COAT, smooth(0.18, 0.40, f))  # pale throat
        return mix(col, COAT_TOP, smooth(0.70, 0.92, f))

    skin(m, rings, col, start="flat", end=(0, 0.84, -0.56), jitter=0.006 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.86, -0.52])
HEAD_NOSE = np.array([0.0, 0.765, -0.80])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin (the wolf's)."""
    pts = [(0, a), (top * w, 0.98 * a), (brow * w + 0.5 * ruff, 0.82 * a), (w + 1.1 * ruff, 0.22 * a),
           (0.98 * w + 0.9 * ruff, -0.25 * b), (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b),
           (0.32 * w, -0.99 * b), (0, -b)]
    return [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]  # the seven-point profile at both levels (budget)


# s: half-width, above the axis, below it, brow, jaw, cheek bulge, flat top.
# Heights cast square to the axis from the side outline; the forehead's under
# the far ear, so it runs as a flat line from the brow to the crown. Widths
# from the top and front panels: heavy jaw muscles behind the eyes, a broad
# blunt muzzle that is deep below the axis to the end.
HEAD = [
    (0.00, (0.100, 0.075, 0.130, 0.92, 1.04, 0.000, 0.55)),
    (0.14, (0.120, 0.082, 0.135, 0.90, 1.06, 0.010, 0.56)),
    (0.28, (0.122, 0.087, 0.125, 0.94, 1.04, 0.012, 0.56)),
    (0.40, (0.108, 0.090, 0.108, 1.02, 0.98, 0.004, 0.52)),
    (0.50, (0.090, 0.086, 0.097, 1.02, 0.98, 0.0, 0.45)),
    (0.62, (0.074, 0.066, 0.092, 0.96, 1.00, 0.0, 0.42)),
    (0.75, (0.066, 0.046, 0.087, 0.92, 0.98, 0.0, 0.46)),
    (0.87, (0.059, 0.035, 0.070, 0.92, 0.94, 0.0, 0.50)),
    (0.96, (0.045, 0.026, 0.038, 0.92, 0.88, 0.0, 0.55)),
]
EYE_S = 0.46
EYE_UP = 0.030  # the eye's centre above the axis: 0.845 m up, as on the sheet
EYE_SIZE = (0.021, 0.0125)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8)]  # noqa
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h[:6], top=h[6], level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        f = (0, 2, 3, 4, 6, 7, 8)[side_j]
        if i >= len(rows) - 1:
            return NOSE if f <= 4 else MUZZLE  # the big nose pad on the muzzle's blunt end
        s = ss[max(i, 0)]
        if s >= 0.87 and f <= 2:
            return NOSE
        # the dark muzzle, from the nose back to the eyes, lowest along the lips
        dark = smooth(0.50, 0.66, s) if f <= 3 else smooth(0.40, 0.56, s)
        base = FACE if f <= 3 else mix(CREAM, FACE, 0.5)
        if f >= 6 and s < 0.5:
            base = mix(CREAM, FACE, 0.3)  # the pale throat under the jaw
        if f == 0 and s < 0.40:
            base = mix(FACE, COAT_TOP, 0.5)  # a tawny crown
        col = mix(base, MUZZLE, dark)
        if s >= 0.55 and f == 5 and j < half + 3:
            return mix(col, NOSE, 0.5)  # the mouth line
        return col

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: dark almonds, found by a ray in from the side, then turned forward
    # (a predator's eyes look ahead, 40 degrees off the side).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.75 + t * 0.62 + v * 0.06)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.55 + look * 0.45)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * EYE_SIZE[0], y * EYE_SIZE[1] - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0015, sink=0.001, depth=0.002)
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.005)
    return t, u, v


EAR_BASE = np.array([0.080, 0.915, -0.515])
EAR_TIP = np.array([0.140, 1.030, -0.540])


def ear(m, level, side):
    """A big round ear, cupped forward and a little out, dark inside with a pale rim."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.35 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.36, 0.030, 0.022), (0.0, 0.050, 0.024), (0.40, 0.062, 0.022), (0.76, 0.054, 0.018)]
    if level:
        rows = [rows[0], rows[1], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15, c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th, c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (1, 2) and 0.0 < f < 0.88:
            return EAR_IN  # dark inside
        if j in (0, 3) and f > 0.1:
            return mix(CREAM, FACE, 0.3)  # the pale rim
        return mix(FACE, COAT_TOP, 0.4)

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).


FORE = [
    (0.090, -0.31, 0.84, 0.030, 0.060, 0.060),   # top of the shoulder blade
    (0.130, -0.33, 0.70, 0.056, 0.110, 0.100),   # the shoulder mass
    (0.138, -0.35, 0.56, 0.055, 0.085, 0.085),   # point of the shoulder, upper arm
    (0.132, -0.27, 0.41, 0.050, 0.065, 0.075),   # elbow
    (0.120, -0.26, 0.28, 0.044, 0.050, 0.048),   # forearm
    (0.114, -0.265, 0.12, 0.040, 0.044, 0.042),  # wrist
    (0.114, -0.300, 0.026, 0.052, 0.074, 0.044),  # paw
    (0.114, -0.305, 0.0, 0.052, 0.078, 0.044),   # sole
]

HIND = [
    (0.080, 0.30, 0.74, 0.035, 0.070, 0.070),    # hip
    (0.122, 0.32, 0.63, 0.055, 0.130, 0.125),    # the haunch, inside the rump's outline
    (0.128, 0.31, 0.50, 0.055, 0.125, 0.105),    # thigh
    (0.122, 0.33, 0.38, 0.046, 0.080, 0.075),    # stifle
    (0.115, 0.40, 0.29, 0.038, 0.052, 0.058),    # gaskin, running down and back
    (0.110, 0.462, 0.21, 0.033, 0.040, 0.046),   # hock
    (0.108, 0.456, 0.10, 0.032, 0.036, 0.036),   # cannon
    (0.108, 0.445, 0.026, 0.046, 0.068, 0.042),  # paw
    (0.108, 0.440, 0.0, 0.046, 0.072, 0.042),    # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (1, 2, 3, 5, 6, 7) if fore else (1, 2, 4, 5, 7, 8)
        rows = [rows[i] for i in keep]
    else:
        rows = rows[1:]  # the leg starts at the shoulder or haunch mass, its top hidden in the body (budget)
    # the far legs (side 1) as painted: the fore a little back, the hind well forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.04, 0.80)) if fore else ((0.0, 1.0) if side < 0 else (-0.14, 0.66))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for q in range(sides):
            a = 2 * math.pi * q / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            front = (c[2] - path[-1][2]) < -0.05
            return mix(PAW, NOSE, 0.4) if front and c[1] < 0.02 and j % 2 else PAW  # toe lines on the front
        body_c = body_colour(np.array([c[0], max(c[1], 0.5), c[2]]))
        return mix(LEG, body_c, smooth(0.30, 0.55, c[1]))

    # the near leg's top is a cone up and in, hidden in the body: a lid just over the mass made a plate
    start = path[0] * np.array([0.85, 1.0, 1.0]) + np.array([0.0, 0.09, 0.03])
    skin(m, rings, col, start=start, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line from inside the rump, hanging down and back; half-width, half-depth (bushy toward the end)
    ((0.0, 0.66, 0.43), 0.034, 0.034),
    ((0.0, 0.635, 0.485), 0.034, 0.036),
    ((0.0, 0.56, 0.515), 0.040, 0.040),
    ((0.0, 0.46, 0.540), 0.052, 0.050),
    ((0.0, 0.37, 0.562), 0.056, 0.052),
]
TAIL_TIP = (0.0, 0.285, 0.590)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4)]
    path = [np.array(p) for p, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 5
    rings = []
    for q, (p, (t, u, v), (_, w, d)) in enumerate(zip(path, fr, rows)):
        pts = poly(sides, w, d, math.pi / 2)
        if level == 0 and q >= 2:  # shaggy
            pts = [(x * (1 + 0.12 * (1 if (q + r) % 2 else -1)), y) for r, (x, y) in enumerate(pts)]
        rings.append(place(p, u, v, pts))

    def col(c, *_):
        return mix(mix(COAT, COAT_TOP, 0.4), TAIL_END, smooth(0.56, 0.46, c[1]))

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ------------------------------------------------------------------ spots
# The coat's faces are 5-8 cm across, as big as the spots, so a dark face read
# as shading. Each spot is a small flat diamond (two triangles) lying a few mm
# over the part it is on, cast in from the side, as the fawn's spots are.


def _spot_grid():
    """(z, y) centres on the body's side: staggered rows from the belly up, jittered."""
    out = []
    for r, (yf, n0) in enumerate(((0.22, 0), (0.50, 1), (0.78, 0))):
        for q, z in enumerate(np.arange(-0.36 + 0.05 * n0, 0.42, 0.10)):
            top = np.interp(z, [b[0] for b in BODY], [b[1] for b in BODY])
            bot = np.interp(z, [b[0] for b in BODY], [b[2] for b in BODY])
            y = bot + (top - bot) * (0.30 + 0.62 * yf)
            h = np.array([z, y, r + 0.5])
            if hash3(h * 2.9 + 0.7) < -0.15:  # leave gaps, as the sheet does
                continue
            out.append((z + 0.035 * hash3(h * 5.1), y + 0.03 * hash3(h * 7.7 + 1.0)))
    return out


BODY_SPOTS = _spot_grid()
NECK_SPOTS = [(-0.43, 0.80), (-0.48, 0.73), (-0.39, 0.70)]
FORE_SPOTS = [(0.48, 0.0), (0.32, 0.02), (0.19, 0.01)]  # (y, z offset from the leg's line)
HIND_SPOTS = [(0.52, -0.04), (0.44, 0.06), (0.32, 0.02)]


def spots(m, centres, size=1.0, sides=(-1, 1)):
    """Diamonds cast onto the part just added (m.V[-1]) from outside along x."""
    PV, PT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    V, T, C = [], [], []
    for side in sides:
        for k, (z, y) in enumerate(centres):
            h = np.array([z * side, y, k + 0.3])
            c, n = surface_hit(PV, PT, np.array([0.6 * side, y, z]), np.array([-float(side), 0.0, 0.0]))
            if c is None:
                continue
            ang = 1.3 * hash3(h * 3.3)  # each blotch leans its own way
            a = unit(np.array([0.0, math.sin(ang), math.cos(ang)]) - n * (n @ np.array([0.0, math.sin(ang), math.cos(ang)])))
            bb = np.cross(n, a)
            L = (0.036 + 0.010 * hash3(h * 9.1)) * size
            W = (0.022 + 0.006 * hash3(h * 4.7)) * size
            c = c + n * 0.004
            i = len(V)
            V += [c + a * L, c + bb * W, c - a * L, c - bb * W]
            T += [(i, i + 1, i + 2), (i, i + 2, i + 3)]
            C += [SPOT, SPOT * 0.94]
    if T:
        m.add(V, T, C)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows toward the head, so it looks at something."""
    pivot = np.array([0.0, 0.80, -0.36])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.38, -0.52, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The cougar's rig (the lion's and sabretooth's), the joints moved to these
# tables, in metres at the traced size (build() applies SCALE). As on the
# wolf, the neck slopes forward, so its joint sits low in the chest front.
BONES = [
    ("body", None, (0.0, 0.70, 0.0), 0.0),
    ("neck", "body", (0.0, 0.50, -0.30), 0.16),
    ("head", "neck", (0.0, 0.85, -0.50), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.135, 0.70, -0.33), 0.12),
    ("leg_fl_low", "leg_fl", (-0.130, 0.40, -0.27), 0.07),
    ("leg_hl", "body", (-0.125, 0.70, 0.32), 0.12),
    ("leg_hl_low", "leg_hl", (-0.110, 0.22, 0.46), 0.06),
    ("leg_fr", "body", (0.135, 0.70, -0.33), 0.12),
    ("leg_fr_low", "leg_fr", (0.130, 0.40, -0.27), 0.07),
    ("leg_hr", "body", (0.125, 0.70, 0.32), 0.12),
    ("leg_hr_low", "leg_hr", (0.110, 0.22, 0.46), 0.06),
    ("tail", "body", (0.0, 0.66, 0.44), 0.05),
]
FEED = {"feed_head": -0.40, "feed_crouch": 0.06}


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("crest_back", "body", crest_back, ())]
    marks += [("neck", "neck+head", neck, ()), ("crest_neck", "neck+head", crest_neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        if name == "body":
            spots(m, BODY_SPOTS)
        elif name == "neck":
            spots(m, NECK_SPOTS, 0.9)
        elif name.startswith(("fore", "hind")) and (level == 0 or name.startswith("hind")):
            rows = FORE if name.startswith("fore") else HIND
            ys = [r[2] for r in rows][::-1]
            zs = [r[1] for r in rows][::-1]
            stride = 0.0 if rest or args[0] < 0 else (0.04 if args[1] else -0.14)
            top = 0.80 if args[1] else 0.66
            cs = [(np.interp(y, ys, zs) + dz + stride * max(0.0, 1 - y / top), y)
                  for y, dz in (FORE_SPOTS if args[1] else HIND_SPOTS)]
            spots(m, cs, 0.75, sides=(args[0],))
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

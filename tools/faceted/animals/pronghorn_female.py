"""Pronghorn doe, traced from refs/pronghorn_female_sheet.jpg (the user's four-view sheet).

Copied from the buck (pronghorn.py). Traced at 1.38 m nose to rump, 0.95 of
the buck, as the voxel doe is; her body and legs came out within a few cm of
his shrunk to that length, so those tables are his at 0.95 along the body,
the back 1.5 cm lower. Her own parts: a more upright neck, a head set 3 cm
back and 2 cm higher with a slimmer jaw, a brown (not black) patch at the
jaw's angle, and horns that are short dark nubs in front of the ears.
The juvenile (pronghorn_juvenile.py) is this model; the game draws it at
its juvenile scale.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "pronghorn_female"
TITLE = "Pronghorn doe"
GAME_CREATURE = "pronghorn_female"  # the library creature compare.py sets it against
SCALE = 1.15  # as the buck: 1.15 of the real size, toward the voxel size
HEAD_FOCUS = tuple(np.array([0.0, 1.00, -0.70]) * SCALE)  # where views.py and compare.py aim their head shots
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
# The corner backdrop cuts her side view cleanly; "fit" filled the legs in.
REFS = {
    "side": dict(image="refs/pronghorn_female_sheet.jpg", crop=(1100, 40, 1730, 572), nose_px=26, rump_px=598,
                 ground_px=527, nose_z=-0.86, length=1.38, floor_cut=512),
    "top": dict(image="refs/pronghorn_female_sheet.jpg", crop=(140, 740, 840, 960), nose_px=17, rump_px=665,
                mid_px=109, nose_z=-0.86, length=1.38, bg="rows", edge="top"),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(190, 130, 80)
COAT_TOP = rgb(204, 150, 100)
COAT_DARK = rgb(160, 102, 60)
WHITE = rgb(226, 214, 198)
BAND = rgb(246, 240, 230)  # the throat bands, brighter than the belly: her most distinctive marking
MANE = rgb(92, 56, 36)
FACE = rgb(186, 128, 78)
FACE_DARK = rgb(96, 70, 50)  # a brown bridge, darker on the buck
PATCH = rgb(122, 82, 55)  # the brown patch below the ear, at the jaw's angle (black on the buck)
NOSE_PAD = rgb(40, 33, 27)
NOSE = rgb(22, 18, 15)
LEG = rgb(188, 132, 84)
LEG_LOW = rgb(206, 170, 132)
HOOF = rgb(52, 44, 38)
HORN = rgb(40, 32, 26)
EAR_IN = rgb(232, 222, 206)


# ------------------------------------------------------------------ body


BODY = [  # the buck's rings at 0.95 along the body and across it, the back 1.5 cm lower
    (-0.445, 0.790, 0.590, 0.071, 0.45),  # brisket, further forward than the buck's
    (-0.39, 0.845, 0.540, 0.114, 0.30),
    (-0.309, 0.865, 0.490, 0.152, 0.28),  # under the shoulder mass
    (-0.109, 0.870, 0.460, 0.157, 0.42),  # the crease behind the shoulder
    (-0.005, 0.855, 0.455, 0.180, 0.52),  # ribcage, full
    (0.100, 0.855, 0.460, 0.190, 0.55),
    (0.204, 0.860, 0.490, 0.157, 0.50),  # flank hollow
    (0.304, 0.855, 0.550, 0.152, 0.45),  # under the haunch mass
    (0.480, 0.785, 0.610, 0.123, 0.42),
    (0.527, 0.725, 0.645, 0.067, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: flat back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def white_line(z):
    """Height of the white lower side's top edge along the body: up the
    flank between the legs, down in front of the haunch."""
    return float(np.interp(z, [-0.43, -0.34, -0.21, -0.095, 0.115, 0.21, 0.285], [0.70, 0.62, 0.66, 0.69, 0.69, 0.63, 0.52]))


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.78, 0.88, y))
    col = mix(col, COAT_DARK, 0.5 * smooth(0.25, 0.45, z) * smooth(0.80, 0.62, y))
    col = mix(col, WHITE, smooth(white_line(z) + 0.012, white_line(z) - 0.012, y))
    # the white rump patch, round the tail
    r = math.hypot((z - 0.55) / 0.19, (y - 0.72) / 0.13)
    col = mix(col, WHITE, smooth(1.05, 0.95, r))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.69, -0.465), end=(0, 0.68, 0.545), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view
    (-0.38, 0.865, 0.51, 0.145),
    (-0.45, 0.945, 0.52, 0.125),
    (-0.50, 1.025, 0.59, 0.105),
    (-0.54, 1.06, 0.665, 0.092),
    (-0.57, 1.07, 0.77, 0.082),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def throat_band(c):
    """The two white bands across the throat, running up and back on the
    neck's sides, read off the side panel."""
    x, y, z = c
    L = band_across(c)
    w = 0.0
    for lo, hi in BANDS:
        w = max(w, smooth(lo - 0.003, lo + 0.003, L) * smooth(hi + 0.003, hi - 0.003, L))
    return w


BANDS = ((0.03, 0.095), (0.125, 0.19))  # wider than the buck's, as the user asked
BAND_EDGES = [e for b in BANDS for e in b]


def band_across(c):
    """Distance across the bands, which run up and back on the neck."""
    x, y, z = c
    return (z + 0.575) * 0.92 - (y - 0.95) * 0.39 + 0.15 * abs(x)


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in (0, 1, 3, 4)]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        x, y, z = c
        mid = float(np.interp(z, [-0.57, -0.38], [0.94, 0.69]))  # the neck's middle height
        col = mix(COAT, COAT_TOP, 0.3)
        col = mix(col, MANE, smooth(0.035, 0.015, abs(x)) * smooth(mid + 0.09, mid + 0.13, y))  # mane along the crest
        low = smooth(mid + 0.05, mid + 0.01, y)  # throat and lower two thirds of the side
        col = mix(col, BAND, throat_band(c) * low)
        col = mix(col, WHITE, smooth(-0.44, -0.40, z) * smooth(0.70, 0.64, y))  # white chest
        return col

    # The bands are about as wide as the neck's faces, so a face coloured by
    # its centre ran them together. Cut the faces along each band's edges first.
    tmp = Model()
    skin(tmp, rings, col, start="flat", end=(0, 0.955, -0.61), jitter=0.008 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)
    V, T, _ = tmp.arrays()
    def shows(P):  # where the bands are painted: the throat and lower side
        mid = float(np.interp(P[2], [-0.57, -0.38], [0.94, 0.69]))
        return P[1] < mid + 0.06
    if level == 0:  # far away the bands are coloured by face, as before
        for lv in BAND_EDGES:
            V, T = split_at(V, T, band_across, lv, shows)
    tone = 0.03 + 0.06 * ORGANIC
    C = []
    for t in T:
        cen = V[t].mean(0)
        C.append(np.clip(col(cen) * (1 + tone * hash3(cen * 3.3)), 0, 1))
    m.add(V, T, C)


HEAD_BACK = np.array([0.0, 0.965, -0.575])


HEAD_NOSE = np.array([0.0, 0.905, -0.86])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Deep at the
# jaw's angle (s 0.19), brow ridge over the eye (s 0.40), a slim muzzle.


HEAD = [  # in metres, from the side view's columns and the front panel's half-widths
    (0.04, (0.085, 0.11, 0.12, 0.80, 0.75)),
    (0.19, (0.093, 0.115, 0.085, 0.92, 1.05)),
    (0.40, (0.093, 0.112, 0.06, 1.02, 0.90)),
    (0.52, (0.08, 0.10, 0.054, 0.90, 0.86)),
    (0.80, (0.055, 0.063, 0.049, 0.83, 0.76)),
    (0.91, (0.048, 0.044, 0.038, 0.86, 0.72)),
    (0.97, (0.036, 0.032, 0.03, 0.88, 0.70)),
]


EYE_S = 0.40


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    # the level-0 point each ring point stands for: top 0, bridge 1, brow 2,
    # eye line 3, cheek 4, lower cheek 5, jaw 6, lower jaw 7, chin 8
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE_PAD
        s = ss[max(i, 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.91 and p <= 3:
            return NOSE_PAD
        if p <= 1:  # the top: a tan forehead, a dark bridge down the muzzle
            return mix(FACE, FACE_DARK, smooth(0.30, 0.46, s))
        if p <= 3:  # the dark spreads down the sides toward the nose
            return mix(FACE, FACE_DARK, smooth(0.52, 0.70, s) if p == 2 else smooth(0.74, 0.86, s))
        if s < 0.25 and p >= 6 and throat_band(c) > 0.5:
            return BAND  # the upper throat band runs under the jaw
        if s < 0.22 and 4 <= p <= 6:
            return PATCH  # below the ear, at the jaw's angle
        if p == 6 and s >= 0.80:
            return mix(WHITE, NOSE, 0.6)  # the mouth line
        return mix(FACE, WHITE, smooth(0.24, 0.34, s))  # white cheek, muzzle and chin

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.005, jitter=0.0025 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.15 + v * 0.1)  # the eye looks a little forward
        c0 = head_at(EYE_S) + v * (0.40 * a)  # the lid's top edge stays under the brow row
        c, n = surface_hit(HV, HT, c0 + look * 0.3, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            # almond: pointed toward the nose, the front corner dropped
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.036, y * 0.024 - 0.004 * max(0.0, x)))  # a little larger than the buck's

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.002, depth=0.004)
        lid_col = FACE_DARK * 0.8
        skin(m, [outer, lid], lambda *_: lid_col)
        skin(m, [lid], lambda *_: NOSE * 0.8, end=ball)

    # Nostrils: slanted slits cut into the front corners of the nose pad.
    tn, un, vn = path_frames([head_at(0.94), head_at(0.99)])[0]
    for side in (-1, 1):
        c = head_at(0.972) + un * side * 0.018
        o = unit(un * side * 0.45 + tn * 0.9)
        along = unit(vn * 0.85 + un * side * 0.35)  # the slit runs up and back
        across = unit(np.cross(o, along))
        sl = [c + along * 0.014 * math.cos(q * 2 * math.pi / 5) + across * 0.006 * math.sin(q * 2 * math.pi / 5) + o * 0.002
              for q in range(5)]
        skin(m, [np.array(sl)], lambda *_: NOSE * 0.5, end=c + o * 0.0015)
    return t, u, v


def ear(m, level, side):
    t, u, v = path_frames([head_at(0.10), head_at(0.2)])[0]
    base = head_at(0.04) + u * side * 0.07 + v * 0.095
    # in world terms, traced: up, out to the side, a little back
    axis = unit(u * side * 0.55 + UP * 0.78 + np.array([0.0, 0.0, 0.25]))  # the doe's stand taller than the buck's
    across = unit(np.cross(axis, unit(t + v * 0.3)))  # the ear's broad direction
    face = unit(np.cross(across, axis))  # its opening faces forward-out
    if face @ (-t) < 0:
        face = -face
    L = 0.18
    rows = [(0.0, 0.028, 0.02), (0.42, 0.044, 0.02), (0.85, 0.02, 0.012)]  # broad leaves, broader than the buck's
    if level:
        rows = [rows[0], rows[2]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # a cupped section: the middle of the open face sits back
        rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))

    def col(c, i, j):
        if i >= len(rows) - 1:
            return FACE_DARK  # dark tips
        return EAR_IN if j in (0, 1) and i >= 1 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.095, -0.314, 0.815, 0.028, 0.048, 0.048),  # top of the shoulder blade
    (0.128, -0.352, 0.700, 0.067, 0.104, 0.095),  # shoulder mass
    (0.123, -0.361, 0.580, 0.057, 0.067, 0.085),  # point of the shoulder, upper arm
    (0.114, -0.304, 0.480, 0.048, 0.057, 0.057),  # elbow
    (0.103, -0.314, 0.260, 0.031, 0.030, 0.028),  # knee
    (0.100, -0.328, 0.060, 0.025, 0.028, 0.024),  # fetlock
    (0.100, -0.338, 0.030, 0.023, 0.028, 0.021),  # pastern
    (0.100, -0.347, 0.000, 0.026, 0.038, 0.028),  # hoof
]


HIND = [
    (0.085, 0.312, 0.825, 0.028, 0.076, 0.076),  # hip
    (0.123, 0.350, 0.700, 0.071, 0.142, 0.142),  # haunch
    (0.122, 0.341, 0.570, 0.062, 0.123, 0.114),  # thigh
    (0.106, 0.421, 0.380, 0.038, 0.071, 0.067),  # gaskin
    (0.100, 0.469, 0.320, 0.028, 0.038, 0.048),  # hock, pointed behind
    (0.100, 0.495, 0.070, 0.025, 0.033, 0.028),  # fetlock
    (0.100, 0.497, 0.030, 0.023, 0.028, 0.024),
    (0.100, 0.497, 0.000, 0.026, 0.043, 0.038),  # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 7) if fore else (0, 1, 2, 3, 4, 5, 7)
        rows = [rows[i] for i in keep]
    # stride from the hip, as in the painting: the far fore a little back, the far hind well forward
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.14, 0.9)) if fore else ((0.0, 1.0) if side < 0 else (-0.22, 0.85))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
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
        body_c = body_colour(np.array([c[0], max(c[1], 0.62), c[2]]))
        low = mix(LEG_LOW, LEG, smooth(0.10, 0.30, c[1]))
        return mix(low, body_c, smooth(0.40, 0.55, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 0.775, 0.485), (0, 0.75, 0.532)]]  # rooted inside the rump
    fr = path_frames(path)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, (0.032, 0.026))]
    skin(m, rings, lambda c, i, j: COAT if i >= 1 else WHITE, start="flat", end=(0, 0.665, 0.547), organic=ORGANIC)


# ------------------------------------------------------------------ horns


def blade(m, pts, sizes, sides, tip_len, col):
    """A tapered tube flattened side to side (sizes: front-to-back and side
    half-widths per point), closed in a point."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        fb = unit(np.array([0.0, 0.0, 1.0]) - t * t[2])  # front to back, across the horn
        lat = unit(np.cross(t, fb))
        rings.append(place(p, lat, fb, poly(sides, w, d, 0.0)))
    skin(m, rings, lambda c, i, j: col * (1.0 - 0.15 * i / len(pts)), start=pts[0] - fr[0][0] * 0.01,
         end=pts[-1] + fr[-1][0] * tip_len)


def horns(m, level, side):
    """The doe's horns: short dark nubs rising from the forehead in front
    of the ears, about 5 cm above the skin."""
    s = np.array([side, 1.0, 1.0])
    nub = [(0.04, 1.02, -0.665), (0.048, 1.07, -0.66), (0.052, 1.095, -0.652)]
    sizes = [(0.016, 0.012), (0.012, 0.009), (0.006, 0.005)]
    blade(m, [s * np.array(p) for p in nub], sizes, 4, 0.006, HORN)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.85, -0.40])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.85, 1.05, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/pronghorn.json): bone, parent, joint in
# metres on the rest pose (standing square, head forward), and how far past
# the joint the surface blends from the parent's turn into the bone's own.
# Ear joints are worked out in build(). The rig has no tail bone: the tail
# rides on the body.
BONES = [
    ("body", None, (0.0, 0.70, 0.05), 0.0),
    ("neck", "body", (0.0, 0.70, -0.31), 0.10),  # low and back, so the nose reaches the grass
    ("head", "neck", (0.0, 0.995, -0.565), 0.045),
    ("ear_l", "head", None, 0.03),
    ("ear_r", "head", None, 0.03),
    ("leg_fl", "body", (-0.124, 0.62, -0.352), 0.09),
    ("leg_fl_low", "leg_fl", (-0.103, 0.26, -0.314), 0.045),
    ("leg_fr", "body", (0.124, 0.62, -0.352), 0.09),
    ("leg_fr_low", "leg_fr", (0.103, 0.26, -0.314), 0.045),
    ("leg_hl", "body", (-0.124, 0.62, 0.35), 0.09),
    ("leg_hl_low", "leg_hl", (-0.10, 0.32, 0.469), 0.045),
    ("leg_hr", "body", (0.124, 0.62, 0.35), 0.09),
    ("leg_hr_low", "leg_hr", (0.10, 0.32, 0.469), 0.045),
]


def build(level=0, head_turn=0.0, antlers=True, shape=None, rest=False):
    sh = dict(SHAPE, **(shape or {}))
    if rest:  # the pose the game's rig binds to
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
    bases = {}
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # the head frame mirrors x: side 1 is the left (-x)
        bases[m.tag] = ear(m, level, side)
    ne = m.nv
    m.tag = "head:rigid"
    if antlers:  # the horns (the name keeps the shared build() signature)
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
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, ne), antler=(ne, n2), legs=(n2, len(V)))
    # body depth about the middle of the barrel
    V[:n0, 1] = 0.67 + (V[:n0, 1] - 0.67) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.30) + np.array([0, 0.10, 0])
    V[n1:ne] = head_xf(V[n1:ne])
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: head_xf(b) for k, b in bases.items()})
    a2 = head_xf(anchor)
    V[ne:n2] = a2 + (V[ne:n2] - anchor) * np.array([sh["rack_w"], sh["rack_h"], sh["rack_h"]])
    # move the head, the neck following by height
    off = np.array([0.0, sh["hy"], sh["hz"]])
    V[n1:n2] += off
    for i in range(n0, n1):
        V[i] += off * smooth(0.85, 1.05, V[i, 1])
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"], at=0.5)
    for k in JOINTS:
        JOINTS[k] = JOINTS[k] * SCALE
    return V * sh["scale"] * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

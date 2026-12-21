"""Saiga buck, traced from refs/saiga_sheet.jpg (the user's four-view sheet).

Started from the pronghorn (pronghorn.py): same parts and rig, the tables
traced from the side panel at 1.25 m nose to rump (0.79 m at the withers),
widths from the front panel, which is drawn at the side panel's scale. A short
thick neck, a deep barrel on short legs, a head whose nose droops into a
swollen proboscis, and ringed amber horns in a lyre.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "saiga"
TITLE = "Saiga"
GAME_CREATURE = "saiga"  # the library creature compare.py sets it against
# 1.15 of the real size, as the pronghorn: the voxel saiga is the voxel pronghorn at 0.9
SCALE = 1.15
HEAD_FOCUS = tuple(np.array([0.0, 0.80, -0.62]) * SCALE)  # where views.py and compare.py aim their head shots
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/saiga_sheet.jpg", crop=(1090, 40, 1720, 575), nose_px=27, rump_px=605,
                 ground_px=527, nose_z=-0.775, length=1.25, floor_cut=515, bg="rows"),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0

# The game's mesh file carries these graze numbers for the saiga alone (the
# rig is the pronghorn's, through `like`).
FEED = {"feed_head": -0.3, "feed_crouch": 0.06}


COAT = rgb(204, 158, 106)
COAT_TOP = rgb(222, 182, 132)
COAT_DARK = rgb(180, 132, 84)
WHITE = rgb(224, 212, 188)
FACE = rgb(190, 148, 100)
FACE_LIGHT = rgb(219, 187, 144)
FACE_DARK = rgb(150, 112, 76)
NOSE_PAD = rgb(120, 92, 68)
NOSE = rgb(30, 24, 20)
NOSE_TIP = rgb(222, 196, 160)  # the proboscis's front, pale as the sheets paint it round the nostrils
NOSTRIL = rgb(46, 34, 28)
LEG = rgb(186, 140, 92)
LEG_LOW = rgb(198, 156, 110)
HOOF = rgb(56, 48, 38)
HORN = rgb(176, 136, 92)
HORN_RIDGE = rgb(142, 104, 68)
HORN_TIP = rgb(96, 76, 58)
EAR_IN = rgb(120, 92, 70)


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (1.25 m nose to rump), widths from the front and top panels; they carve the muscle groups:
    (-0.47, 0.73, 0.54, 0.09, 0.45),    # brisket
    (-0.43, 0.765, 0.50, 0.135, 0.30),
    (-0.36, 0.78, 0.45, 0.165, 0.30),   # under the shoulder mass
    (-0.17, 0.79, 0.415, 0.17, 0.44),   # the crease behind the shoulder
    (-0.05, 0.78, 0.40, 0.195, 0.54),   # ribcage, full
    (0.07, 0.78, 0.40, 0.20, 0.56),
    (0.18, 0.785, 0.42, 0.175, 0.50),   # flank hollow
    (0.28, 0.785, 0.47, 0.17, 0.46),    # the body fills the haunch
    (0.42, 0.72, 0.52, 0.145, 0.42),
    (0.48, 0.64, 0.55, 0.07, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: flat back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def pale_line(z):
    """Height of the pale belly's top edge along the body."""
    return float(np.interp(z, [-0.47, -0.36, -0.10, 0.20, 0.40], [0.58, 0.50, 0.47, 0.47, 0.47]))


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.66, 0.78, y))
    col = mix(col, COAT_DARK, 0.45 * smooth(0.15, 0.40, z) * smooth(0.70, 0.52, y))
    col = mix(col, WHITE, smooth(pale_line(z) + 0.015, pale_line(z) - 0.015, y))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.63, -0.49), end=(0, 0.60, 0.50), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view
    (-0.38, 0.77, 0.47, 0.14),
    (-0.43, 0.795, 0.51, 0.125),
    (-0.47, 0.81, 0.555, 0.11),
    (-0.51, 0.815, 0.61, 0.095),
    (-0.55, 0.805, 0.665, 0.075),  # runs on into the head, under its back ring
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in (0, 1, 3, 4)]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        x, y, z = c
        mid = float(np.interp(z, [-0.55, -0.38], [0.74, 0.62]))  # the neck's middle height
        col = mix(COAT, COAT_TOP, 0.35 * smooth(mid, mid + 0.10, y))
        col = mix(col, WHITE, 0.8 * smooth(mid - 0.03, mid - 0.10, y))  # pale throat
        return col

    skin(m, rings, col, start="flat", end=(0, 0.75, -0.58), jitter=0.008 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.77, -0.53])


HEAD_NOSE = np.array([0.0, 0.595, -0.775])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Heights
# measured square to the axis on the side outline. A broad skull, the eyes on
# its corners (s 0.25), then the swollen proboscis, deepest below the axis
# where it droops over the mouth (s 0.7-0.85).
HEAD = [
    (0.04, (0.068, 0.082, 0.092, 0.80, 0.80)),
    (0.22, (0.085, 0.100, 0.090, 1.00, 0.92)),
    (0.40, (0.074, 0.098, 0.088, 0.92, 0.86)),
    (0.58, (0.060, 0.090, 0.078, 0.88, 0.84)),
    (0.76, (0.056, 0.074, 0.086, 0.90, 0.80)),
    (0.88, (0.054, 0.044, 0.074, 0.92, 0.76)),
    (0.97, (0.044, 0.018, 0.048, 0.92, 0.70)),
]


EYE_S = 0.22


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    # the level-0 point each ring point stands for: top 0, bridge 1, brow 2,
    # eye line 3, cheek 4, lower cheek 5, jaw 6, lower jaw 7, chin 8
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE_TIP  # the proboscis's pale front; the nostrils are seated on it below
        s = ss[max(i, 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.88 and p >= 7:
            return NOSE_PAD  # under the droop, round the mouth
        if s >= 0.88 and p >= 4:
            return mix(FACE_LIGHT, NOSE_TIP, 0.5)
        if p <= 1:  # a pale bridge down the proboscis
            return mix(FACE, FACE_LIGHT, smooth(0.30, 0.55, s))
        if p <= 3:
            return mix(FACE, FACE_LIGHT, 0.5 * smooth(0.40, 0.70, s))
        if p == 6 and 0.6 <= s < 0.88:
            return mix(FACE_DARK, NOSE, 0.4)  # the mouth line under the droop
        if p >= 7:
            return mix(FACE, WHITE, 0.6)  # pale chin and jaw
        return FACE

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.005, jitter=0.0025 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6
    for side in (-1, 1):
        # t points to the nose. The sheets' front panels show both eyes on the face's corners,
        # so the lens turns well forward of the side (it looked back, and barely showed head-on)
        look = unit(u * side * EYE_LOOK[0] + t * EYE_LOOK[1] + v * 0.1)
        c0 = head_at(EYE_S) + v * (0.40 * a)  # the lid's top edge stays under the brow row
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)  # a ray straight in from the side
        o = unit(n * EYE_TURN[0] + look * EYE_TURN[1])
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * EYE_SIZE[0], y * EYE_SIZE[1] - 0.003 * max(0.0, x)))

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.001, depth=0.003)
        # one closed dark lens: a separate sunk eyeball z-fought with its cap
        skin(m, [outer, lid], lambda c, i, j: NOSE * 0.6 if i >= 1 else mix(FACE_DARK, NOSE, 0.6),
             start="flat", end="flat")

    # Nostrils: two dark ovals on the proboscis's pale front, a pale septum between, cast
    # straight in from ahead as the front panels show them, seated as the eyes are.
    n_nos = 6 if level == 0 else 4
    tip = head_at(1.0)
    for side in (-1, 1):
        q = np.array([side * NOSTRIL_X, tip[1] + NOSTRIL_DY, tip[2] - 0.3])
        c, n = surface_hit(HV, HT, q, np.array([0.0, 0.0, 1.0]))
        if c is None:
            continue
        o = unit(n)
        tt = unit(X - o * (X @ o))  # across the face
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_nos) * NOSTRIL_R[0], math.sin(2 * math.pi * q / n_nos) * NOSTRIL_R[1])
                for q in range(n_nos)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0015, sink=0.001, depth=0.002)
        skin(m, [outer, lid], lambda c, i, j: NOSTRIL, start="flat", end="flat")
    return t, u, v


EYE_SIZE = (0.032, 0.021)  # the lid's half-length and half-height
EYE_LOOK = (0.55, 0.80)  # the eye's facing: side and forward shares
EYE_TURN = (0.4, 0.6)  # the face's normal and that facing, mixed
NOSTRIL_X = 0.022  # each nostril's centre off the midline (front panels: about 2.4 cm a side at the trace's scale)
NOSTRIL_DY = -0.012  # and its height against the proboscis's tip on the axis
NOSTRIL_R = (0.014, 0.012)


def ear(m, level, side):
    t, u, v = path_frames([head_at(0.10), head_at(0.2)])[0]
    base = head_at(0.08) + u * side * 0.05 + v * 0.06
    # in world terms, traced from the side and front panels: out, a little up, back
    axis = unit(u * side * 0.70 + UP * 0.50 + np.array([0.0, 0.0, 0.42]))
    across = unit(np.cross(axis, unit(t + v * 0.3)))  # the ear's broad direction
    face = unit(np.cross(across, axis))  # its opening faces forward-out
    if face @ (-t) < 0:
        face = -face
    L = 0.115
    # the first ring narrow and sunk inside the skull; a broad leaf
    rows = [(-0.34, 0.010, 0.010), (0.05, 0.026, 0.014), (0.45, 0.034, 0.016), (0.85, 0.018, 0.009)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and 0 < i < len(rows) - 1 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.09, -0.29, 0.74, 0.03, 0.05, 0.05),      # top of the shoulder blade
    (0.13, -0.33, 0.62, 0.055, 0.10, 0.09),     # shoulder mass
    (0.12, -0.33, 0.50, 0.055, 0.065, 0.08),    # point of the shoulder, upper arm
    (0.11, -0.275, 0.40, 0.045, 0.05, 0.055),   # elbow
    (0.10, -0.265, 0.23, 0.03, 0.032, 0.03),    # knee
    (0.095, -0.272, 0.06, 0.024, 0.026, 0.022), # fetlock
    (0.095, -0.28, 0.03, 0.022, 0.028, 0.02),   # pastern
    (0.095, -0.29, 0.0, 0.025, 0.036, 0.028),   # hoof
]


HIND = [
    (0.08, 0.32, 0.75, 0.03, 0.07, 0.07),       # hip
    (0.13, 0.35, 0.63, 0.06, 0.12, 0.12),       # haunch
    (0.118, 0.36, 0.52, 0.06, 0.11, 0.10),      # thigh
    (0.105, 0.40, 0.38, 0.04, 0.06, 0.06),      # gaskin
    (0.10, 0.44, 0.30, 0.03, 0.045, 0.05),      # hock, pointed behind
    (0.095, 0.455, 0.07, 0.023, 0.03, 0.025),   # fetlock
    (0.095, 0.455, 0.03, 0.022, 0.028, 0.022),
    (0.095, 0.455, 0.0, 0.025, 0.04, 0.033),    # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 7) if fore else (0, 1, 2, 3, 4, 5, 7)
        rows = [rows[i] for i in keep]
    # as in the painting: the far fore a little back, the far hind well forward
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.075, 0.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.19, 0.75))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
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
        body_c = body_colour(np.array([c[0], max(c[1], 0.52), c[2]]))
        low = mix(LEG_LOW, LEG, smooth(0.10, 0.30, c[1]))
        return mix(low, body_c, smooth(0.36, 0.48, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 0.64, 0.45), (0, 0.61, 0.495), (0, 0.55, 0.51)]]  # rooted inside the rump, hanging
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, (0.03, 0.026, 0.02))]
    skin(m, rings, lambda c, i, j: COAT if i < 1 else COAT_DARK, start="flat", end=(0, 0.52, 0.505), organic=ORGANIC)


# ------------------------------------------------------------------ horns


def horns(m, level, side):
    """An amber horn rising from the crown, out and up in a lyre, ringed with
    ridges over its lower two thirds, the smooth tip darker and turned in."""
    s = np.array([side, 1.0, 1.0])
    path = [(0.03, 0.80, -0.575), (0.045, 0.87, -0.582), (0.068, 0.94, -0.580), (0.088, 1.00, -0.572),
            (0.100, 1.05, -0.562), (0.098, 1.09, -0.552), (0.088, 1.115, -0.540)]
    pts = np.array(catmull([s * np.array(p) for p in path], 2 if level == 0 else 1))
    nr = len(pts)
    fr = transport(pts)
    rings = []
    cols = []
    for i, (p, (t, u, v)) in enumerate(zip(pts, fr)):
        f = i / (nr - 1)
        r = 0.026 * (1 - f) + 0.006 * f
        ridged = f < 0.68
        if ridged and level == 0 and i % 2 == 1:
            r *= 1.16  # a ridge
        rings.append(place(p, u, v, poly(5, r, r, 0.0)))
        cols.append(HORN_TIP if f > 0.8 else (HORN_RIDGE if ridged and i % 2 == 1 else HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.01,
         end=pts[-1] + fr[-1][0] * 0.012)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and horns) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.70, -0.38])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.68, 0.82, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (the pronghorn's, through library/creatures/saiga.json's `like`): bone, parent, joint in
# metres on the rest pose (standing square, head forward), and how far past
# the joint the surface blends from the parent's turn into the bone's own.
# Ear joints are worked out in build(). The rig has no tail bone: the tail
# rides on the body.
BONES = [
    ("body", None, (0.0, 0.60, 0.05), 0.0),
    ("neck", "body", (0.0, 0.50, -0.30), 0.12),  # low in the chest, so the nose reaches the grass
    ("head", "neck", (0.0, 0.77, -0.54), 0.045),
    ("ear_l", "head", None, 0.03),
    ("ear_r", "head", None, 0.03),
    ("leg_fl", "body", (-0.12, 0.54, -0.32), 0.08),
    ("leg_fl_low", "leg_fl", (-0.10, 0.23, -0.265), 0.04),
    ("leg_fr", "body", (0.12, 0.54, -0.32), 0.08),
    ("leg_fr_low", "leg_fr", (0.10, 0.23, -0.265), 0.04),
    ("leg_hl", "body", (-0.12, 0.55, 0.35), 0.08),
    ("leg_hl_low", "leg_hl", (-0.10, 0.30, 0.44), 0.04),
    ("leg_hr", "body", (0.12, 0.55, 0.35), 0.08),
    ("leg_hr_low", "leg_hr", (0.10, 0.30, 0.44), 0.04),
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
    V[:n0, 1] = 0.60 + (V[:n0, 1] - 0.60) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.15) + np.array([0, 0.06, 0])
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
        V[i] += off * smooth(0.68, 0.82, V[i, 1])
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

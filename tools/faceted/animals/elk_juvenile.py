"""Elk calf (the game's elk_juvenile), traced from refs/elk_juvenile_sheet.jpg.

Started from the cow (cow_elk.py): the same pose and parts, traced at the
cow's 2.9 m nose to rump since the game draws a juvenile at 0.62 of its
model. Against the cow: a deeper, wider head, bigger eyes and ears, a body
about 6% narrower, a lighter coat.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "elk_juvenile"
TITLE = "Elk calf"
GAME_CREATURE = "elk_juvenile"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.95, -1.45)  # where views.py and compare.py aim their head shots
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/elk_juvenile_sheet.jpg", crop=(1100, 150, 1700, 600), nose_px=48, rump_px=522,
                 ground_px=412, nose_z=-1.80, length=2.9, floor_cut=400),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(186, 120, 70)


COAT_TOP = rgb(210, 154, 100)


HIND_LEG = rgb(112, 76, 52)


COAT_DARK = rgb(136, 84, 50)


MANE = rgb(92, 60, 40)


FACE = rgb(168, 114, 74)


MUZZLE = rgb(158, 112, 80)


NOSE_PAD = rgb(54, 46, 42)


NOSE = rgb(26, 21, 19)


LEG = rgb(100, 66, 44)


HOOF = rgb(46, 38, 34)


RUMP = rgb(222, 190, 140)


ANT_BASE = rgb(108, 86, 60)


ANT_MID = rgb(186, 166, 130)


ANT_TIP = rgb(232, 222, 198)


EAR_IN = rgb(84, 56, 40)


# ------------------------------------------------------------------ helpers


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (2.9 m nose to rump), widths from the top view; they carve the muscle groups:
    (-0.95, 1.60, 1.17, 0.125, 0.45),  # brisket
    (-0.86, 1.74, 1.06, 0.2, 0.30),
    (-0.72, 1.79, 0.96, 0.255, 0.28),   # under the shoulder mass
    (-0.52, 1.80, 0.93, 0.285, 0.34),
    (-0.30, 1.79, 0.93, 0.295, 0.42),  # the crease behind the shoulder
    (-0.08, 1.74, 0.92, 0.335, 0.52),   # ribcage, full
    (0.14, 1.74, 0.91, 0.35, 0.55),
    (0.38, 1.77, 0.98, 0.285, 0.50),   # flank hollow
    (0.60, 1.80, 1.03, 0.28, 0.45),   # under the haunch mass
    (0.82, 1.74, 1.10, 0.27, 0.42),
    (0.98, 1.66, 1.22, 0.24, 0.42),
    (1.08, 1.56, 1.36, 0.125, 0.50),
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
    col = mix(COAT, COAT_TOP, smooth(1.52, 1.78, c[1]))
    col = mix(col, COAT_DARK, 0.8 * smooth(1.18, 0.94, c[1]))
    zb = -0.70 - (1.80 - c[1]) * 0.20
    return mix(col, MANE, smooth(zb + 0.07, zb - 0.07, c[2]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.38, -1.00), end=(0, 1.46, 1.12), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view
    (-0.78, 1.80, 0.98, 0.23),
    (-0.92, 1.91, 1.19, 0.2),
    (-1.03, 2.04, 1.26, 0.18),
    (-1.20, 2.17, 1.45, 0.16),
    (-1.29, 2.15, 1.68, 0.155),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in (NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]):
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(MANE, mix(MANE, COAT_DARK, 0.3), smooth(1.85, 2.15, c[1]))
        return mix(col, mix(MANE, FACE, 0.5), smooth(-1.16, -1.30, c[2]))

    skin(m, rings, col, start="flat", end=(0, 1.93, -1.37), jitter=0.018 if level == 0 else 0.01, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.98, -1.22])


HEAD_NOSE = np.array([0.0, 1.79, -1.80])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Deep at the
# jaw's angle (s 0.24), brow ridge over the eye (s 0.33), a muzzle swell.


HEAD = [  # in metres, from the side view's columns and the top view's half-widths
    (0.04, (0.175, 0.175, 0.20, 0.80, 0.75)),
    (0.19, (0.195, 0.225, 0.32, 0.92, 1.08)),
    (0.26, (0.197, 0.23, 0.26, 0.97, 0.95)),
    (0.32, (0.19, 0.215, 0.22, 0.99, 0.92)),
    (0.43, (0.16, 0.19, 0.195, 0.88, 0.88)),
    (0.56, (0.125, 0.15, 0.16, 0.84, 0.82)),
    (0.74, (0.105, 0.114, 0.14, 0.83, 0.77)),
    (0.91, (0.098, 0.07, 0.085, 0.86, 0.72)),
    (0.97, (0.07, 0.05, 0.055, 0.88, 0.70)),
]


EYE_S = 0.32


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
        if s >= 0.91 and side_j <= 1:
            return NOSE_PAD  # the top of the nose pad
        low = 4 <= side_j <= half - 1 if level == 0 else 3 <= side_j <= half - 1
        base = mix(mix(MANE, FACE, 0.5), FACE, smooth(0.04, 0.16, s) if low else smooth(0.08, 0.30, s))
        base = mix(base, MUZZLE, smooth(0.62, 0.86, s))
        if s >= 0.80 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.55)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.005 if level == 0 else 0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    # kit.seat_eye seats the lid on the head's surface: the cow's head is small
    # and curves fast under the eye, and the organic facets put ridges across it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.15 + v * 0.1)  # the eye looks a little forward
        c0 = head_at(EYE_S) + v * (0.40 * a)  # lower than the cow's: the big eye's top reached the brow ridge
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
            # almond: pointed toward the nose, the front corner dropped
            y *= 1.0 - 0.22 * max(0.0, x)  # a calf's eye is rounder
            ring.append((x * 0.068, y * 0.050 - 0.008 * max(0.0, x)))

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        lid_col = FACE * 0.62
        skin(m, [outer, lid], lambda *_: lid_col)
        skin(m, [lid], lambda *_: NOSE * 0.8, end=ball)

    # Nostrils: slanted slits cut into the front corners of the nose pad.
    tn, un, vn = path_frames([head_at(0.94), head_at(0.99)])[0]
    for side in (-1, 1):
        c = head_at(0.972) + un * side * 0.034
        o = unit(un * side * 0.45 + tn * 0.9)
        along = unit(vn * 0.85 + un * side * 0.35)  # the slit runs up and back
        across = unit(np.cross(o, along))
        sl = [c + along * 0.028 * math.cos(q * 2 * math.pi / 5) + across * 0.012 * math.sin(q * 2 * math.pi / 5) + o * 0.004
              for q in range(5)]
        skin(m, [np.array(sl)], lambda *_: NOSE * 0.5, end=c + o * 0.003)
    return t, u, v


def ear(m, level, side):
    t, u, v = path_frames([head_at(0.10), head_at(0.2)])[0]
    base = head_at(-0.06) + u * side * 0.11 + v * 0.13
    # in world terms, traced: out, up and back about 40 degrees from upright
    axis = unit(u * side * 0.62 + UP * 0.58 + np.array([0.0, 0.0, 0.48]))
    across = unit(np.cross(axis, unit(t + v * 0.3)))  # the ear's broad direction
    face = unit(np.cross(across, axis))  # its opening faces forward-out
    if face @ (-t) < 0:
        face = -face
    L = 0.41
    rows = [(0.0, 0.065, 0.045), (0.30, 0.14, 0.05), (0.60, 0.13, 0.04), (0.86, 0.06, 0.025)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # a cupped section: the middle of the open face sits back
        pts = [c + across * w, c + face * th * 0.2 - face * th * 0.9, c - across * w, c - face * th]
        pts[1] = c - face * th * 0.1 + face * th * 0.0
        pts = [c + across * w, c - face * th * 0.2, c - across * w, c - face * th]
        rings.append(np.array(pts))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and i >= 1 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.2, -0.55, 1.74, 0.045, 0.09, 0.09),   # top of the shoulder blade
    (0.225, -0.68, 1.40, 0.105, 0.22, 0.19),  # shoulder mass
    (0.215, -0.72, 1.14, 0.09, 0.15, 0.20),   # point of the shoulder, upper arm
    (0.195, -0.57, 0.92, 0.085, 0.12, 0.13),  # elbow
    (0.185, -0.56, 0.75, 0.075, 0.10, 0.10),   # forearm
    (0.18, -0.585, 0.44, 0.065, 0.06, 0.06),  # knee
    (0.18, -0.59, 0.32, 0.048, 0.055, 0.05),  # cannon
    (0.18, -0.62, 0.11, 0.05, 0.065, 0.055),  # fetlock
    (0.18, -0.64, 0.05, 0.045, 0.06, 0.045),  # pastern
    (0.18, -0.67, 0.0, 0.05, 0.075, 0.06),    # hoof
]


HIND = [
    (0.185, 0.70, 1.72, 0.05, 0.15, 0.15),    # hip
    (0.22, 0.78, 1.42, 0.115, 0.28, 0.30),    # haunch
    (0.215, 0.84, 1.12, 0.10, 0.26, 0.20),    # thigh
    (0.20, 0.94, 0.90, 0.08, 0.15, 0.11),     # stifle
    (0.19, 1.05, 0.74, 0.075, 0.14, 0.15),    # gaskin
    (0.175, 1.12, 0.56, 0.05, 0.08, 0.085),   # hock, pointed behind
    (0.175, 1.16, 0.22, 0.045, 0.06, 0.06),   # cannon
    (0.175, 1.15, 0.11, 0.05, 0.07, 0.065),   # fetlock
    (0.175, 1.135, 0.05, 0.045, 0.06, 0.05),
    (0.175, 1.125, 0.0, 0.05, 0.075, 0.07),   # hoof
]


LEG_SIDES = 6  # sides of a near leg ring; the ice elk calf uses 5 to pay for its spots


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 6, 7, 9) if fore else (0, 1, 2, 4, 5, 6, 7, 9)
        rows = [rows[i] for i in keep]
    # stride from the hip, as in the painting: the near hind leg forward, the far one back
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.31, 1.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.65, 1.7))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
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
        body_c = body_colour(np.array([c[0], max(c[1], 1.25), c[2]]))
        top = 0.90
        lower = LEG if fore else HIND_LEG
        return mix(lower, body_c, smooth(top - 0.12, top + 0.10, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 1.62, 0.98), (0, 1.58, 1.08), (0, 1.46, 1.13)]]  # rooted inside the rump
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, w * 0.8, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, (0.065, 0.06, 0.045))]
    skin(m, rings, lambda *_: RUMP, start="flat", end=(0, 1.32, 1.14), organic=ORGANIC)


# ------------------------------------------------------------------ antlers


def antler(m, level, side):
    s = np.array([side, 1.0, 1.0])
    t, u, v = path_frames([head_at(0.2), head_at(0.3)])[0]
    ped = head_at(0.18) + u * side * 0.09 + v * 0.24
    ctrl = [ped + s * np.array(p) for p in [
        (0.00, 0.00, 0.00),
        (0.14, 0.22, 0.08),
        (0.30, 0.42, 0.22),
        (0.45, 0.52, 0.42),
        (0.58, 0.58, 0.70),
        (0.66, 0.60, 0.98),
        (0.70, 0.57, 1.20),
    ]]
    beam = catmull(ctrl, 1)
    sides_b, sides_t = (5, 4) if level == 0 else (4, 4)
    # a burr where the antler leaves the skull
    fr = transport(beam)
    burr = [place(beam[0] + fr[0][0] * k, fr[0][1], fr[0][2], poly(sides_b + 1, r, r, 0.2))
            for k, r in ((-0.03, 0.055), (0.0, 0.078), (0.03, 0.072), (0.045, 0.06))]
    skin(m, burr, lambda *_: ANT_BASE, start="flat", end="flat")
    horn(m, beam, 0.075, 0.032, sides_b, 0.14, ANT_BASE, tip_from=0.6)
    cum = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(beam, axis=0), axis=1))])
    tines = [  # along the beam, direction, length, base radius
        (0.06, (0.15 * side, 0.50, -1.0), 0.50, 0.050),  # brow, forward over the face
        (0.30, (0.02 * side, 1.00, -0.20), 0.48, 0.046),
        (0.52, (0.0, 1.00, -0.10), 0.58, 0.046),          # royal
        (0.74, (-0.05 * side, 1.00, 0.0), 0.46, 0.042),
    ]
    for f, d, L, r in tines:
        at = np.array([np.interp(f * cum[-1], cum, beam[:, k]) for k in range(3)])
        d = unit(np.array(d))
        up = unit(UP - d * (UP @ d))
        n = 3 if level == 0 else 2
        pts = [at - d * r * 0.5 + d * L * (q / n) + up * L * 0.25 * (q / n) ** 2 for q in range(n)]
        horn(m, pts, r * 1.2, r * 0.55, 4 if level == 0 else 3, L * 0.16, ANT_MID * 0.85, tip_from=0.45)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and antlers) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.65, -0.75])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.65, 2.1, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/deer.json, by way of elk_female and elk
# through `like`): bone, parent, joint in metres on the rest pose (standing
# square, head forward), and how far past the joint the surface blends from
# the parent's turn into the bone's own. The cow's joints, since the calf is
# traced at her size; the hock follows the calf's. Ear joints are worked out
# in build().
BONES = [
    ("body", None, (0.0, 1.40, 0.05), 0.0),
    ("neck", "body", (0.0, 1.10, -0.58), 0.60),
    ("head", "neck", (0.0, 1.96, -1.20), 0.09),
    ("ear_l", "head", None, 0.06),
    ("ear_r", "head", None, 0.06),
    ("leg_fl", "body", (-0.22, 1.30, -0.70), 0.18),
    ("leg_fl_low", "leg_fl", (-0.18, 0.46, -0.585), 0.09),
    ("leg_fr", "body", (0.22, 1.30, -0.70), 0.18),
    ("leg_fr_low", "leg_fr", (0.18, 0.46, -0.585), 0.09),
    ("leg_hl", "body", (-0.217, 1.28, 0.81), 0.18),
    ("leg_hl_low", "leg_hl", (-0.175, 0.56, 1.12), 0.09),
    ("leg_hr", "body", (0.217, 1.28, 0.81), 0.18),
    ("leg_hr_low", "leg_hr", (0.175, 0.56, 1.12), 0.09),
    ("tail", "body", (0.0, 1.62, 1.00), 0.05),
]

# The neck joint sits low in the chest so the graze turn (1.3 rad) carries the head to the grass;
# high at the withers it left the nose 80 cm up.
FEED = {"feed_head": 0.0, "feed_crouch": 0.08}


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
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
    # body depth about the middle of the barrel
    V[:n0, 1] = 1.5 + (V[:n0, 1] - 1.5) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.18) + np.array([0, 0.24, 0])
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
        V[i] += off * smooth(1.65, 2.1, V[i, 1])
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"])
    return V * sh["scale"], T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Vicuna, traced from refs/vicuna_sheet.jpg (the user's four-view sheet).

Started from the pronghorn (pronghorn.py): the same parts without horns.
The side panel was traced at 1.5 m nose to rump (1.0 m at the back, 1.4 m
to the ear tips); half-widths from the top panel, at its own scale. The
neck rises at about 63 degrees, so its slices are cut square to its slope
(a throat point and the distance across to the crest), not vertically.
Cinnamon above, a cream belly, inner legs and shaggy chest bib, a pale
muzzle, long upright ears, padded two-toed feet and a short bushy tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "vicuna"
TITLE = "Vicuna"
GAME_CREATURE = "vicuna"  # the library creature compare.py sets it against
SCALE = 1.0
HEAD_FOCUS = tuple(np.array([0.0, 1.18, -0.80]) * SCALE)
# Pixel landmarks of each reference: the nose tip and the back of the rump,
# the ground line under the feet. The sheet is 2720x1530.
REFS = {
    "side": dict(image="refs/vicuna_sheet.jpg", crop=(1540, 60, 2340, 790), nose_px=26, rump_px=760,
                 ground_px=711, nose_z=-0.95, length=1.5, floor_cut=700),
    "top": dict(image="refs/vicuna_sheet.jpg", crop=(200, 1020, 1180, 1290), nose_px=27, rump_px=905,
                mid_px=136, nose_z=-0.95, length=1.5, bg="rows"),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0

COAT = rgb(200, 142, 84)
COAT_TOP = rgb(214, 162, 106)
COAT_DARK = rgb(172, 112, 66)
CREAM = rgb(230, 212, 180)
FACE = rgb(204, 148, 92)
FACE_PALE = rgb(222, 186, 138)
MUZZLE = rgb(228, 210, 182)
NOSE = rgb(58, 42, 34)
LID = rgb(46, 32, 24)
EYE = rgb(14, 10, 10)
EAR_IN = rgb(214, 196, 170)
EAR_RIM = rgb(120, 80, 50)
LEG = rgb(190, 130, 76)
LEG_IN = rgb(214, 188, 150)
TOE = rgb(66, 50, 40)
ACCENTS = [NOSE, LID, EYE, TOE]


# ------------------------------------------------------------------ body

BODY = [  # z, back, belly, half-width, keel: side columns, widths from the top panel
    (-0.52, 0.84, 0.60, 0.09, 0.45),   # the chest, under the bib
    (-0.46, 0.92, 0.54, 0.125, 0.35),
    (-0.38, 0.95, 0.51, 0.150, 0.30),  # under the shoulder masses
    (-0.22, 0.965, 0.50, 0.160, 0.40), # the crease behind the shoulder
    (-0.08, 0.965, 0.50, 0.182, 0.50),
    (0.04, 0.98, 0.52, 0.198, 0.55),   # the ribs, full
    (0.14, 0.99, 0.57, 0.180, 0.50),   # the flank
    (0.24, 1.00, 0.62, 0.178, 0.45),
    (0.34, 0.985, 0.64, 0.190, 0.45),  # the haunch
    (0.44, 0.945, 0.65, 0.178, 0.50),
    (0.52, 0.895, 0.66, 0.135, 0.50),
    (0.575, 0.83, 0.69, 0.08, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a level back, full upper ribs, sides
    that fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def cream_line(z):
    """Top of the cream underside along the body: low on the barrel, up the
    flank in front of the hind leg, high at the chest bib."""
    return float(np.interp(z, [-0.56, -0.44, -0.36, -0.30, 0.0, 0.14, 0.24, 0.40], [0.82, 0.76, 0.66, 0.58, 0.57, 0.62, 0.66, 0.60]))


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.86, 0.96, y))
    col = mix(col, COAT_DARK, 0.6 * smooth(0.25, 0.42, z) * smooth(0.88, 0.70, y))  # the shaded haunch
    return mix(col, CREAM, smooth(cream_line(z) + 0.015, cream_line(z) - 0.015, y))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 4, 5, 7, 8, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.72, -0.545), end=(0, 0.76, 0.60), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

ACROSS = np.array([0.0, 0.447, 0.894])  # (x, y, z): square to the neck's 63-degree slope, throat to crest

NECK = [  # throat point (z, y), the distance across to the crest, half-width (top panel)
    (-0.53, 0.60, 0.28, 0.150),   # inside the chest and shoulders
    (-0.60, 0.74, 0.24, 0.120),
    (-0.66, 0.83, 0.225, 0.092),
    (-0.69, 0.92, 0.20, 0.080),
    (-0.71, 0.99, 0.185, 0.076),
    (-0.73, 1.05, 0.19, 0.078),
    (-0.75, 1.10, 0.17, 0.076),   # on into the back of the head
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4, 6)]
    rings = []
    for z, y, d, w in rows:
        c = np.array([0.0, y, z]) + ACROSS * d / 2
        rings.append(np.array([c + np.array([x, 0, 0]) + ACROSS * yy for x, yy in full_ring(neck_half(d / 2, w, d / 2))]))

    def col(c, *_):
        x, y, z = c
        # how far across from the throat (0) to the crest (1)
        zt = float(np.interp(y, [r[1] for r in NECK], [r[0] for r in NECK]))
        f = ((np.array([y, z]) - np.array([y, zt])) @ ACROSS[1:]) / 0.20
        col = mix(COAT, COAT_TOP, smooth(0.70, 0.95, f))
        col = mix(col, FACE_PALE, 0.5 * smooth(0.25, 0.05, f))  # a paler throat
        return mix(col, CREAM, smooth(0.86, 0.74, y) * smooth(0.55, 0.30, f))  # the shaggy bib down the chest

    skin(m, rings, col, start="flat", end=(0, 1.20, -0.67), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.21, -0.70])
HEAD_NOSE = np.array([0.0, 1.10, -0.95])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A rounded skull, a long slim muzzle
    (0.00, (0.080, 0.125, 0.150, 0.85, 0.80)),
    (0.18, (0.092, 0.125, 0.135, 0.95, 0.95)),
    (0.36, (0.086, 0.100, 0.110, 1.02, 0.90)),   # over the eyes
    (0.55, (0.060, 0.068, 0.094, 0.90, 0.85)),
    (0.75, (0.050, 0.050, 0.083, 0.88, 0.80)),
    (0.90, (0.044, 0.034, 0.058, 0.88, 0.75)),
    (0.98, (0.030, 0.020, 0.030, 0.90, 0.70)),
]
EYE_S = 0.32
EYE_SIZE = (0.022, 0.015)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        p = pick[min(j, k - j) if j else 0]
        if i >= len(rows) - 1:
            return NOSE if p <= 3 else MUZZLE  # a small dark nose, the nostrils at its sides
        s = ss[max(i, 0)]
        if p == 6 and s >= 0.75:
            return mix(MUZZLE, NOSE, 0.6)  # the mouth line
        if p <= 2:  # the fawn forehead and bridge
            return mix(FACE, FACE_PALE, 0.5 * smooth(0.80, 0.95, s))
        col = mix(FACE, FACE_PALE, smooth(0.05, 0.20, s) * smooth(0.62, 0.48, s) * (p >= 4))  # the pale cheek under the eye
        col = mix(col, MUZZLE, smooth(0.62, 0.80, s) * (p >= 4))  # the pale lips and chin
        return mix(col, MUZZLE, smooth(0.30, 0.50, s) * (p >= 7))

    skin(m, rings, col, start=head_at(-0.12), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.0025 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: large dark almonds, set a little forward, seated from the side
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = float(np.interp(EYE_S, [s for s, _ in HEAD], [h[1] for _, h in HEAD]))
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        c, n = surface_hit(HV, HT, head_at(EYE_S) + v * (0.20 * a) + u * side * 0.5, -u * side)
        o = unit(n * 0.75 + t * 0.25)  # a quarter forward: prey looks out to the side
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
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        # closed at both ends: Model.add orients a part by its signed volume about the origin, which
        # turned the open band inward on one side
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.008)
    return t, u, v


EAR_BASE = np.array([0.048, 1.29, -0.715])
EAR_TIP = np.array([0.085, 1.425, -0.745])


def ear(m, level, side):
    """A long pointed ear standing up, its hollow facing forward and out."""
    s3 = np.array([-side, 1.0, 1.0])  # side 1 is the left (-x)
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    L = np.linalg.norm(tip - base)
    out = np.array([-side, 0.0, 0.0])
    face = unit(np.array([0.0, 0.0, -1.0]) * 0.7 + out * 0.7)  # forward and out, so the profile shows its breadth
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    base = base - axis * L * 0.30  # sunk into the skull
    L *= 1.30
    rows = [(0.0, 0.022, 0.022), (0.30, 0.040, 0.026), (0.62, 0.038, 0.022), (0.90, 0.014, 0.010)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c + face * th * 0.3, c - across * w, c - face * th]))

    def col(c, i, j):
        if i >= len(rows) - 1:
            return EAR_RIM
        return EAR_IN if j == 1 and i >= 1 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs; the far
# fore steps back and the far hind forward (leg()).

FORE = [
    (0.10, -0.33, 0.90, 0.030, 0.05, 0.05),    # top of the shoulder blade
    (0.120, -0.38, 0.76, 0.060, 0.11, 0.10),   # shoulder mass, 3 cm proud of the body
    (0.122, -0.39, 0.62, 0.056, 0.08, 0.08),   # point of the shoulder, upper arm
    (0.120, -0.345, 0.50, 0.050, 0.06, 0.06),  # elbow
    (0.112, -0.35, 0.38, 0.042, 0.045, 0.045), # forearm
    (0.108, -0.355, 0.27, 0.035, 0.040, 0.035),  # knee
    (0.105, -0.355, 0.15, 0.028, 0.032, 0.030),  # cannon
    (0.105, -0.36, 0.06, 0.030, 0.035, 0.030),   # fetlock
    (0.105, -0.38, 0.03, 0.032, 0.045, 0.030),   # the padded foot
    (0.105, -0.40, 0.0, 0.036, 0.055, 0.030),
]

HIND = [
    (0.09, 0.36, 0.90, 0.030, 0.08, 0.08),     # hip
    (0.105, 0.36, 0.74, 0.066, 0.12, 0.13),    # haunch, inside the body's outline
    (0.112, 0.35, 0.58, 0.060, 0.13, 0.13),    # thigh, the stifle in front
    (0.112, 0.42, 0.45, 0.046, 0.07, 0.065),   # gaskin
    (0.105, 0.49, 0.34, 0.034, 0.045, 0.058),  # hock, pointed behind
    (0.105, 0.49, 0.20, 0.028, 0.030, 0.030),  # cannon
    (0.105, 0.475, 0.07, 0.030, 0.035, 0.030), # fetlock
    (0.105, 0.46, 0.03, 0.032, 0.045, 0.032),  # the padded foot
    (0.105, 0.445, 0.0, 0.036, 0.052, 0.030),
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 5, 7, 9) if fore else (0, 1, 2, 4, 6, 8)
        rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view: the far fore a little back, the far hind forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.09, 0.9)) if fore else ((0.0, 1.0) if side < 0 else (-0.20, 0.85))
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
        if y <= 0.001:  # the sole, flat on the ground
            ring = np.array([p + np.array([1.0, 0, 0]) * xx + np.array([0, 0, 1.0]) * zz for xx, zz in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 1 or (i == n - 2 and j in (2, 3)):
            return TOE  # the nails at the front of the toes
        body_c = body_colour(np.array([c[0], max(c[1], 0.62), c[2]]))
        inner = abs(c[0]) < abs(path[min(max(i, 0), n - 1)][0]) - 0.01  # the cream inner leg
        low = LEG_IN if inner else LEG
        return mix(low, body_c, smooth(0.45, 0.60, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [((0.0, 0.86, 0.50), 0.045), ((0.0, 0.85, 0.565), 0.050), ((0.0, 0.80, 0.605), 0.058),
        ((0.0, 0.72, 0.625), 0.050)]
TAIL_TIP = (0.0, 0.63, 0.615)


def tail(m, level):
    """Short and bushy, rooted in the rump, hanging close."""
    pts = TAIL if level == 0 else [TAIL[0], TAIL[2], TAIL[3]]
    path = [np.array(p) for p, _ in pts]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(5, w, w * 0.8, 0.0)) for p, (t, u, v), (_, w) in zip(path, fr, pts)]
    skin(m, rings, lambda c, i, j: COAT_DARK if i >= 2 else COAT, start="flat", end=TAIL_TIP, jitter=0.006,
         seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the base of the neck, the neck by a
    share that grows with height."""
    pivot = np.array([0.0, 0.80, -0.46])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.80, 1.15, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/vicuna.json): bone, parent, joint in
# metres on the rest pose, and the blend past the joint.
BONES = [
    ("body", None, (0.0, 0.80, 0.0), 0.0),
    ("neck", "body", (0.0, 0.66, -0.40), 0.14),   # low at the withers, so the long neck swings down whole
    ("head", "neck", (0.0, 0.97, -0.60), 0.14),   # mid-neck: the upper neck bends with the head, so it curves down to feed
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.13, 0.66, -0.38), 0.09),
    ("leg_fl_low", "leg_fl", (-0.108, 0.27, -0.355), 0.045),
    ("leg_fr", "body", (0.13, 0.66, -0.38), 0.09),
    ("leg_fr_low", "leg_fr", (0.108, 0.27, -0.355), 0.045),
    ("leg_hl", "body", (-0.13, 0.66, 0.36), 0.09),
    ("leg_hl_low", "leg_hl", (-0.105, 0.34, 0.49), 0.045),
    ("leg_hr", "body", (0.13, 0.66, 0.36), 0.09),
    ("leg_hr_low", "leg_hr", (0.105, 0.34, 0.49), 0.045),
    ("tail", "body", (0.0, 0.85, 0.52), 0.04),
]
FEED = {"feed_head": 0.40, "feed_crouch": 0.05}


def build(level=0, head_turn=15.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("head", "head", head, ()),
             ("ear_l", "ear_l", ear, (1,)), ("ear_r", "ear_r", ear, (-1,))]
    for s in ("l", "r"):
        side = -1 if s == "l" else 1
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    marks += [("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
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

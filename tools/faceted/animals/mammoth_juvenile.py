"""Woolly mammoth calf (the game's mammoth_juvenile), traced from
refs/juvenile_mammoth_sheet.jpeg (the user's four-view sheet).

Started from the adult (mammoth.py): the same parts, rig and motor numbers.
The side panel is traced at the adult's 4.2 m trunk to rump and the same nose
position, so the legs, joints and graze numbers carry over; the library form
has no `scale`, so SCALE is the adult's and the game draws the calf at its
juvenile scale (0.62). At that length the sheet's calf stands within 15 cm of
the adult everywhere but the head. A calf in place of a bull: a rounder head
with a sloping forehead and a bigger eye, big ears standing out and back,
short tusks that curve forward and up, a lower hump, and a tufted tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "mammoth_juvenile"
TITLE = "Woolly mammoth calf"
GAME_CREATURE = "mammoth_juvenile"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 2.65, -2.10)  # where views.py and compare.py aim their head shots (after SCALE)
# Traced at the adult's 4.2 m trunk to rump: 3.2 m at the crown under its tuft.
# mammoth_juvenile has no `scale` of its own, so the model is the adult's size
# (SCALE as mammoth.py) and the game draws it at 0.62: 2.3 m at the crown in
# game, against 3.8 m for the faceted adult and 2.7 m for the voxel calf.
SCALE = 1.13
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/juvenile_mammoth_sheet.jpeg", crop=(1430, 90, 2430, 790), nose_px=98, rump_px=934,
                 ground_px=685, nose_z=-2.50, length=4.2, bg="sat"),
    "top": dict(image="refs/juvenile_mammoth_sheet.jpeg", crop=(250, 950, 1260, 1380), nose_px=140, rump_px=890,
                mid_px=211, nose_z=-2.50, length=4.15, bg="sat"),
}


COAT = rgb(162, 108, 66)        # medians over the side panel, a little lighter and warmer than the adult
COAT_TOP = rgb(188, 138, 94)    # the back and hump, where the light falls
COAT_DARK = rgb(118, 76, 48)
HAIR = rgb(88, 58, 40)          # the fringe under the belly and the hair over the legs
TUFT = rgb(196, 146, 98)        # the crown and hump tufts
FACE = rgb(128, 84, 55)
TRUNK = rgb(116, 76, 52)
TRUNK_RIDGE = rgb(100, 66, 46)  # the folds across the trunk
MOUTH = rgb(66, 44, 32)
LEG = rgb(122, 80, 54)
HIND_LEG = rgb(112, 74, 50)
FOOT = rgb(140, 94, 64)
NAIL = rgb(200, 172, 136)
EAR = rgb(150, 99, 66)
EAR_IN = rgb(104, 66, 45)
TUSK_BASE = rgb(206, 190, 158)  # milk tusks: barely stained at the root
TUSK = rgb(234, 222, 194)
TUSK_TIP = rgb(242, 234, 214)
EYE = rgb(20, 14, 11)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: tops and the belly from the side view, widths from the top view
    (-1.22, 3.02, 1.45, 0.62, 0.50),  # chest front, under the neck
    (-1.05, 3.00, 1.26, 0.74, 0.45),
    (-0.85, 2.98, 1.12, 0.80, 0.45),  # under the shoulder mass
    (-0.62, 3.01, 1.04, 0.83, 0.50),  # the hump, low on a calf
    (-0.40, 2.98, 1.00, 0.82, 0.55),  # the crease behind the shoulder
    (-0.15, 2.91, 0.97, 0.86, 0.60),  # ribs, full
    (0.10, 2.83, 0.95, 0.91, 0.62),
    (0.35, 2.80, 0.94, 0.93, 0.60),
    (0.60, 2.78, 0.97, 0.86, 0.55),   # flank hollow
    (0.85, 2.72, 1.05, 0.83, 0.50),   # the haunch: the body fills it
    (1.10, 2.57, 1.16, 0.79, 0.52),
    (1.35, 2.42, 1.30, 0.71, 0.52),
    (1.53, 2.15, 1.42, 0.58, 0.50),
    (1.64, 1.90, 1.52, 0.36, 0.50),   # the back of the rump
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a rounded back, sides that stand nearly
    upright, and a belly that falls in to the keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.05 * d), (0.92 * w, top - 0.22 * d), (w, top - 0.48 * d),
                (0.92 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.48 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(2.45, 2.95, c[1]))
    return mix(col, HAIR, smooth(1.55, 1.15, c[1]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10, 12, 13)]
    rings = []
    for i, (z, top, bot, w, k) in enumerate(rows):
        half = section(top, bot, w, k, level)
        if level == 0 and -0.7 < z < 1.2:
            # the ragged fringe under the belly: every other ring hangs lower
            f = 0.05 if i % 2 else 0.0  # halved: the hair cards carry the fringe now
            half = [(x, y - f * (1.0 if j >= len(half) - 3 else 0.0)) for j, (x, y) in enumerate(half)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 2.25, -1.30), end=(0, 1.72, 1.69), jitter=0.010 if level == 0 else 0.006,
         organic=ORGANIC)


def tuft(m, SV, ST, centre, n, length, width, lift, seed, stretch=(1.0, 1.0), back=0.0):
    """A star of flat spikes of hair lying on the surface (SV, ST), like the
    painted crown and hump. Each spike runs from near the centre out along the
    surface and lifts at its tip. stretch scales the star along x and z; back
    sweeps the spikes toward +z (hair lying back over the hump)."""
    cols = (TUFT, mix(TUFT, COAT_TOP, 0.5), mix(TUFT, rgb(222, 186, 140), 0.5))
    for q in range(n):
        a = 2 * math.pi * (q + 0.37 * seed) / n
        d2 = np.array([math.cos(a) * stretch[0], 0.0, math.sin(a) * stretch[1] + back])
        L = length * (0.8 + 0.25 * math.cos(3 * a + seed))
        b0 = centre + d2 * 0.08
        t0 = centre + d2 * L
        hb, nb = surface_hit(SV, ST, b0 + UP * 8.0, -UP)
        ht, nt = surface_hit(SV, ST, t0 + UP * 8.0, -UP)
        if hb is None or ht is None:
            continue
        base = hb - nb * 0.015
        tip = ht + nt * lift * (0.7 + 0.3 * math.sin(5 * a + seed))
        along = unit(tip - base)
        side = unit(np.cross(nb, along))
        ring = np.array([base + side * width, base + nb * width * 0.5, base - side * width])
        col = cols[q % 3]
        skin(m, [ring], lambda *_, c=col: c, start="flat", end=tip)


def fringe(m, SV, ST, level):
    """Ragged hair hanging from the lower flanks and the chest: flat blades
    seated on the body, pointing down and a little out."""
    zs = np.arange(-1.15, 1.25, 0.17 if level == 0 else 0.22)
    for side in (-1, 1):
        for q, z in enumerate(zs):
            y = 1.42 + 0.06 * hash3(np.array([0.0, 1.0, z * 7.0]))
            hit, n = surface_hit(SV, ST, np.array([side * 3.0, y, z]), np.array([-side * 1.0, 0.0, 0.0]))
            if hit is None:
                continue
            L = 0.30 + 0.10 * hash3(np.array([0.0, 2.0, z * 5.0]))
            base = hit - n * 0.03
            down = unit(-UP + n * 0.25 + np.array([0.0, 0.0, 0.15]))
            tip = base + down * L
            side_v = unit(np.cross(n, down))
            w = 0.07
            ring = np.array([base + side_v * w, base + n * 0.035, base - side_v * w])
            col = HAIR if q % 2 else mix(HAIR, COAT_DARK, 0.6)
            skin(m, [ring], lambda *_, c=col: c, start="flat", end=tip)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: short and thick, the head hung off the chest
    (-0.95, 3.00, 1.26, 0.76),
    (-1.14, 3.01, 1.40, 0.71),
    (-1.32, 3.04, 1.56, 0.64),
    (-1.50, 3.06, 1.72, 0.58),  # on into the head: its back ring leans forward at the top
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.85), (w, a * 0.15), (w * 0.94, -b * 0.45), (w * 0.60, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in NECK:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    skin(m, rings, body_colour, start="flat", end="flat", jitter=0.014 if level == 0 else 0.008, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.62, -1.25])
HEAD_NOSE = np.array([0.0, 1.95, -2.42])  # steeper than the adult's: the calf's face slopes to a low trunk root


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.95 * a), (brow * w, 0.70 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Above is
# cast square to the axis onto the traced outline, less the crown tuft; the
# calf's skull is a round dome falling in one slope from the crown to the
# trunk's root, with no flat forehead wall. Widths from the front and top panels.
HEAD = [
    (0.04, (0.56, 0.66, 1.00, 0.88, 0.92)),
    (0.30, (0.62, 0.74, 0.72, 0.92, 0.95)),
    (0.42, (0.61, 0.64, 0.68, 0.95, 0.92)),
    (0.55, (0.56, 0.50, 0.62, 0.98, 0.88)),
    (0.66, (0.50, 0.44, 0.50, 0.96, 0.75)),
    (0.77, (0.42, 0.32, 0.36, 0.92, 0.65)),
    (0.88, (0.34, 0.20, 0.22, 0.90, 0.65)),
    (0.96, (0.28, 0.12, 0.14, 0.88, 0.76)),
]


EYE_S = 0.50  # the sheet's eye: z -1.85, y 2.34, 0.43 m either side in the front panel
EYE_UP = 0.07  # above the axis there


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 3, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        side_j = min(j, k - 1 - j)
        base = mix(COAT_DARK, FACE, smooth(0.05, 0.25, s))
        base = mix(base, COAT_TOP, smooth(3.05, 3.30, c[1]))  # the hairy dome
        if 0.5 <= s <= 0.7 and side_j >= half - 2 and c[1] < 1.95:  # behind the trunk's root, not against it
            return MOUTH  # the mouth under the trunk's root
        return base

    skin(m, rings, col, start=head_at(-0.06), end=head_at(1.0), jitter=0.008 if level == 0 else 0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: a calf's big round eye, a lid set proud of the face and the
    # eyeball sunk inside it. Seated by a ray straight in from the side, then
    # turned forward onto the face's corner, where the front panel shows it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(X * side * 0.8 - t * 0.45 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + X * side * 1.0, -X * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.15 * max(0.0, x)
            ring.append((x * 0.070, y * 0.052 - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.012, sink=0.006, depth=0.010)
        skin(m, [outer, lid], lambda *_: FACE * 0.62)
        skin(m, [lid], lambda *_: EYE, end=ball)

    # the star of hair on the crown, about half a metre across
    tuft(m, HV, HT, np.array([0.0, 0.0, -1.58]), 12 if level == 0 else 7, 0.44, 0.09, 0.05, 1, stretch=(1.0, 0.85))


def trunk(m, level):
    """Hangs from the forehead nearly to the ground and curls back at the tip;
    a fold across it every ring."""
    ctrl = [(0.0, 2.40, -2.16, 0.30, 0.21), (0.0, 2.10, -2.27, 0.27, 0.20), (0.0, 1.80, -2.32, 0.25, 0.19), (0.0, 1.50, -2.32, 0.21, 0.17),
            (0.0, 1.20, -2.30, 0.18, 0.16), (0.0, 0.95, -2.30, 0.16, 0.14), (0.0, 0.72, -2.28, 0.14, 0.125),
            (0.0, 0.55, -2.22, 0.13, 0.115), (0.0, 0.45, -2.11, 0.12, 0.10), (0.0, 0.46, -1.97, 0.11, 0.09)]
    C = np.array(ctrl)
    per = 2 if level == 0 else 1
    pts = catmull(C[:, :3], per)
    lat = np.interp(np.linspace(0, len(C) - 1, len(pts)), np.arange(len(C)), C[:, 3])
    dep = np.interp(np.linspace(0, len(C) - 1, len(pts)), np.arange(len(C)), C[:, 4])
    fr = path_frames(pts, flip_up=False)  # the trunk turns straight down: flipping "up" twisted a ring half round
    sides = 6
    rings = [place(p, u, v, poly(sides, w, d, math.pi / 2)) for p, (t, u, v), w, d in zip(pts, fr, lat, dep)]
    n = len(rings)
    # Two skins sharing the ring where the trunk leaves the head: the root on
    # the head bone, the rest on the trunk bone, its joint a little past that
    # ring so the whole seam turns with the head. One skin split at the joint
    # cracked open there when the trunk swung: triangles across the joint went
    # to the head and held their lower corners still.
    k = int(np.argmin(np.abs(pts[:, 1] - 1.62)))

    def col_from(at):
        def col(c, i, j):
            i += at
            if i >= n - 2:
                return mix(TRUNK, MOUTH, 0.5)
            return TRUNK_RIDGE if (level == 0 and i % 2 == 1 and i > 1) else TRUNK
        return col

    jit = 0.004 if level == 0 else 0.0
    m.tag = "head"
    skin(m, rings[:k + 1], col_from(0), start="flat", jitter=jit, seed=4, organic=0.5 * ORGANIC)
    m.tag = "trunk"
    skin(m, rings[k:], col_from(k), end=pts[-1] + fr[-1][0] * 0.06, jitter=jit, seed=4, organic=0.5 * ORGANIC)
    return pts[k] + unit(pts[k + 1] - pts[k]) * 0.10


# Short milk tusks: out of the lip beside the trunk, down, then forward and up a
# little (side: root z -2.01 y 1.71, tip z -2.82 y 1.41; front and top: root
# 0.33 m out, tip about 0.52).
TUSK_PATH = [(0.17, 1.86, -1.88), (0.30, 1.66, -2.06), (0.40, 1.47, -2.30), (0.47, 1.40, -2.52),
             (0.51, 1.43, -2.70), (0.52, 1.47, -2.78)]


def tusks(m, level):
    for side in (-1, 1):
        pts = catmull([np.array([x * side, y, z]) for x, y, z in TUSK_PATH], 2 if level == 0 else 1)
        horn(m, pts, 0.075, 0.03, 5, 0.10, TUSK_BASE, tip_from=0.7, mid_col=TUSK,
             tip_col=TUSK_TIP)


def ear(m, level, side):
    """A big rounded flap standing out and back from the side of the skull, as
    the calf's sheet paints it (side: z -1.34 to -0.73, y 2.06 to 2.89; front:
    out to about 0.9 m). Its base is a narrow ring sunk well inside the skull."""
    base = np.array([side * 0.36, 2.50, -1.36])
    axis = unit(np.array([side * 0.78, 0.02, 0.62]))  # further out than back, or the shoulder hides it head-on
    across = unit(UP - axis * (UP @ axis))  # the ear's height
    face = unit(np.cross(axis, across)) * side  # out from the head
    if face[0] * side < 0:
        face = -face
    L = 0.78
    rows = [(0.0, 0.14, 0.03), (0.24, 0.30, 0.04), (0.46, 0.41, 0.04), (0.68, 0.40, 0.035), (0.88, 0.28, 0.03),
            (1.0, 0.12, 0.02)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[5]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - across * 0.10 * s  # the lobe hangs a little
        rings.append(np.array([c + across * w, c + across * w * 0.45 + face * th, c - across * w * 0.5 + face * th,
                               c - across * w, c - across * w * 0.5 - face * th, c + across * w * 0.45 - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (1, 2) else EAR  # the hollow faces forward

    skin(m, rings, col, start="flat", end=base + axis * L * 1.03 - across * 0.10)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach,
# back reach. These are the near legs; the far fore steps a little forward and
# the far hind well forward (leg()). The top rows are the shoulder and haunch
# masses under the hair; the hair ends at the elbow and knee.


FORE = [
    (0.40, -0.70, 2.50, 0.24, 0.28, 0.28),  # top of the shoulder blade, inside the body
    (0.50, -0.72, 2.10, 0.33, 0.38, 0.36),  # shoulder mass
    (0.52, -0.72, 1.65, 0.33, 0.36, 0.35),  # upper arm
    (0.52, -0.71, 1.20, 0.30, 0.33, 0.32),  # elbow
    (0.51, -0.70, 0.90, 0.26, 0.29, 0.29),  # the hair's lower edge
    (0.50, -0.70, 0.62, 0.25, 0.28, 0.28),  # forearm
    (0.50, -0.71, 0.15, 0.26, 0.31, 0.29),  # the foot flares
    (0.50, -0.72, 0.06, 0.28, 0.34, 0.31),  # toenails
    (0.50, -0.73, 0.0, 0.28, 0.35, 0.31),   # sole
]


HIND = [
    (0.40, 1.14, 2.40, 0.24, 0.28, 0.24),  # hip, inside the body
    (0.48, 1.16, 2.00, 0.30, 0.36, 0.30),  # haunch mass: the calf's thigh leans forward
    (0.50, 1.18, 1.60, 0.30, 0.33, 0.30),  # thigh
    (0.51, 1.21, 1.15, 0.29, 0.30, 0.28),
    (0.50, 1.26, 0.85, 0.26, 0.28, 0.27),  # knee, the hair's lower edge
    (0.50, 1.32, 0.30, 0.24, 0.26, 0.26),  # hock
    (0.50, 1.31, 0.14, 0.25, 0.29, 0.28),
    (0.50, 1.30, 0.06, 0.27, 0.32, 0.29),
    (0.50, 1.30, 0.0, 0.27, 0.33, 0.29),
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 5, 7, 8) if fore else (0, 1, 3, 4, 5, 7, 8)
        rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (-0.34, 2.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.60, 2.4))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 8 if level == 0 else 6
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    hair_end = 0.95 if fore else 0.90  # the calf's shag runs lower down the legs
    lower = LEG if fore else HIND_LEG

    def col(c, i, j):
        if i >= n - 2:
            # toenails round the front of the foot
            front = (c[2] - path[-1][2]) < -0.12
            return NAIL if (front and i == n - 2) else FOOT
        jag = 0.08 * hash3(np.array([c[0], 0.0, c[2]]) * 9.0)
        return mix(lower, mix(HAIR, body_colour(np.array([c[0], max(c[1], 1.6), c[2]])), smooth(1.3, 2.0, c[1])),
                   smooth(hair_end - 0.05, hair_end + 0.05, c[1] + jag))

    skin(m, rings, col, start=path[0] + UP * 0.05, end="flat", jitter=0.010 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 2.00, 1.50), (0, 1.80, 1.62), (0, 1.42, 1.71), (0, 1.10, 1.78),
                                  (0, 0.96, 1.81), (0, 0.80, 1.84)]]
    fr = path_frames(path, flip_up=False)
    widths = (0.07, 0.055, 0.042, 0.04, 0.09, 0.08)  # a thin tail and a flared tuft
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: HAIR if i >= n - 3 else COAT_DARK, start="flat", end=(0, 0.66, 1.87),
         organic=0.5 * ORGANIC, seed=5)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/mammoth.json "rig", the quadruped plan):
# bone, parent, joint in metres on the rest pose (standing square, head
# forward), and how far past the joint the surface blends from the parent's
# turn into the bone's own. Ear joints are worked out in build(). The trunk
# is a tail-role bone under the head, as on the voxel mammoth: the root of
# the trunk turns with the head and the rest swings from below the mouth.
# The rig has no neck bone: the graze motor drops a neck 1.3 rad, which on a
# neck this short curled the head under the chest, so the head bends alone
# ("feed_head": 0.3 in the rig, a dip that brings the trunk to the ground).
BONES = [
    ("body", None, (0.0, 2.00, 0.20), 0.0),
    ("head", "body", (0.0, 2.78, -1.05), 0.40),
    ("ear_l", "head", None, 0.08),
    ("ear_r", "head", None, 0.08),
    ("trunk", "head", None, 0.15),  # worked out in trunk()
    ("leg_fl", "body", (-0.50, 2.00, -0.70), 0.35),  # the adult's, moved with the calf's legs (0.10 back)
    ("leg_fl_low", "leg_fl", (-0.50, 0.70, -0.70), 0.15),
    ("leg_fr", "body", (0.50, 2.00, -0.70), 0.35),
    ("leg_fr_low", "leg_fr", (0.50, 0.70, -0.70), 0.15),
    ("leg_hl", "body", (-0.50, 2.00, 1.16), 0.35),
    ("leg_hl_low", "leg_hl", (-0.50, 0.80, 1.27), 0.15),
    ("leg_hr", "body", (0.50, 2.00, 1.16), 0.35),
    ("leg_hr_low", "leg_hr", (0.50, 0.80, 1.27), 0.15),
    ("tail", "body", (0.0, 1.98, 1.54), 0.08),
]


def turn_head(V, start, end, deg):
    """Turn the head (trunk, ears and tusks with it) about its joint."""
    pivot = np.array(BONES[1][2])
    out = V.copy()
    a = math.radians(deg)
    ca, sa = math.cos(a), math.sin(a)
    for i in range(start, end):
        d = V[i] - pivot
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=0.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n_skin = m.nv
    BV, BT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    # the shaggy star over the hump, the hair lying back along the spine
    tuft(m, BV, BT, np.array([0.0, 0.0, -0.50]), 13 if level == 0 else 8, 0.55, 0.10, 0.04, 2,
         stretch=(0.85, 1.25), back=0.35)
    fringe(m, BV, BT, level)
    n0 = m.nv
    m.tag = "head"  # the rig has no neck bone: the neck's skin blends from the body into the head
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    trunk_joint = trunk(m, level)
    bases = {}
    for side in (-1, 1):
        m.tag = "ear_l" if side < 0 else "ear_r"
        bases[m.tag] = ear(m, level, side)
    m.tag = "head:rigid"
    tusks(m, level)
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
    RANGES.update(body=(0, n0), skin=(0, n_skin), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    if head_turn:
        V = turn_head(V, n1, n2, head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: np.array(b) * SCALE for k, b in bases.items()})
    JOINTS["trunk"] = trunk_joint * SCALE
    return V * SCALE, T, C


# ------------------------------------------------------------------ hair cards
# The adult's hair cards (mammoth.py `hair_layout`), cast onto the calf's own
# skin: shorter and a little denser (woollier), in the calf's paler, warmer
# coat colours.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mammoth as _adult  # noqa: E402

HAIR_TONES = (HAIR, COAT_DARK, mix(HAIR, COAT_DARK, 0.5), mix(COAT_DARK, COAT, 0.5))
TOP_TONES = (COAT, mix(COAT, COAT_TOP, 0.5), COAT_TOP, mix(COAT_DARK, COAT, 0.5))
FEATHERS, _SIDES = _adult.hair_layout(sys.modules[__name__], size=0.72, tones=HAIR_TONES, top=TOP_TONES, seed=11,
                                      dense=1.15)


def feather_quads():
    return _adult.card_quads(FEATHERS, _SIDES)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    print(len(FEATHERS), "hair cards:", {b: sum(1 for c in FEATHERS if c[0] == b) for b in sorted({c[0] for c in FEATHERS})})

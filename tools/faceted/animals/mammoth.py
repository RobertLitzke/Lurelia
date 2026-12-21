"""Woolly mammoth, traced from refs/mammoth_sheet.jpg (the user's four-view sheet).

Started from the cow elk (cow_elk.py): the same body rings, neck slices, head
rows and leg tables, traced from the side and top panels at 4.2 m from the
front of the trunk to the back of the rump, which puts the crown at 3.4 m (a
big bull) and matches the voxel mammoth's length. An elephant instead of a
deer: a high domed head with a tuft on the crown, a short thick neck, a back
that falls from the shoulder hump to a low rump, a ragged fringe of hair
under the belly, pillar legs on round feet with toenails, a hanging trunk on
its own bone curling back at the tip, small ears at the back of the skull,
and long tusks that sweep out, down and up, the tips turning in.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "mammoth"
TITLE = "Woolly mammoth"
GAME_CREATURE = "mammoth"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 2.88, -2.32)  # where views.py and compare.py aim their head shots (after SCALE)
# Traced at a big bull's size: 4.2 m trunk to rump, 3.4 m at the crown, 3.2 m
# at the shoulder hump. The voxel mammoth is as long and 4.3 m at its topknot.
SCALE = 1.13  # halfway to the voxel mammoth's height (a design call), as the coyote
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/mammoth_sheet.jpg", crop=(980, 60, 1780, 600), nose_px=155, rump_px=752,
                 ground_px=508, nose_z=-2.50, length=4.2),
    "top": dict(image="refs/mammoth_sheet.jpg", crop=(100, 680, 920, 980), nose_px=315, rump_px=745,
                mid_px=176, nose_z=-1.70, length=3.4, bg="rows"),
}


COAT = rgb(150, 97, 60)
COAT_TOP = rgb(174, 122, 80)    # the back and hump, where the light falls
COAT_DARK = rgb(112, 72, 46)
HAIR = rgb(86, 55, 36)          # the fringe under the belly and the hair over the legs
TUFT = rgb(190, 144, 102)       # the crown and hump tufts
FACE = rgb(126, 82, 54)
TRUNK = rgb(118, 78, 52)
TRUNK_RIDGE = rgb(102, 67, 46)   # the folds across the trunk
MOUTH = rgb(66, 44, 32)
LEG = rgb(128, 88, 62)
HIND_LEG = rgb(112, 76, 55)
FOOT = rgb(146, 104, 76)
NAIL = rgb(200, 176, 140)
EAR = rgb(140, 96, 66)
EAR_IN = rgb(98, 64, 44)
TUSK_BASE = rgb(170, 146, 108)
TUSK = rgb(226, 212, 180)
TUSK_TIP = rgb(240, 232, 210)
EYE = rgb(20, 14, 11)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: tops and the belly from the side view, widths from the top view
    (-1.22, 3.12, 1.45, 0.62, 0.50),  # chest front, under the neck
    (-1.05, 3.14, 1.26, 0.74, 0.45),
    (-0.85, 3.19, 1.12, 0.79, 0.45),  # under the shoulder mass
    (-0.62, 3.21, 1.04, 0.81, 0.50),  # the hump
    (-0.40, 3.16, 1.00, 0.83, 0.55),  # the crease behind the shoulder
    (-0.15, 3.03, 0.98, 0.88, 0.60),  # ribs, full
    (0.10, 2.91, 0.96, 0.93, 0.62),
    (0.35, 2.85, 0.95, 0.92, 0.60),
    (0.60, 2.81, 0.98, 0.84, 0.55),   # flank hollow
    (0.85, 2.76, 1.06, 0.79, 0.50),   # under the haunch mass
    (1.10, 2.63, 1.18, 0.76, 0.50),
    (1.35, 2.47, 1.32, 0.69, 0.50),
    (1.53, 2.22, 1.42, 0.56, 0.50),
    (1.65, 1.98, 1.50, 0.34, 0.50),   # the back of the rump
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
    col = mix(COAT, COAT_TOP, smooth(2.55, 3.05, c[1]))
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
    skin(m, rings, body_colour, start=(0, 2.30, -1.30), end=(0, 1.75, 1.70), jitter=0.010 if level == 0 else 0.006,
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
    (-0.95, 3.15, 1.26, 0.76),
    (-1.14, 3.13, 1.40, 0.71),
    (-1.32, 3.20, 1.56, 0.64),
    (-1.50, 3.24, 1.72, 0.58),  # on into the head: its back ring leans forward at the top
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


HEAD_BACK = np.array([0.0, 2.60, -1.25])
HEAD_NOSE = np.array([0.0, 2.15, -2.50])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.95 * a), (brow * w, 0.70 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. The dome
# rises behind the eye (s 0.30-0.42) and the forehead falls steeply to the
# trunk's root; the jaw is a short deep mouth under it.
HEAD = [
    (0.04, (0.56, 0.64, 1.00, 0.88, 0.92)),
    (0.30, (0.58, 0.90, 0.62, 0.92, 0.95)),
    (0.42, (0.57, 0.94, 0.62, 0.95, 0.92)),
    (0.55, (0.53, 0.88, 0.56, 0.98, 0.88)),
    (0.66, (0.47, 0.66, 0.44, 0.96, 0.72)),
    (0.77, (0.37, 0.47, 0.30, 0.92, 0.62)),
    (0.88, (0.31, 0.27, 0.18, 0.90, 0.62)),
    (0.96, (0.26, 0.13, 0.12, 0.88, 0.76)),
]


EYE_S = 0.55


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

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(X * side * 0.9 - t * 0.2 + v * 0.05)
        c0 = head_at(EYE_S) + v * (0.27 * a)
        c, n = surface_hit(HV, HT, c0 + look * 1.0, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.062, y * 0.036 - 0.008 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.012, sink=0.006, depth=0.010)
        skin(m, [outer, lid], lambda *_: FACE * 0.62)
        skin(m, [lid], lambda *_: EYE, end=ball)

    # the star of hair on the crown, about half a metre across
    tuft(m, HV, HT, np.array([0.0, 0.0, -1.70]), 12 if level == 0 else 7, 0.46, 0.09, 0.05, 1, stretch=(1.0, 0.85))


def trunk(m, level):
    """Hangs from the forehead nearly to the ground and curls back at the tip;
    a fold across it every ring."""
    ctrl = [(0.0, 2.50, -2.24, 0.31, 0.22), (0.0, 2.12, -2.33, 0.28, 0.21), (0.0, 1.80, -2.36, 0.25, 0.19), (0.0, 1.50, -2.34, 0.21, 0.17),
            (0.0, 1.20, -2.32, 0.18, 0.155), (0.0, 0.95, -2.31, 0.16, 0.135), (0.0, 0.72, -2.29, 0.14, 0.12),
            (0.0, 0.55, -2.24, 0.13, 0.11), (0.0, 0.44, -2.14, 0.12, 0.10), (0.0, 0.42, -2.03, 0.11, 0.09)]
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


TUSK_PATH = [(0.22, 2.08, -1.92), (0.52, 1.68, -2.22), (0.88, 1.42, -2.50), (1.10, 1.31, -2.82),
             (1.13, 1.42, -3.12), (1.01, 1.72, -3.34), (0.85, 1.98, -3.44), (0.68, 2.14, -3.42)]


def tusks(m, level):
    for side in (-1, 1):
        pts = catmull([np.array([x * side, y, z]) for x, y, z in TUSK_PATH], 2 if level == 0 else 1)
        horn(m, pts, 0.105, 0.035, 5, 0.10, TUSK_BASE, tip_from=0.7, mid_col=TUSK,
             tip_col=TUSK_TIP)


def ear(m, level, side):
    """A small rounded flap at the back of the skull, lying back and a little out."""
    base = np.array([side * 0.52, 2.78, -1.44])
    axis = unit(np.array([side * 0.30, -0.20, 0.93]))
    across = unit(UP - axis * (UP @ axis))  # the ear's height
    face = unit(np.cross(axis, across)) * side  # out from the head
    if face[0] * side < 0:
        face = -face
    L = 0.40
    rows = [(0.0, 0.24, 0.035), (0.35, 0.33, 0.035), (0.70, 0.28, 0.03), (1.0, 0.12, 0.02)]
    if level:
        rows = [rows[0], rows[1], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - across * 0.06 * s
        rings.append(np.array([c + across * w, c + across * w * 0.45 + face * th, c - across * w * 0.5 + face * th,
                               c - across * w, c - across * w * 0.5 - face * th, c + across * w * 0.45 - face * th]))

    def col(c, i, j):
        return EAR_IN if j in (4, 5) else EAR

    skin(m, rings, col, start="flat", end=base + axis * L * 1.04 - across * 0.06)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach,
# back reach. These are the near legs; the far fore steps a little forward and
# the far hind well forward (leg()). The top rows are the shoulder and haunch
# masses under the hair; the hair ends at the elbow and knee.


FORE = [
    (0.40, -0.80, 2.55, 0.24, 0.28, 0.28),  # top of the shoulder blade, inside the body
    (0.50, -0.82, 2.15, 0.34, 0.40, 0.37),  # shoulder mass
    (0.52, -0.82, 1.65, 0.34, 0.38, 0.36),  # upper arm
    (0.52, -0.81, 1.20, 0.31, 0.35, 0.34),  # elbow, the hair's lower edge
    (0.51, -0.80, 0.90, 0.27, 0.31, 0.31),
    (0.50, -0.80, 0.62, 0.25, 0.30, 0.30),  # forearm
    (0.50, -0.81, 0.15, 0.26, 0.33, 0.30),  # the foot flares
    (0.50, -0.82, 0.06, 0.28, 0.37, 0.32),  # toenails
    (0.50, -0.83, 0.0, 0.28, 0.38, 0.32),   # sole
]


HIND = [
    (0.40, 1.20, 2.45, 0.24, 0.30, 0.30),  # hip, inside the body
    (0.48, 1.22, 2.05, 0.30, 0.40, 0.34),  # haunch mass
    (0.50, 1.24, 1.60, 0.31, 0.37, 0.34),  # thigh
    (0.51, 1.25, 1.15, 0.30, 0.34, 0.33),  # the hair's lower edge
    (0.50, 1.25, 0.85, 0.27, 0.31, 0.31),  # knee
    (0.50, 1.25, 0.30, 0.245, 0.30, 0.30),  # hock
    (0.50, 1.25, 0.14, 0.26, 0.32, 0.31),
    (0.50, 1.25, 0.06, 0.28, 0.36, 0.32),
    (0.50, 1.25, 0.0, 0.28, 0.37, 0.32),
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 5, 7, 8) if fore else (0, 1, 3, 4, 5, 7, 8)
        rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (-0.08, 2.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.50, 2.4))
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
    hair_end = 1.15 if fore else 1.10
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
    path = [np.array(p) for p in [(0, 2.02, 1.56), (0, 1.88, 1.70), (0, 1.48, 1.78), (0, 1.12, 1.80),
                                  (0, 1.02, 1.80), (0, 0.90, 1.81)]]
    fr = path_frames(path, flip_up=False)
    widths = (0.07, 0.06, 0.045, 0.04, 0.07, 0.07)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: HAIR if i >= n - 3 else COAT_DARK, start="flat", end=(0, 0.78, 1.82),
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
    ("leg_fl", "body", (-0.50, 2.05, -0.80), 0.35),
    ("leg_fl_low", "leg_fl", (-0.50, 0.70, -0.80), 0.15),
    ("leg_fr", "body", (0.50, 2.05, -0.80), 0.35),
    ("leg_fr_low", "leg_fr", (0.50, 0.70, -0.80), 0.15),
    ("leg_hl", "body", (-0.50, 2.05, 1.25), 0.35),
    ("leg_hl_low", "leg_hl", (-0.50, 0.80, 1.25), 0.15),
    ("leg_hr", "body", (0.50, 2.05, 1.25), 0.35),
    ("leg_hr_low", "leg_hr", (0.50, 0.80, 1.25), 0.15),
    ("tail", "body", (0.0, 2.00, 1.60), 0.08),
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
    tuft(m, BV, BT, np.array([0.0, 0.0, -0.60]), 13 if level == 0 else 8, 0.55, 0.10, 0.04, 2,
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
# Shaggy hair as sprite cards (2026-12-17: "wool or hair cards that make
# the mammoth shaggy", after the utahraptor's feathers). Kind "hair": the
# shader cuts each card into five wavy strands, dark at the root and ginger
# at the tips (scene.wgsl `fs_entity_feather`). Each card's base is cast onto
# the rest mesh's skin and the card goes on the bone that skin is tagged to,
# so it moves with it. A long skirt hangs from the flanks and belly, a mane
# runs down the hump and shoulders, hair falls over the knees from the upper
# legs, a fringe hangs under the throat, a tuft on the crown, the tail's end.
# The skin's own shag (the belly rings' ragged edge, the fringe blades) stays
# under them, smaller, for the far level and with cards off.

HAIR_TONES = (HAIR, COAT_DARK, mix(HAIR, COAT_DARK, 0.5), mix(COAT_DARK, COAT, 0.45))  # the skirt, legs, throat
TOP_TONES = (COAT, mix(COAT, COAT_TOP, 0.5), COAT_TOP, mix(COAT_DARK, COAT, 0.5))  # the mane and upper coat
HAIR_DENSITY = 1.0  # cards per spot of the layout: 1.0 is about 500 on the adult


def _cast(V, T, p, d):
    """surface_hit, with the triangle it hit."""
    P = V[T]
    e1, e2 = P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]
    h = np.cross(d, e2)
    det = np.einsum("ij,ij->i", e1, h)
    ok = np.abs(det) > 1e-12
    inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
    s = p - P[:, 0]
    bu = np.einsum("ij,ij->i", s, h) * inv
    q = np.cross(s, e1)
    bv = (q @ d) * inv
    dist = np.einsum("ij,ij->i", e2, q) * inv
    hit = ok & (bu >= 0) & (bv >= 0) & (bu + bv <= 1) & (dist > 0)
    if not hit.any():
        return None, None, None
    i = np.flatnonzero(hit)[np.argmin(dist[hit])]
    n = unit(np.cross(e1[i], e2[i]))
    return p + d * dist[i], (n if n @ d < 0 else -n), i


def hair_layout(mod, size=1.0, tones=HAIR_TONES, top=TOP_TONES, seed=7, dense=HAIR_DENSITY):
    """The hair cards for a mammoth module (this one or the calf): a list of
    (bone, base, direction, length, width, rgb, kind) in the trace's metres,
    and each card's way across. size scales the lengths and widths."""
    V, T, _ = mod.build(0, rest=True)
    V = V / mod.SCALE
    tags = list(mod.TAGS)
    s1, b1 = mod.RANGES["skin"][1], mod.RANGES["body"][1]
    T = T[~((T >= s1) & (T < b1)).any(1)]  # cast onto the body's skin, not its tufts and blades
    J = {b: np.array(j) for b, _, j, _ in mod.BONES if j is not None}
    rng = np.random.default_rng(seed)
    out, sides = [], []
    step = 1.0 / math.sqrt(dense)

    def r(a, b):
        return float(rng.uniform(a, b))

    def bone_of(ti, hit):
        tag = tags[T[ti][0]].split(":")[0]
        bones = tag.split("+")
        if len(bones) == 2 and bones[1] in J and hit[1] < J[bones[1]][1]:
            return bones[1]
        return bones[0]

    def add(p, d, ok, ln, w, lean=(0.0, 0.0, 0.0), out_k=0.1, twist=0.3, pal=None, flat=False):
        hit, n, ti = _cast(V, T, np.asarray(p, float), unit(np.asarray(d, float)))
        if hit is None:
            return
        bone = bone_of(ti, hit)
        if bone not in ok:
            return
        n = -n if n @ d > 0 else n  # out of the skin
        lean = np.asarray(lean, float)
        if flat:  # along the skin: the lean laid into the surface's plane, falling back where it points in
            lean = lean - n * (n @ lean)
            lean = unit(lean) if np.linalg.norm(lean) > 0.2 else np.array([0.0, 0.0, 1.0])
        run = lean + n * out_k
        run = unit(run)
        base = hit - n * 0.03  # the root sunk, so a card turned about its run doesn't show its corner
        side = unit(np.cross(run, n)) if abs(run @ n) < 0.98 else unit(np.cross(run, X))
        a = r(-twist, twist)  # turn the card about its run, so the coat has depth from every side
        side = unit(side * math.cos(a) + np.cross(run, side) * math.sin(a))
        pal = pal or tones
        col = pal[int(rng.integers(len(pal)))]
        out.append((bone, tuple(round(float(v), 3) for v in base), tuple(round(float(v), 3) for v in run),
                    round(ln * size * r(0.85, 1.15), 3), round(w * size * r(0.9, 1.1), 3),
                    tuple(int(round(v * 255)) for v in col), "hair"))
        sides.append(tuple(round(float(v), 4) for v in side))

    legs_up = [b for b in J if b.startswith("leg_") and not b.endswith("_low")]
    zf, zh = J[legs_up[0]][2], [J[b][2] for b in legs_up if b.startswith("leg_h")][0]
    # the skirt: from the lower flanks, down and a little back, longest low and mid-belly
    for side in (-1, 1):
        for z in np.arange(-1.15, 1.50, 0.13 * step):
            end = 0.8 if (z < -0.9 or z > 1.2) else 1.0
            for y, ln in ((1.30, 0.80), (1.55, 0.70), (1.80, 0.55)):
                add((side * 3.0, y + r(-0.06, 0.06), z + r(-0.04, 0.04)), (-side, 0.0, 0.0), {"body"} | set(legs_up),
                    ln * end, 0.21, lean=(side * 0.05, -1.0, 0.18), out_k=0.12)
    # under the belly: hanging straight down
    for x in (-0.45, -0.15, 0.15, 0.45):
        for z in np.arange(-0.95, 1.20, 0.18 * step):
            add((x + r(-0.05, 0.05), 0.3, z + r(-0.05, 0.05)), UP, {"body"}, 0.50, 0.20, lean=(x * 0.3, -1.0, 0.15),
                out_k=0.0, twist=1.2)
    # the mane down the hump and the crest of the neck, lying back and falling to the sides
    for x in np.linspace(-0.60, 0.60, 6):
        for z in np.arange(-1.40, 0.50, 0.15 * step):
            hump = math.exp(-((z + 0.6) / 0.6) ** 2)
            add((x + r(-0.04, 0.04), 8.0, z + r(-0.04, 0.04)), -UP, {"body", "head"}, 0.40 + 0.16 * hump, 0.28,
                lean=(x * 1.2, -0.25 - abs(x) * 0.8, 1.0), out_k=0.35, pal=top)
    # the under-coat: short wide cards laid close along the skin all over the back, hump,
    # crest of the neck and upper flanks, in overlapping rows, so no facet shows between the
    # longer locks over them (2026-12-17: "fill the coat")
    for z in np.arange(-1.45, 1.55, 0.09 * step):
        y_top = float(np.interp(z, [b[0] for b in mod.BODY], [b[1] for b in mod.BODY]))
        y_bot = float(np.interp(z, [b[0] for b in mod.BODY], [b[2] for b in mod.BODY]))
        c = np.array([0.0, max(y_bot + 0.55 * (y_top - y_bot), 1.6), z])
        for a in np.arange(-105.0, 105.1, 10.5):
            t = math.radians(a + r(-4, 4))
            o = np.array([math.sin(t), math.cos(t), 0.0])
            add(c + o * 4.0, -o, {"body", "head"} | set(legs_up), 0.40, 0.42,
                lean=(math.sin(t) * 0.5, -1.0, 0.7), out_k=0.12, twist=0.15, pal=top, flat=True)
    # the shoulders and upper flanks: long hair falling over the shoulder mass, shorter behind
    for side in (-1, 1):
        for z in np.arange(-1.15, 1.40, 0.14 * step):
            sh = z < -0.3
            for y in ((2.10, 2.45, 2.80) if sh else (2.00, 2.30, 2.60)):
                add((side * 3.0, y + r(-0.05, 0.05), z + r(-0.04, 0.04)), (-side, 0.0, 0.0), {"body", "head"},
                    0.62 if sh else 0.48, 0.28, lean=(side * 0.05, -1.0, 0.25), out_k=0.25, pal=top)
    # the rump: hair falling over the back of the haunches either side of the tail
    for x in (-0.55, -0.35, 0.35, 0.55):
        for y in np.arange(1.55, 2.45, 0.22 * step):
            add((x + r(-0.04, 0.04), y + r(-0.04, 0.04), 6.0), (0.0, 0.0, -1.0), {"body"} | set(legs_up), 0.55, 0.22,
                lean=(x * 0.3, -1.0, 0.15), out_k=0.2, pal=top if y > 2.1 else None)
    # the upper legs: hair falling over the knees, all round but the inside
    for b in legs_up:
        c = J[b]
        sx = 1.0 if c[0] > 0 else -1.0
        for ang in (-80, -40, 0, 40, 80, 130):
            a = math.radians(ang)
            o = np.array([sx * math.cos(a) if abs(ang) < 100 else sx * 0.3, 0.0, -math.sin(a)])
            o = unit(o)
            for y in (0.95, 1.15, 1.35):
                add(np.array([c[0], y + r(-0.04, 0.04), c[2]]) + o * 2.0, -o, {b}, 0.40, 0.18,
                    lean=(0.0, -1.0, 0.05), out_k=0.15)
    # under the throat and chin
    for x in (-0.30, -0.10, 0.10, 0.30):
        for z in np.arange(-1.10, -1.85, -0.14 * step):
            if z < -1.6 and abs(x) > 0.2:
                continue
            add((x + r(-0.03, 0.03), 0.3, z + r(-0.03, 0.03)), UP, {"head"}, 0.45, 0.18, lean=(x * 0.3, -1.0, 0.1),
                out_k=0.0, twist=1.2)
    # the crown's tuft: lying back and out, lifting a little
    for x in (-0.30, -0.10, 0.10, 0.30):
        for z in (-1.82, -1.68, -1.54):
            add((x + r(-0.03, 0.03), 8.0, z + r(-0.03, 0.03)), -UP, {"head"}, 0.34, 0.16,
                lean=(x * 1.6, -0.1, 0.8), out_k=0.5, pal=top)
    # the tail's end: a tassel hanging from its last rings
    tv = V[[i for i, t in enumerate(tags) if t.split(":")[0] == "tail"]]
    tip = tv[np.argsort(tv[:, 1])[:6]].mean(0)
    for q in range(7):
        a = 2 * math.pi * q / 7
        o = np.array([math.cos(a), 0.0, math.sin(a)])
        base = tip + UP * 0.16 + o * 0.03
        run = unit(-UP + o * 0.25)
        side = unit(np.cross(run, o))
        out.append(("tail", tuple(round(float(v), 3) for v in base), tuple(round(float(v), 3) for v in run),
                    round(0.30 * size * r(0.85, 1.15), 3), round(0.10 * size, 3),
                    tuple(int(round(v * 255)) for v in tones[q % len(tones)]), "hair"))
        sides.append(tuple(round(float(v), 4) for v in side))
    return out, sides


def card_quads(cards, sides):
    """Each card's four corners (base left, base right, tip right, tip left)
    in the trace's frame, with its rgb and kind, as export.py reads them."""
    out = []
    for (bone, base, d, ln, w, col, kind), s in zip(cards, sides):
        b, d, s = np.array(base, float), np.array(d, float), np.array(s, float)
        out.append((np.array([b - s * w / 2, b + s * w / 2, b + d * ln + s * w * 0.45, b + d * ln - s * w * 0.45]),
                    col, kind))
    return out


FEATHERS, _SIDES = hair_layout(sys.modules[__name__])


def feather_quads():
    return card_quads(FEATHERS, _SIDES)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    print(len(FEATHERS), "hair cards:", {b: sum(1 for c in FEATHERS if c[0] == b) for b in sorted({c[0] for c in FEATHERS})})

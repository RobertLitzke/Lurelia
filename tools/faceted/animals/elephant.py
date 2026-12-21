"""African elephant, traced from refs/elephant_sheet.jpeg (the user's four-view sheet).

Started from the mammoth (mammoth.py): the trunk as its own skin on the head's
last ring, tusks, column legs on round feet with toenails. Traced from the
side, top and front panels at 4.2 m from the front of the hanging trunk to the
back of the rump, which puts the crown at 2.95 m. An African elephant, not a
mammoth: huge flat ears on the ear bones (thin two-sided fans seated against
the back of the skull, swept out and back as the front and top panels show
them), a back that dips behind the shoulder and rises a little to the hips
with no hump, a domed forehead falling to the trunk, short tusks curving
forward, a thin tail with a sparse tuft, and grey skin with a faint warm cast.

The panels' backdrop is the coat's grey, so every cut but one took the floor
or the gaps between the legs in: the masks (refs/elephant_*_mask.png) are a
flood fill from the crop's border through everything but the sheet's dark
outline stroke (luminance under 0.22 side and front, 0.28 top).

The elephant's rig (library/creatures/elephant.json) has a neck bone, a head,
two ear bones, two-bone legs and a tail, and no trunk bone: the trunk is a
second skin sharing the head's last ring and is tagged `head` as the head is
(the tapir's proboscis). The graze motor turns any neck bone 1.3 rad, which
would bury a short elephant neck's head under the chest, so the neck joint
sits low behind the head joint and `FEED` lifts the head back on it.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "elephant"
TITLE = "African elephant"
GAME_CREATURE = "elephant"
# Traced at 4.2 m trunk to rump, 2.95 m at the crown (a big cow or young
# bull). The voxel elephant is 2.7 m tall and only 3.2 m long with its trunk
# and tail, so no one scale matches both: SCALE matches its height.
SCALE = 0.92
HEAD_FOCUS = (0.0, 2.30 * SCALE, -1.95 * SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/elephant_sheet.jpeg", crop=(1340, 130, 2290, 745), mask="refs/elephant_side_mask.png",
                 nose_px=75, rump_px=900, ground_px=601, nose_z=-2.50, length=4.2),
    # widths only: the top panel lays the trunk out ahead and sweeps the ears back. At the side
    # panel's scale (the front panel is too), placed by the back of the rump.
    "top": dict(image="refs/elephant_sheet.jpeg", crop=(130, 870, 1210, 1330), mask="refs/elephant_top_mask.png",
                nose_px=100, rump_px=925, mid_px=231, nose_z=-2.50, length=4.2),
}

COAT = rgb(142, 132, 122)
COAT_TOP = rgb(166, 155, 142)   # the back, where the light falls
COAT_LOW = rgb(116, 107, 99)
BELLY = rgb(96, 88, 83)
FACE = rgb(146, 136, 126)
TRUNK = rgb(124, 115, 107)
TRUNK_RIDGE = rgb(108, 100, 93)  # the folds across the trunk
TRUNK_TIP = rgb(96, 86, 80)
MOUTH = rgb(72, 62, 60)
LEG = rgb(122, 113, 105)
HIND_LEG = rgb(114, 105, 98)
FOOT = rgb(136, 127, 118)
NAIL = rgb(170, 162, 150)
EAR = rgb(152, 141, 130)        # the ear's back, seen from the side
EAR_IN = rgb(150, 132, 126)     # the face toward the shoulder, faintly pink
EAR_EDGE = rgb(128, 118, 110)
TUSK_BASE = rgb(196, 182, 156)
TUSK = rgb(232, 222, 200)
TUSK_TIP = rgb(242, 236, 220)
HAIR = rgb(58, 50, 46)          # the tail's tuft
EYE = rgb(20, 15, 13)
LID = rgb(92, 84, 78)
ACCENTS = [EYE, LID, NAIL]


def moss(c):
    """A colour for a body face at c, or None: the fae form paints moss along the back."""
    return None


def back_extras(m, BV, BT, level):
    """Parts seated on the body (BV, BT): none here; the fae form's moss clumps."""
    return None


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: tops and the belly from the side view, widths from the top view
    (-1.28, 2.62, 1.55, 0.50, 0.55),  # chest front, under the neck
    (-1.08, 2.80, 1.38, 0.62, 0.50),
    (-0.82, 2.86, 1.27, 0.68, 0.50),  # withers, under the shoulder mass
    (-0.18, 2.75, 1.10, 0.69, 0.60),  # the dip in the back
    (0.20, 2.77, 1.03, 0.75, 0.62),   # ribs, full
    (0.55, 2.85, 1.03, 0.80, 0.58),   # the hips, the back's second high point
    (0.90, 2.77, 1.14, 0.73, 0.52),   # under the haunch mass
    (1.42, 2.43, 1.40, 0.59, 0.50),
    (1.58, 2.20, 1.50, 0.46, 0.50),
    (1.68, 1.98, 1.62, 0.26, 0.50),   # the back of the rump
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
    col = mix(COAT, COAT_TOP, smooth(2.45, 2.85, c[1]))
    col = mix(col, COAT_LOW, smooth(1.75, 1.35, c[1]))
    col = mix(col, BELLY, smooth(1.30, 1.08, c[1]))
    mc = moss(c)
    return col if mc is None else mc


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 3, 5, 6, 8, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))])
             for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 2.20, -1.36), end=(0, 1.80, 1.72), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head, trunk


NECK = [  # z, crest, throat, half-width: short and thick, hidden behind the ears
    (-1.00, 2.80, 1.45, 0.60),
    (-1.20, 2.82, 1.55, 0.54),
    (-1.40, 2.76, 1.72, 0.40),  # on into the head: its back ring leans forward at the top
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.85), (w, a * 0.15), (w * 0.94, -b * 0.45), (w * 0.60, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))
    skin(m, rings, body_colour, start="flat", end="flat", jitter=0.010 if level == 0 else 0.006, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.32, -1.32])
HEAD_NOSE = np.array([0.0, 1.95, -2.24])  # the trunk's root: the head's last ring


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, brow, eye line, cheek, jaw, chin: a broad dome over a short deep jaw."""
    return [(0, a), (brow * w, 0.72 * a), (w, 0.15 * a), (0.97 * w, -0.40 * b), (jaw * w, -0.82 * b), (0, -b)]


# s along the head: half-width, above the axis, below it, brow, jaw. Heights
# cast square to the axis onto the side view's outline (forehead and jaw),
# widths from the front panel (0.48 at the eyes) and the top view.
HEAD = [
    (0.00, (0.42, 0.58, 0.67, 0.85, 0.80)),  # the back of the skull, under the ear's root
    (0.25, (0.46, 0.68, 0.625, 0.88, 0.82)),  # the crown
    (0.65, (0.42, 0.54, 0.45, 0.90, 0.75)),  # the eyes
    (0.82, (0.33, 0.40, 0.39, 0.92, 0.75)),
    (1.00, (0.23, 0.24, 0.24, 0.95, 0.85)),  # the trunk's root
]
HEAD_FAR = (0, 1, 2, 4)

# The trunk, ring by ring from the head's last ring: its front and back edge
# on the side view (z, y) and its half-width. It hangs nearly straight, then
# curls forward and back up at the tip, 0.36 m off the ground at rest.
TRUNK_RINGS = [
    ((-2.45, 1.70), (-2.13, 1.60), 0.170),
    ((-2.46, 1.25), (-2.16, 1.25), 0.145),
    ((-2.38, 0.68), (-2.16, 0.70), 0.115),
    ((-2.27, 0.45), (-2.10, 0.61), 0.108),
    ((-2.03, 0.37), (-2.04, 0.55), 0.098),
]
TRUNK_FAR = (0, 1, 3, 4)
TRUNK_TIP_PT = np.array([0.0, 0.48, -1.91])
T_HALF = [(0, 1.0), (0.80, 0.70), (1.0, 0.0), (0.96, -0.50), (0.60, -0.88), (0, -1.0)]

EYE_S = 0.60
EYE_UP = 0.15


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    jit = 0.006 if level == 0 else 0.0

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        side_j = min(j, k - 1 - j)  # 0 top, 2 eye line, 5 chin
        if side_j >= 4 and s >= 0.55:
            return MOUTH  # the mouth and chin under the trunk's root
        if side_j >= 4:
            return COAT_LOW
        base = mix(FACE, COAT_TOP, smooth(2.55, 2.85, c[1]))
        return base

    skin(m, rings, col, start=head_at(-0.12), end="flat", jitter=jit, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # The trunk: a second skin on the head's last ring (same seed, jitter and
    # organic, so the ring slides alike in both), across along the head
    # frame's u (it points to -x) so its points pair up with the head's.
    trows = TRUNK_RINGS if level == 0 else [TRUNK_RINGS[i] for i in TRUNK_FAR]
    prings = [rings[-1]]
    for (fz, fy), (bz, by), w in trows:
        front, back = np.array([0.0, fy, fz]), np.array([0.0, by, bz])
        mid, half = (front + back) / 2, (front - back) / 2
        prings.append(np.array([mid + half * hy + fr[-1][1] * hx * w for hx, hy in full_ring(T_HALF)]))
    n = len(prings)

    def tcol(c, i, j):
        if i >= n - 2:
            return TRUNK_TIP
        return TRUNK_RIDGE if (level == 0 and i % 2 == 1) else TRUNK

    skin(m, prings, tcol, start=head_at(0.9), end=TRUNK_TIP_PT, jitter=jit, seed=2, organic=0.6 * ORGANIC)

    # Eyes: seated by a ray in from the side, then turned a little forward
    # (prey, about 25 degrees); a closed lid skirt with the eye sunk inside.
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        c0 = head_at(EYE_S) + v * EYE_UP
        c, nn = surface_hit(HV, HT, c0 + u * side * 1.0, -u * side)
        look = unit(u * side * 0.85 - t * 0.35 + v * 0.05)
        o = unit(nn * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.050 * EYE_K, y * 0.028 * EYE_K - 0.006 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.008, sink=0.004, depth=0.008)
        skin(m, [outer, lid], lambda c, i, j: LID if i <= 0 else EYE, start="flat", end=ball)


EYE_K = 1.3  # the calf's eyes are bigger (elephant_juvenile.py)

TUSK_PATH = [(0.22, 1.80, -1.98), (0.30, 1.62, -2.16), (0.33, 1.46, -2.36), (0.31, 1.35, -2.56),
             (0.25, 1.34, -2.72)]


def tusks(m, level):
    for side in (-1, 1):
        pts = [np.array([x * side, y, z]) for x, y, z in TUSK_PATH]
        if level:
            pts = [pts[i] for i in (0, 1, 3, 4)]
        horn(m, pts, 0.075, 0.032, 4, 0.06, TUSK_BASE, tip_from=0.7, mid_col=TUSK,
             tip_col=TUSK_TIP)


# The ear: a thin two-sided fan from its root at the back of the skull, swept
# out and back. Each row is across the flap at s along it: its top and bottom
# heights from the side view's outline. The front panel puts the outer edge
# 1.30 m out, the side panel 0.98 m back of the root.
EAR_ROOT = np.array([0.38, 0.0, -1.58])
EAR_DIR = unit(np.array([0.68, 0.0, 0.73]))
EAR_LEN = 1.34
EAR_ROWS = [  # s, top, bottom, thickness
    (-0.10, 2.72, 1.98, 0.050),  # sunk in the skull
    (0.02, 2.90, 1.76, 0.045),
    (0.25, 2.91, 1.60, 0.040),
    (0.50, 2.87, 1.65, 0.032),
    (0.75, 2.80, 1.86, 0.025),
    (0.92, 2.62, 2.06, 0.020),
]
EAR_FAR = (0, 1, 2, 4, 5)
EAR_END = (1.00, 2.38)  # s, height of the flap's back point
EAR_TILT = 0.18


def ear(m, level, side):
    """side -1 is the left (-x)."""
    rows = EAR_ROWS if level == 0 else [EAR_ROWS[i] for i in EAR_FAR]
    root = EAR_ROOT * np.array([side, 1, 1])
    d = EAR_DIR * np.array([side, 1, 1])
    n = unit(np.cross(UP, d)) * side * -1.0  # the hollow: forward and out
    if n[2] > 0:
        n = -n
    rings = []
    for s, top, bot, th in rows:
        c = root + d * EAR_LEN * s
        mid = (top + bot) / 2
        cup = th * 1.5  # the flap's middle bows back a little
        # the top edge leans out and forward and the lobe in toward the shoulder, as the
        # front and top panels show the flap from above
        lean = lambda y: n * (y - mid) * EAR_TILT * max(0.0, s)  # noqa: E731
        rings.append(np.array([c + UP * top + lean(top), c + UP * mid + n * th - n * cup, c + UP * bot + lean(bot),
                               c + UP * mid - n * th - n * cup]))
    s_end, y_end = EAR_END
    end = root + d * EAR_LEN * s_end + UP * y_end
    k = len(rings)

    def col(c, i, j):
        if i >= k - 2:
            return EAR_EDGE if j == 3 else mix(EAR_IN, EAR_EDGE, 0.5)
        return EAR if j in (0, 1) else EAR_IN  # the face out and forward is the one side and front show

    skin(m, rings, col, start="flat", end=end)
    return root + UP * 2.35


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach,
# back reach. These are the near legs; the far fore steps 0.30 m forward and
# the far hind 0.58 (leg()). Lateral sizes from the front panel (the legs'
# centres 0.40 m out, 0.45 m across). The fourth row is the bend.


FORE = [
    (0.36, -0.80, 2.40, 0.25, 0.30, 0.30),  # top of the shoulder blade, inside the body
    (0.42, -0.80, 2.00, 0.30, 0.40, 0.36),  # shoulder mass
    (0.43, -0.77, 1.40, 0.28, 0.36, 0.33),  # upper arm
    (0.42, -0.72, 0.80, 0.24, 0.27, 0.26),  # the wrist
    (0.41, -0.71, 0.08, 0.245, 0.28, 0.26),  # the foot flares, toenails
    (0.41, -0.72, 0.0, 0.25, 0.29, 0.26),   # sole
]

HIND = [
    (0.30, 1.08, 2.10, 0.21, 0.28, 0.24),  # hip, inside the body
    (0.40, 1.16, 1.95, 0.27, 0.42, 0.28),  # haunch mass, inside the rump
    (0.42, 1.24, 1.45, 0.27, 0.36, 0.34),  # thigh
    (0.41, 1.30, 0.95, 0.24, 0.26, 0.27),  # knee
    (0.40, 1.34, 0.08, 0.235, 0.25, 0.23),
    (0.40, 1.33, 0.0, 0.24, 0.26, 0.24),
]
LEG_SIDES = 6


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    stride, top = (-0.30, 2.4) if fore else (-0.58, 2.4)
    if side < 0 or rest:  # side -1 is the near side in the side view; rest stands square
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * (k + 0.5) / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    lower = LEG if fore else HIND_LEG

    def col(c, i, j):
        if i >= n - 2:
            front = (c[2] - path[-1][2]) < -0.10
            return NAIL if (front and i == n - 2) else FOOT
        return mix(lower, body_colour(np.array([c[0], max(c[1], 1.4), c[2]])), smooth(1.2, 1.9, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.05, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 2.05, 1.58), (0, 1.92, 1.68), (0, 1.40, 1.72), (0, 0.98, 1.74)]]
    fr = path_frames(path, flip_up=False)
    widths = (0.06, 0.045, 0.030, 0.05)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: HAIR if i >= n - 2 else COAT_LOW, start="flat", end=(0, 0.74, 1.76),
         organic=0.5 * ORGANIC, seed=5)
    # the sparse tuft: three dark blades fanning down from the tail's end
    if level == 0 and TUFT:
        base = path[-1]
        for q, (dx, dz) in enumerate(((-0.04, 0.03), (0.04, 0.03))):
            tip = base + np.array([dx, -0.26 + 0.03 * q, dz])
            ring = np.array([base + np.array([0.03, 0.0, 0.0]), base + np.array([0.0, 0.0, 0.025]),
                             base + np.array([-0.03, 0.0, 0.0])])
            skin(m, [ring], lambda *_: HAIR, start="flat", end=tip)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/elephant.json "rig", the quadruped plan):
# bone, parent, joint in metres on the rest pose (standing square, head
# forward, traced size) and the blend in game metres. Ear joints are worked
# out in build(). The neck joint sits low behind the head joint, so the graze
# motor's 1.3 rad neck turn drops the head joint about 0.4 m nearly straight
# down, and FEED's feed_head lifts the head back on it: the trunk's tip then
# reaches the grass (measured on the posed export).
BONES = [
    ("body", None, (0.0, 2.00, 0.20), 0.0),
    ("neck", "body", (0.0, 2.68, -1.13), 0.40),
    ("head", "neck", (0.0, 2.80, -1.30), 0.08),
    ("ear_l", "head", None, 0.10),
    ("ear_r", "head", None, 0.10),
    ("leg_fl", "body", (-0.42, 2.00, -0.80), 0.35),
    ("leg_fl_low", "leg_fl", (-0.42, 0.80, -0.72), 0.15),
    ("leg_fr", "body", (0.42, 2.00, -0.80), 0.35),
    ("leg_fr_low", "leg_fr", (0.42, 0.80, -0.72), 0.15),
    ("leg_hl", "body", (-0.41, 1.95, 1.18), 0.35),
    ("leg_hl_low", "leg_hl", (-0.41, 0.95, 1.30), 0.15),
    ("leg_hr", "body", (0.41, 1.95, 1.18), 0.35),
    ("leg_hr_low", "leg_hr", (0.41, 0.95, 1.30), 0.15),
    ("tail", "body", (0.0, 2.02, 1.60), 0.08),
]
FEED = {"feed_head": -1.2, "feed_crouch": 0.03}
# export.py's carry() would turn the body's front with the neck. Here the neck turns 1.3 rad
# and the head comes back 1.2, so a carried withers swung forward over the forehead as a horn.
# The neck skin's crest lies past the head joint and rides the head, so nothing opens there.
CARRY = []

TUSKS = True
TUFT = True  # the tail's tuft blades (the calf drops them for its budget)


def turn_head(V, start, end, deg):
    """Turn the head (trunk, ears and tusks with it) about its joint."""
    pivot = np.array(BONES[2][2])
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
    back_extras(m, m.V[-1], m.T[-1] - (m.nv - len(m.V[-1])), level)
    n0 = m.nv
    m.tag = "neck+head"  # never "body+neck" (see the boar)
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    bases = {}
    for side in (-1, 1):
        m.tag = "ear_l" if side < 0 else "ear_r"
        bases[m.tag] = ear(m, level, side)
    if TUSKS:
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
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    if head_turn:
        V = turn_head(V, n1, n2, head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: np.array(b) * SCALE for k, b in bases.items()})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Lowland tapir, traced from refs/tapir_sheet.jpeg (the user's four-view sheet).

Built on the boar's code (boar.py, the same kind of rig) with the capybara's
barrel: a heavy dark grey-brown body higher at the rump than the shoulder, a
short stiff mane from the poll to the withers, a long wedge head ending in a
short drooping proboscis, upright oval ears with pale rims, slim legs on
splayed toes with pale nails, and a stub tail. The sheet's tapir is the
lowland one (no saddle). Traced at 2.0 m nose to rump, 1.13 m at the rump.

The tapir's rig (library/creatures/tapir.json) has a neck, a head, two ear
bones, one bone a leg and a tail, and no trunk bone: the proboscis is its own
skin sharing the head's last ring, tagged `head` as the head is.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "tapir"
TITLE = "Lowland tapir"
GAME_CREATURE = "tapir"
REFS = {
    "side": dict(image="refs/tapir_sheet.jpeg", crop=(1420, 140, 2460, 785), nose_px=30, rump_px=998,
                 ground_px=634, nose_z=-1.24, length=2.0, bg="rows", floor_cut=600),
    # widths only: the top panel's head hangs and is foreshortened, so its body is drawn longer
    "top": dict(image="refs/tapir_sheet.jpeg", crop=(180, 960, 1220, 1320), nose_px=35, rump_px=1000, mid_px=197,
                nose_z=-1.24, length=2.0, bg="rows"),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.92 * SCALE, -0.90 * SCALE)

ORGANIC = 1.0

COAT = rgb(60, 55, 54)
COAT_TOP = rgb(74, 70, 71)     # the grey sheen along the back
COAT_LOW = rgb(45, 40, 38)
BELLY = rgb(33, 29, 27)
MANE = rgb(34, 29, 27)
FACE = rgb(64, 59, 58)
BROW = rgb(74, 70, 70)
CHEEK = rgb(50, 45, 42)
SNOUT = rgb(68, 63, 62)
JAW = rgb(42, 37, 34)
LIP = rgb(150, 130, 116)       # the pale upper lip under the proboscis
NOSE = rgb(92, 76, 71)        # the proboscis tip
NOSTRIL = rgb(34, 27, 25)
EYE = rgb(16, 12, 10)
LEG = rgb(38, 34, 32)
NAIL = rgb(150, 132, 116)      # the pale toenails
EAR_IN = rgb(38, 30, 27)
RIM = rgb(200, 180, 160)       # the ears' pale rims
TAIL = rgb(44, 39, 37)
ACCENTS = [EYE, RIM, NAIL, NOSTRIL, LIP]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side columns between the legs, widths from the top and front panels
    (-0.56, 1.12, 0.62, 0.19, 0.40),    # inside the neck
    (-0.48, 1.12, 0.50, 0.23, 0.40),    # brisket
    (-0.38, 1.11, 0.44, 0.255, 0.55),   # over the fore legs
    (-0.26, 1.10, 0.425, 0.26, 0.60),
    (-0.14, 1.08, 0.43, 0.255, 0.62),   # the crease behind the shoulder
    (0.00, 1.10, 0.42, 0.275, 0.65),    # ribs
    (0.12, 1.12, 0.42, 0.28, 0.65),
    (0.24, 1.13, 0.45, 0.265, 0.62),    # flank hollow
    (0.36, 1.12, 0.50, 0.265, 0.60),    # haunch
    (0.48, 1.08, 0.53, 0.255, 0.60),
    (0.58, 1.02, 0.56, 0.23, 0.58),
    (0.66, 0.95, 0.60, 0.185, 0.50),
    (0.72, 0.87, 0.66, 0.11, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a rounded back, a full barrel, a rounded belly."""
    d = top - bot
    # the five-point section at both levels: the voxel tapir's 722 triangles are the budget
    return [(0, top), (0.74 * w, top - 0.09 * d), (w, top - 0.42 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(0.95, 1.08, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.70, 0.55, c[1]))
    col = mix(col, BELLY, smooth(0.55, 0.45, c[1]))
    return col


def body(m, level):
    rows = [BODY[i] for i in ((0, 1, 2, 4, 5, 7, 8, 10, 11, 12) if level == 0 else (0, 2, 4, 6, 8, 10, 12))]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))])
             for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.86, -0.60), end=(0, 0.78, 0.765),
         jitter=0.007 if level == 0 else 0.004, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.46, 1.14, 0.52, 0.22),
    (-0.62, 1.175, 0.62, 0.175),
    (-0.76, 1.12, 0.74, 0.14),
]
MANE_H = 0.045  # the stiff low mane standing on the crest


def neck_half(a, w, b, mane):
    """A narrow ridge of mane on the crest, full sides, the throat."""
    return [(0.0, a + mane), (w * 0.22, a * 0.95), (w, a * 0.12), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88),
            (0.0, -b)]


def neck(m, level):
    rings = []
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2)]
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        mane = MANE_H if 0 < i else MANE_H * 0.5
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a, mane))]))

    def col(c, *_):
        col = mix(COAT_LOW, COAT, smooth(0.70, 0.90, c[1]))
        mane = smooth(0.03, 0.012, abs(c[0])) * smooth(1.10, 1.15, c[1])
        return mix(col, MANE, 0.75 * mane)

    skin(m, rings, col, start="flat", end=(0, 0.96, -0.80), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.95, -0.68])
HEAD_NOSE = np.array([0.0, 0.855, -1.07])  # the proboscis's root: the head's last ring


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, brow, eye line, cheek, jaw, chin: a narrow crown over deep jowls."""
    return [(0, a), (brow * w, 0.66 * a), (w, 0.05 * a), (0.98 * w, -0.45 * b), (jaw * w, -0.86 * b), (0, -b)]


# s along the head: half-width, above the axis, below it, brow, jaw; heights from the side
# view's outline, widths from the front and top panels.
HEAD = [
    (-0.12, (0.14, 0.17, 0.22, 0.86, 0.80)),   # inside the neck
    (0.10, (0.16, 0.24, 0.235, 0.86, 0.81)),   # the jowls, under the ears
    (0.40, (0.15, 0.22, 0.17, 0.86, 0.80)),
    (0.72, (0.112, 0.18, 0.155, 0.88, 0.86)),  # the eyes
    (1.00, (0.086, 0.13, 0.145, 0.92, 0.90)),  # the proboscis's root
]

# the proboscis, ring by ring from the head's last ring: its top and bottom points traced on the
# side view (z, y), and its half-width. The rings lean forward as it droops.
PROBOSCIS = [
    ((-1.16, 0.902), (-1.11, 0.655), 0.072),
    ((-1.235, 0.752), (-1.19, 0.632), 0.053),
]
NOSE_TIP = np.array([0.0, 0.672, -1.236])
P_HALF = [(0, 1.0), (0.80, 0.70), (1.0, 0.0), (0.96, -0.50), (0.60, -0.88), (0, -1.0)]

EYE_S = 0.66
EYE_UP = 0.043


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 4)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    jit = 0.003 if level == 0 else 0.0

    def col(c, i, j):
        s = ss[min(max(i, 0), len(ss) - 1)]
        side_j = min(j, k - 1 - j)  # 0 top, 2 eye line, 4 chin
        if side_j >= 4:
            return JAW
        if side_j == 3:
            return CHEEK
        if s >= 0.55:
            return SNOUT
        if side_j <= 0:
            return BROW if s > 0.25 else mix(FACE, MANE, 0.4)
        return FACE

    skin(m, rings, col, start=head_at(-0.25), end="flat", jitter=jit, seed=2,
         organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # The proboscis: a second skin on the head's last ring (same seed, so the ring slides and
    # jitters alike in both), curving down to a blunt tip.
    prings = [rings[-1]]
    for (tz, ty), (bz, by), w in PROBOSCIS:
        top, bot = np.array([0.0, ty, tz]), np.array([0.0, by, bz])
        mid, half = (top + bot) / 2, (top - bot) / 2
        # across along the head frame's u (it points to -x), so ring points pair up with the head's
        prings.append(np.array([mid + half * fy + fr[-1][1] * fx * w for fx, fy in full_ring(P_HALF)]))
    n = len(prings)

    def pcol(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= n - 1:
            return NOSTRIL if side_j in (2, 3) else NOSE  # the blunt tip, the nostrils low on its front
        if i == n - 2:
            return mix(SNOUT, NOSE, 0.6)
        if side_j == 3 and i <= 0:
            return mix(LIP, SNOUT, 0.5)  # the pale lip under the proboscis's root
        if side_j >= 4:
            return JAW
        return SNOUT

    skin(m, prings, pcol, start=head_at(0.9), end=NOSE_TIP, jitter=jit, seed=2, organic=0.6 * ORGANIC)

    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (prey: about 25 degrees)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, nn = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.8 - t * 0.3 + v * 0.05)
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
            ring.append((x * 0.024, y * 0.015 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        # one closed shell: the skirt from under the face up to the lid, then the eye sunk inside it
        skin(m, [outer, lid], lambda c, i, j: FACE * 0.6 if i <= 0 else EYE, start="flat", end=ball)


EAR_BASE = np.array([0.095, 1.09, -0.77])
EAR_TIP = np.array([0.215, 1.245, -0.745])  # front panel: tips at +-0.24, 1.24 up; side: upright over the poll


def ear(m, level, side):
    """Upright and oval, out from the sides of the crown, the hollow forward and out, a pale rim."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.8 * sx, -0.5, -0.55]))  # square to the splayed axis: out, a little down and forward
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.024, 0.016), (0.10, 0.06, 0.022), (0.45, 0.074, 0.022), (0.78, 0.06, 0.018),
            (0.96, 0.022, 0.01)]
    rows = [rows[i] for i in ((0, 2, 4) if level == 0 else (0, 2))]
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
        if f > 0.82:
            return RIM
        if j in (0, 2) and f > 0.1:
            return RIM
        if j == 1 and f > 0.05:
            return EAR_IN
        return COAT

    skin(m, rings, col, start="flat", end=base + axis * L * 1.03)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.11, -0.36, 0.92, 0.07, 0.12, 0.12),     # top of the shoulder blade, inside the body
    (0.13, -0.38, 0.68, 0.085, 0.15, 0.14),    # shoulder mass, tucked inside the five-point barrel
    (0.145, -0.40, 0.50, 0.078, 0.10, 0.10),   # elbow
    (0.145, -0.41, 0.33, 0.066, 0.08, 0.075),  # forearm
    (0.14, -0.415, 0.18, 0.056, 0.065, 0.06),  # knee
    (0.14, -0.42, 0.09, 0.054, 0.06, 0.055),   # cannon
    (0.14, -0.43, 0.035, 0.06, 0.078, 0.06),   # foot
    (0.14, -0.44, 0.0, 0.066, 0.085, 0.062),   # sole, the toes forward
]


HIND = [
    (0.12, 0.42, 0.92, 0.08, 0.14, 0.14),      # hip, inside the body
    (0.13, 0.46, 0.66, 0.095, 0.18, 0.17),     # haunch
    (0.145, 0.53, 0.45, 0.085, 0.11, 0.11),    # stifle
    (0.145, 0.59, 0.30, 0.068, 0.085, 0.09),   # gaskin
    (0.14, 0.60, 0.20, 0.055, 0.06, 0.065),    # hock
    (0.14, 0.59, 0.10, 0.05, 0.06, 0.058),     # cannon
    (0.14, 0.585, 0.035, 0.058, 0.072, 0.06),  # foot
    (0.14, 0.58, 0.0, 0.064, 0.08, 0.064),     # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 2, 4, 6, 7) if level == 0 else (0, 1, 4, 7)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far fore leg stands behind the near one,
    # the far hind leg steps forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.10, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.27, 1.1))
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
    zf = path[-1][2]

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.03 and c[2] < zf - 0.03:
            return NAIL  # the toes' pale nails, at the front of the foot
        return mix(LEG, body_colour(c), smooth(0.50, 0.68, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """A stub rooted inside the rump, hanging close behind it."""
    path = [(0, 0.88, 0.68), (0, 0.86, 0.745), (0, 0.79, 0.775), (0, 0.70, 0.785)]
    widths = (0.04, 0.034, 0.028, 0.022)
    keep = (0, 2, 3) if level == 0 else (0, 3)
    path, widths = [path[i] for i in keep], [widths[i] for i in keep]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(3, w, w * 0.8, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, widths)]
    skin(m, rings, lambda *_: TAIL, start="flat", end=(0, 0.63, 0.78), organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.95, -0.50])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.50, -0.68, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The tapir's rig (library/creatures/tapir.json): neck, head, two ear bones, one bone a leg
# and a tail. Joints in metres on the rest pose.
BONES = [
    ("body", None, (0.0, 0.80, 0.0), 0.0),
    ("neck", "body", (0.0, 0.80, -0.42), 0.25),
    ("head", "neck", (0.0, 0.98, -0.68), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.17, 0.80, -0.38), 0.14),
    ("leg_fr", "body", (0.17, 0.80, -0.38), 0.14),
    ("leg_hl", "body", (-0.16, 0.84, 0.45), 0.14),
    ("leg_hr", "body", (0.16, 0.84, 0.45), 0.14),
    ("tail", "body", (0.0, 0.88, 0.70), 0.03),
]

FEED = {"feed_head": -0.65}  # nose tip 1.5 cm off the grass, 0.38 m ahead of the fore toes (measured on the posed export)


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    # "neck+head", never "body+neck" or "body+neck+head" (see the boar)
    m.tag = "neck+head"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # side 1 puts the ear at -x, the left
        ear(m, level, side)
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

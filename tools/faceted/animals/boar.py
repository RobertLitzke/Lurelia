"""Wild boar, traced from refs/boar_sheet.jpeg (the user's four-view sheet).

Built on the aurochs's code (aurochs.py): a short-legged barrel with a high
bristly crest from the poll over the withers, a long wedge head ending in a
pink nose disc, small curved tusks, pointed ears out to the sides and a thin
tail with a dark tuft. Traced at 1.5 m nose to rump, 0.95 m at the withers
(the crest standing to 1.0).

The boar's rig (library/creatures/boar.json) has one bone a leg, ear bones,
a neck and a tail, so the legs are single-bone skins.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "boar"
TITLE = "Wild boar"
GAME_CREATURE = "boar"
REFS = {
    "side": dict(image="refs/boar_sheet.jpeg", crop=(1420, 150, 2440, 780), nose_px=34, rump_px=923,
                 ground_px=622, nose_z=-0.93, length=1.5, bg="sat"),
    # widths only: the feet and the cast shadow widen its lower edge
    "top": dict(image="refs/boar_sheet.jpeg", crop=(200, 980, 1220, 1330), nose_px=22, rump_px=922, mid_px=190,
                nose_z=-0.93, length=1.5, bg="sat"),
}
SCALE = 0.87  # the voxel boar: 1.29 m nose to rump and 0.88 m to the crest, against 1.5 and 1.0 traced
HEAD_FOCUS = (0.0, 0.62 * SCALE, -0.75 * SCALE)

ORGANIC = 1.0

COAT = rgb(140, 106, 78)
COAT_TOP = rgb(156, 122, 90)
COAT_LOW = rgb(92, 70, 54)
BELLY = rgb(62, 46, 37)
CREST = rgb(96, 68, 49)        # the dark bristles along the spine
SHOULDER = rgb(150, 116, 87)
FACE = rgb(152, 113, 81)
BROW = rgb(160, 126, 95)
CHEEK = rgb(176, 144, 112)     # the pale jowl behind the mouth
SNOUT = rgb(128, 95, 72)
JAW = rgb(74, 56, 44)
PAD = rgb(196, 134, 124)       # the pink nose disc
PAD_SIDE = rgb(122, 82, 68)
EYE = rgb(20, 14, 10)
LEG = rgb(88, 70, 57)
HOOF = rgb(52, 42, 36)
TUSK = rgb(232, 218, 188)
TUSK_TIP = rgb(246, 240, 226)
EAR_IN = rgb(64, 48, 40)
TUFT = rgb(50, 40, 34)
ACCENTS = [PAD, EYE, HOOF, TUSK, TUSK_TIP]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel, crest): side columns between the legs, widths from the top panel
    (-0.52, 0.86, 0.47, 0.20, 0.35, 0.05),   # inside the neck
    (-0.44, 0.91, 0.40, 0.24, 0.35, 0.05),   # brisket
    (-0.33, 0.94, 0.36, 0.255, 0.40, 0.045),  # under the shoulder mass
    (-0.22, 0.95, 0.34, 0.265, 0.45, 0.04),
    (-0.12, 0.93, 0.33, 0.245, 0.50, 0.035),  # the crease behind the shoulder
    (0.00, 0.89, 0.32, 0.255, 0.56, 0.02),   # ribs
    (0.12, 0.875, 0.32, 0.25, 0.56, 0.005),
    (0.24, 0.87, 0.34, 0.22, 0.50, 0.0),     # flank hollow
    (0.36, 0.86, 0.39, 0.235, 0.45, 0.0),    # haunch
    (0.46, 0.80, 0.42, 0.22, 0.45, 0.0),
    (0.54, 0.74, 0.46, 0.19, 0.50, 0.0),
    (0.59, 0.67, 0.51, 0.12, 0.50, 0.0),
]


def section(top, bot, w, keel, crest, level):
    """Half-profile, spine to belly: a ridge of bristles on the spine, a rounded barrel, a keel."""
    d = top - bot
    if level == 0:
        return [(0, top + crest), (0.22 * w, top - 0.03 * d), (0.80 * w, top - 0.15 * d), (w, top - 0.45 * d),
                (0.92 * w, top - 0.72 * d), (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top + crest), (0.75 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(0.72, 0.86, c[1]))
    col = mix(col, SHOULDER, smooth(-0.10, -0.32, c[2]) * smooth(0.55, 0.75, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.55, 0.42, c[1]))
    col = mix(col, BELLY, smooth(0.42, 0.34, c[1]))
    # the dark crest down the spine: broad over the withers, gone by the loins
    half = np.interp(c[2], [-0.55, -0.3, 0.0, 0.2, 0.4], [0.09, 0.08, 0.05, 0.03, 0.0])
    half = max(half, 1e-3)
    crest = smooth(half, half * 0.4, abs(c[0])) * smooth(0.78, 0.88, c[1])
    return mix(col, CREST, 0.85 * crest)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, cr, level))])
             for z, top, bot, w, k, cr in rows]
    skin(m, rings, body_colour, start=(0, 0.66, -0.56), end=(0, 0.60, 0.61), jitter=0.007 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.44, 0.95, 0.42, 0.22),
    (-0.53, 0.95, 0.44, 0.20),
    (-0.62, 0.86, 0.50, 0.15),
]


def neck_half(a, w, b):
    """The crest a ridge of bristles on top, full sides, the throat."""
    return [(0.0, a), (w * 0.30, a * 0.86), (w, a * 0.15), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2) if level == 0 else (0, 2))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(COAT_LOW, COAT, smooth(0.52, 0.70, c[1]))
        crest = smooth(0.09, 0.03, abs(c[0])) * smooth(0.84, 0.92, c[1])
        return mix(col, CREST, 0.85 * crest)

    skin(m, rings, col, start="flat", end=(0, 0.70, -0.66), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.70, -0.58])
HEAD_NOSE = np.array([0.0, 0.505, -0.935])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, chin: a flat forehead over a deep jowl."""
    return [(0, a), (0.62 * w, 0.95 * a), (brow * w, 0.62 * a), (w, 0.05 * a), (0.96 * w, -0.45 * b),
            (jaw * w, -0.85 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths from the front and top panels.
HEAD = [
    (-0.12, (0.15, 0.17, 0.22, 0.90, 0.80)),
    (0.05, (0.16, 0.17, 0.26, 0.92, 0.80)),   # jowls under the ears
    (0.22, (0.15, 0.13, 0.22, 0.95, 0.80)),   # the eyes
    (0.40, (0.115, 0.09, 0.19, 0.92, 0.80)),
    (0.60, (0.085, 0.066, 0.15, 0.92, 0.85)),
    (0.80, (0.072, 0.04, 0.10, 0.95, 0.90)),
    (0.93, (0.072, 0.038, 0.075, 0.98, 0.95)),  # the nose disc's rim
]


EYE_S = 0.17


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
            return CHEEK  # the pale jowl
        if s >= 0.55:
            return SNOUT
        if side_j <= 1:
            return BROW if s > 0.1 else mix(FACE, CREST, 0.5)
        return FACE

    skin(m, rings, col, start=head_at(-0.25), end=head_at(1.0) + fr[-1][0] * 0.004, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = HEAD[2][1]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (prey: about 25 degrees)
        c0 = head_at(EYE_S) + v * 0.060
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.8 - t * 0.3 + v * 0.05)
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
            ring.append((x * 0.025, y * 0.016 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        skin(m, [outer, lid], lambda *_: FACE * 0.6)
        skin(m, [lid], lambda *_: EYE, end=ball)


EAR_BASE = np.array([0.07, 0.83, -0.58])
EAR_TIP = np.array([0.20, 0.985, -0.52])  # front panel: tips at +-0.24, 0.94 up; side: over the poll


def ear(m, level, side):
    """Out, up and back from the back of the skull, pointed, the hollow forward and out."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.35 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.34, 0.02, 0.015), (0.10, 0.065, 0.025), (0.45, 0.068, 0.022), (0.80, 0.035, 0.014)]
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


def tusk(m, level, side):
    """A small curved cone out of the upper lip, up and back, sunk into the snout."""
    s = np.array([side, 1.0, 1.0])
    pts = [(0.045, 0.49, -0.80), (0.080, 0.50, -0.81), (0.105, 0.53, -0.812), (0.116, 0.565, -0.80),
           (0.112, 0.592, -0.782)]
    widths = [0.017, 0.015, 0.012, 0.009, 0.006]
    if level:
        pts, widths = [pts[i] for i in (0, 2, 4)], [widths[i] for i in (0, 2, 4)]
    pts = np.array([s * np.array(p) for p in pts])
    fr = transport(pts)
    rings = [place(p, u, v, poly(4 if level == 0 else 3, w, w)) for p, (t, u, v), w in zip(pts, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUSK_TIP if i >= n - 2 else TUSK, start="flat",
         end=pts[-1] + fr[-1][0] * 0.02)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.13, -0.27, 0.80, 0.07, 0.10, 0.10),    # top of the shoulder blade, inside the body
    (0.165, -0.27, 0.62, 0.10, 0.13, 0.13),   # shoulder mass
    (0.165, -0.24, 0.45, 0.085, 0.11, 0.10),  # upper arm, elbow
    (0.14, -0.205, 0.30, 0.062, 0.07, 0.08),  # forearm, bristly behind
    (0.13, -0.215, 0.17, 0.048, 0.05, 0.05),  # knee
    (0.125, -0.22, 0.09, 0.043, 0.043, 0.043),  # cannon
    (0.125, -0.23, 0.04, 0.046, 0.05, 0.045),  # pastern
    (0.125, -0.25, 0.0, 0.05, 0.06, 0.04),    # hoof
]


HIND = [
    (0.13, 0.40, 0.78, 0.07, 0.12, 0.12),     # hip, inside the body
    (0.15, 0.40, 0.58, 0.09, 0.15, 0.13),     # haunch
    (0.15, 0.46, 0.40, 0.075, 0.11, 0.10),    # stifle, gaskin
    (0.135, 0.525, 0.22, 0.052, 0.05, 0.055),  # hock
    (0.13, 0.53, 0.12, 0.045, 0.043, 0.043),  # cannon
    (0.13, 0.525, 0.04, 0.046, 0.05, 0.045),  # pastern
    (0.13, 0.51, 0.0, 0.05, 0.06, 0.04),      # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = range(len(rows))
    else:
        keep = (0, 1, 3, 5, 7) if fore else (0, 1, 2, 4, 6)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.11, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.26, 1.2))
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
        return mix(LEG, body_colour(c), smooth(0.38, 0.52, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the haunch to a dark tuft."""
    path = [(0, 0.70, 0.53), (0, 0.67, 0.595), (0, 0.57, 0.63), (0, 0.46, 0.65), (0, 0.37, 0.675)]
    widths = (0.035, 0.022, 0.017, 0.016, 0.028)
    if level:
        path, widths = [path[i] for i in (0, 1, 3, 4)], [widths[i] for i in (0, 1, 3, 4)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else mix(COAT, CREST, 0.5), start="flat", end=(0, 0.31, 0.69),
         organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.70, -0.45])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.46, -0.60, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The boar's own rig (library/creatures/boar.json): one bone a leg, ear bones, a neck
# and a tail. Joints in metres on the rest pose.
BONES = [
    ("body", None, (0.0, 0.62, 0.0), 0.0),
    ("neck", "body", (0.0, 0.60, -0.39), 0.20),  # the 1.3 rad turn and feed_head -0.4 put the nose disc on the ground
    ("head", "neck", (0.0, 0.72, -0.58), 0.07),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.16, 0.62, -0.26), 0.12),
    ("leg_fr", "body", (0.16, 0.62, -0.26), 0.12),
    ("leg_hl", "body", (-0.15, 0.64, 0.43), 0.12),
    ("leg_hr", "body", (0.15, 0.64, 0.43), 0.12),
    ("tail", "body", (0.0, 0.69, 0.56), 0.03),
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
    # "neck+head", not "body+neck+head": tags are taken in sorted order, and "body+..." comes before
    # "head", so the head's axis came from the few neck points past its joint (the crest, pointing
    # up) and the whole snout was weighted to the neck (head mean weight 0.66)
    m.tag = "neck+head"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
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

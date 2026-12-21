"""Domestic sheep (polled, pale-faced), traced from refs/sheep_sheet.jpg (the user's four-view sheet).

Started from the whitetail (deer.py): the same section, head, eye, leg and
tail code, with the sheep's own tables. The body is the fleece: a deep, wide
barrel whose wool runs down over the shoulders and thighs to the elbow and
the hock, so the leg's upper masses sit inside it. A wool cap over the poll,
a pale bare face, small ears held out sideways, cream legs and dark hooves.
Traced at 1.4 m nose to tail.

The voxel sheep has a dark face and legs; the sheet's is pale, and this
follows the sheet.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "sheep"
TITLE = "Sheep"
GAME_CREATURE = "sheep"  # the library creature compare.py sets it against
REFS = {
    "side": dict(image="refs/sheep_sheet.jpg", crop=(1100, 70, 1740, 575), nose_px=20, rump_px=625,
                 ground_px=495, nose_z=-0.868, length=1.4, floor_cut=490),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.92 * SCALE, -0.72 * SCALE)  # where views.py and compare.py aim their head shots (after SCALE)

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


FLEECE = rgb(214, 186, 148)
FLEECE_TOP = rgb(230, 208, 174)
FLEECE_SHADE = rgb(178, 144, 106)
FACE = rgb(242, 234, 220)
FACE_SHADE = rgb(222, 208, 188)
MUZZLE = rgb(206, 190, 170)
NOSE_PAD = rgb(150, 122, 112)
NOSE = rgb(40, 28, 22)
LEG = rgb(206, 190, 164)
LEG_SHADE = rgb(176, 156, 128)
HOOF = rgb(84, 65, 50)
EAR_IN = rgb(184, 130, 120)
EYE = rgb(34, 22, 16)
ACCENTS = [NOSE_PAD, NOSE, HOOF, EAR_IN, EYE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns, widths between the top view and the front panel
    (-0.57, 0.80, 0.52, 0.11, 0.6),
    (-0.51, 0.90, 0.43, 0.185, 0.6),
    (-0.41, 0.94, 0.37, 0.235, 0.62),
    (-0.28, 0.92, 0.35, 0.25, 0.64),
    (-0.12, 0.90, 0.34, 0.255, 0.66),
    (0.04, 0.905, 0.33, 0.262, 0.66),
    (0.18, 0.915, 0.34, 0.255, 0.64),
    (0.30, 0.915, 0.36, 0.255, 0.62),
    (0.40, 0.875, 0.38, 0.235, 0.6),
    (0.47, 0.80, 0.42, 0.19, 0.6),
    (0.52, 0.70, 0.50, 0.11, 0.6),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a rounded fleece, broad over the back."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.60 * w, top - 0.05 * d), (0.94 * w, top - 0.24 * d), (w, top - 0.47 * d),
                (0.92 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(FLEECE, FLEECE_TOP, smooth(0.78, 0.92, c[1]))
    return mix(col, FLEECE_SHADE, 0.85 * smooth(0.52, 0.36, c[1]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.66, -0.59), end=(0, 0.60, 0.54), jitter=0.012 if level == 0 else 0.006,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices from the side view; the wool neck is deep
    (-0.42, 0.95, 0.42, 0.20),
    (-0.50, 1.01, 0.50, 0.185),
    (-0.57, 1.04, 0.62, 0.155),
    (-0.63, 1.03, 0.73, 0.12),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2, 3) if level == 0 else (0, 2, 3))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(FLEECE, FLEECE_TOP, smooth(0.90, 1.02, c[1]))
        return mix(col, FLEECE_SHADE, 0.6 * smooth(0.62, 0.45, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.90, -0.66), jitter=0.012 if level == 0 else 0.006, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.92, -0.60])
HEAD_NOSE = np.array([0.0, 0.815, -0.868])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. The wool
# cap makes the poll high; the face runs straight down to a narrow muzzle.
HEAD = [  # above/below measured square to the axis from the side view's outline (the forehead
    # runs straight from the wool cap's front edge to the nose); widths from the front panel
    (-0.05, (0.115, 0.14, 0.20, 0.85, 0.85)),
    (0.15, (0.125, 0.155, 0.19, 0.92, 1.0)),
    (0.30, (0.115, 0.142, 0.19, 0.95, 0.95)),
    (0.50, (0.092, 0.097, 0.15, 0.9, 0.9)),
    (0.70, (0.073, 0.064, 0.10, 0.85, 0.85)),
    (0.86, (0.057, 0.039, 0.07, 0.85, 0.8)),
    (0.97, (0.044, 0.021, 0.046, 0.85, 0.75)),
]


EYE_S = 0.30


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE_PAD
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.86 and side_j <= 1:
            return mix(MUZZLE, NOSE_PAD, 0.5)  # the top of the nose
        # the wool cap over the poll, coming forward to the brow on top
        if s < 0.12 or (s < 0.40 and side_j <= 1) or (s < 0.25 and side_j <= 2):
            return mix(FLEECE, FLEECE_TOP, 0.5)
        base = FACE if side_j <= 2 else FACE_SHADE
        base = mix(base, MUZZLE, smooth(0.6, 0.9, s))
        if s >= 0.8 and side_j == 3:
            return mix(base, NOSE, 0.45)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.15), end=head_at(1.0) + fr[-1][2] * 0.006, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond lid seated on the face (kit.seat_eye), the eyeball sunk inside it.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.8 - t * 0.2 + v * 0.1)  # prey: mostly to the side, a little forward
        c0 = head_at(EYE_S) + v * (0.33 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.025, y * 0.016 - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        lid_col = FACE_SHADE * 0.7
        skin(m, [outer, lid], lambda *_: lid_col)
        skin(m, [lid], lambda *_: EYE, end=ball)
    return t, u, v


def ear(m, level, side):
    """Small ears held out sideways under the wool cap, out and a little back,
    the tip drooping: a spoon (rabbit.py) whose pink hollow opens forward and out."""
    sx = -side  # the head frame's u points to -x
    base = np.array([sx * 0.085, 0.955, -0.625])
    tip = np.array([sx * 0.25, 0.975, -0.545])  # front panel: tips at +-0.25; side: behind the eye
    axis = unit(tip - base)
    face = unit(np.array([0.3 * sx, 0.05, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.25, 0.012, 0.010), (0.08, 0.024, 0.013), (0.35, 0.036, 0.014), (0.62, 0.037, 0.013),
            (0.85, 0.027, 0.010), (0.99, 0.009, 0.006)]
    if level:
        rows = [rows[i] for i in (0, 2, 4, 5)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - UP * 0.02 * max(s, 0.0) ** 2  # the tip droops a little
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.08 < f < 0.92:
            return EAR_IN
        if j in (0, 2) and 0.12 < f < 0.88:
            return mix(EAR_IN, FACE_SHADE, 0.5)
        return FACE_SHADE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - UP * 0.02)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore and far hind step forward (leg()).


FORE = [
    (0.12, -0.36, 0.80, 0.04, 0.06, 0.06),    # top of the shoulder blade, inside the fleece
    (0.15, -0.38, 0.58, 0.08, 0.11, 0.10),    # shoulder, inside the fleece
    (0.135, -0.33, 0.38, 0.06, 0.07, 0.065),  # elbow, where the wool ends
    (0.125, -0.31, 0.28, 0.048, 0.055, 0.05),  # forearm
    (0.115, -0.31, 0.175, 0.04, 0.042, 0.04),  # knee
    (0.115, -0.31, 0.10, 0.032, 0.034, 0.032),  # cannon
    (0.115, -0.31, 0.045, 0.036, 0.04, 0.036),  # fetlock
    (0.115, -0.32, 0.0, 0.04, 0.055, 0.035),   # hoof
]


HIND = [
    (0.12, 0.30, 0.80, 0.05, 0.08, 0.08),     # hip
    (0.16, 0.32, 0.58, 0.08, 0.13, 0.13),     # haunch, inside the fleece
    (0.14, 0.37, 0.42, 0.065, 0.08, 0.08),    # stifle, at the fleece's edge
    (0.125, 0.41, 0.32, 0.05, 0.05, 0.06),    # gaskin
    (0.115, 0.45, 0.235, 0.04, 0.04, 0.045),  # hock, pointed behind
    (0.115, 0.43, 0.12, 0.032, 0.034, 0.032),  # cannon
    (0.115, 0.42, 0.045, 0.036, 0.04, 0.036),  # fetlock
    (0.115, 0.40, 0.0, 0.04, 0.055, 0.035),   # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = tuple(range(len(rows))) if level == 0 else (0, 1, 3, 4, 6, 7)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.09, 0.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.17, 0.8))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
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
    wool = 0.37 if fore else 0.40

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.05:
            return HOOF
        lower = mix(LEG, LEG_SHADE, 0.5 * smooth(0.25, 0.1, c[1]))
        return mix(lower, body_colour(c), smooth(wool - 0.04, wool + 0.03, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """A short docked tail of wool, rooted inside the rump."""
    path = [np.array(p) for p in [(0, 0.74, 0.44), (0, 0.72, 0.52), (0, 0.62, 0.555)]]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(5, w, w * 0.8, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, (0.05, 0.06, 0.045))]
    skin(m, rings, lambda c, *_: body_colour(c), start="flat", end=(0, 0.56, 0.55), organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.85, -0.45])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.85, 1.05, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bighorn.json, which the sheep is `like`): bone,
# parent, joint in metres on the rest pose (standing square, head forward), and
# how far past the joint the surface blends from the parent's turn into the
# bone's own. The rig has no ear or tail bones: the ears ride the head and the
# tail the body.
BONES = [
    ("body", None, (0.0, 0.62, 0.0), 0.0),
    ("neck", "body", (0.0, 0.60, -0.22), 0.22),  # low in the chest, so the 1.3 rad graze turn lands the head before the fore hooves
    ("head", "neck", (0.0, 0.92, -0.60), 0.06),
    ("leg_fl", "body", (-0.14, 0.60, -0.34), 0.12),
    ("leg_fl_low", "leg_fl", (-0.12, 0.19, -0.31), 0.05),
    ("leg_fr", "body", (0.14, 0.60, -0.34), 0.12),
    ("leg_fr_low", "leg_fr", (0.12, 0.19, -0.31), 0.05),
    ("leg_hl", "body", (-0.15, 0.60, 0.32), 0.12),
    ("leg_hl_low", "leg_hl", (-0.12, 0.25, 0.44), 0.05),
    ("leg_hr", "body", (0.15, 0.60, 0.32), 0.12),
    ("leg_hr_low", "leg_hr", (0.12, 0.25, 0.44), 0.05),
]

FEED = {"feed_head": 0.0, "feed_crouch": 0.04}


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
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

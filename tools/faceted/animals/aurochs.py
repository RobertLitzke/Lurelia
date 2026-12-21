"""Aurochs bull, traced from refs/aurochs_sheet.jpg (the user's four-view sheet).

Built on the sheep's code (sheep.py) with the bison's horns and tail: a
smooth-backed wild ox, black-brown with a pale stripe down the back and a
pale forelock between long horns that sweep out, forward and up. A deep
wedge of a head with a pale ring round the muzzle, a dewlap, shoulder and
haunch masses. Traced at 2.8 m nose to rump, 1.79 m at the withers.

The game's aurochs is `like` bison and shares its rig, so the graze numbers
go in the mesh file (FEED).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "aurochs"
TITLE = "Aurochs"
GAME_CREATURE = "aurochs"
REFS = {
    "side": dict(image="refs/aurochs_sheet.jpg", crop=(1420, 120, 2420, 800), nose_px=56, rump_px=929,
                 ground_px=653, nose_z=-1.736, length=2.8),
}
SCALE = 1.35  # a little under the faceted bison in game (2.6 m), as in life (a design call)
HEAD_FOCUS = (0.0, 1.35 * SCALE, -1.45 * SCALE)

ORGANIC = 1.0

COAT = rgb(68, 56, 48)
COAT_TOP = rgb(88, 72, 62)
COAT_LOW = rgb(44, 37, 32)
SHOULDER = rgb(92, 76, 64)
STRIPE = rgb(176, 148, 106)    # the pale line down the spine
FORELOCK = rgb(196, 166, 112)
FACE = rgb(54, 46, 41)
MUZZLE = rgb(206, 196, 178)    # the pale ring round the nose
NOSE = rgb(58, 50, 46)
EYE = rgb(22, 18, 16)
LEG = rgb(62, 52, 45)
HOOF = rgb(46, 40, 36)
HORN = rgb(216, 202, 172)
HORN_MID = rgb(150, 144, 132)
HORN_TIP = rgb(40, 36, 34)
EAR_IN = rgb(70, 52, 44)
TUFT = rgb(36, 31, 28)
ACCENTS = [MUZZLE, NOSE, EYE, HOOF, HORN_TIP]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns, widths from the front panel
    (-1.00, 1.66, 0.72, 0.30, 0.30),
    (-0.88, 1.78, 0.60, 0.42, 0.30),   # withers, brisket
    (-0.72, 1.78, 0.60, 0.47, 0.34),   # under the shoulder mass
    (-0.55, 1.77, 0.63, 0.48, 0.40),
    (-0.35, 1.74, 0.66, 0.46, 0.48),   # the crease behind the shoulder
    (-0.12, 1.67, 0.67, 0.52, 0.56),   # ribs
    (0.10, 1.63, 0.64, 0.52, 0.58),
    (0.30, 1.63, 0.70, 0.45, 0.52),    # flank hollow
    (0.50, 1.65, 0.80, 0.51, 0.48),    # haunch
    (0.70, 1.63, 0.90, 0.50, 0.45),
    (0.86, 1.59, 0.98, 0.42, 0.45),
    (0.96, 1.54, 1.04, 0.32, 0.50),
    (1.02, 1.45, 1.14, 0.16, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad flat back, full ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.03 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.45, 1.70, c[1]))
    col = mix(col, SHOULDER, smooth(-0.30, -0.60, c[2]) * smooth(0.9, 1.25, c[1]) * smooth(1.75, 1.55, c[1]))
    col = mix(col, COAT_LOW, 0.85 * smooth(1.05, 0.75, c[1]))
    # the pale stripe down the spine, from the withers to the tail head
    # the pale saddle down the spine: broad over the withers, narrowing to the rump
    half = np.interp(c[2], [-0.95, -0.6, 0.0, 0.6, 0.95], [0.10, 0.18, 0.09, 0.05, 0.03])
    stripe = smooth(half, half * 0.5, abs(c[0])) * smooth(1.45, 1.6, c[1])
    return mix(col, STRIPE, 0.75 * stripe)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11, 12)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.20, -1.04), end=(0, 1.28, 1.05), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers to into the head; the dewlap hangs under it
    (-0.92, 1.77, 0.68, 0.36),   # the dewlap
    (-1.05, 1.72, 0.80, 0.31),
    (-1.15, 1.70, 0.93, 0.26),
    (-1.26, 1.64, 1.00, 0.21),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2, 3) if level == 0 else (0, 2, 3))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(COAT_LOW, COAT, smooth(1.05, 1.45, c[1]))
        stripe = smooth(0.14, 0.06, abs(c[0])) * smooth(1.55, 1.66, c[1])
        return mix(col, STRIPE, 0.7 * stripe)

    skin(m, rings, col, start="flat", end=(0, 1.33, -1.30), jitter=0.008 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.30, -1.27])
HEAD_NOSE = np.array([0.0, 1.075, -1.735])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, lower jaw, chin."""
    return [(0, a), (0.55 * w, 0.96 * a), (brow * w, 0.70 * a), (w, 0.20 * a), (0.98 * w, -0.30 * b),
            (jaw * w, -0.70 * b), (0.55 * jaw * w, -0.97 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths from the front panel.
HEAD = [
    (-0.05, (0.20, 0.28, 0.30, 0.90, 0.90)),
    (0.14, (0.20, 0.27, 0.33, 0.98, 1.00)),
    (0.35, (0.18, 0.255, 0.29, 0.95, 0.92)),
    (0.55, (0.16, 0.205, 0.24, 0.90, 0.90)),
    (0.72, (0.145, 0.13, 0.20, 0.92, 0.92)),
    (0.86, (0.135, 0.08, 0.155, 0.95, 0.90)),
    (0.97, (0.12, 0.035, 0.095, 0.95, 0.85)),
]


EYE_S = 0.14


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.80:
            return NOSE if side_j <= 1 and s >= 0.9 else MUZZLE  # the pale ring round the nose
        if s < 0.06 and side_j <= 1:
            return mix(FACE, FORELOCK, 0.8)  # the pale tuft on the poll, between the horns
        return FACE

    skin(m, rings, col, start=head_at(-0.15), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (the front panel shows both eyes)
        c0 = head_at(EYE_S) + v * (0.46 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        look = unit(u * side * 0.75 - t * 0.25 + v * 0.05)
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
            ring.append((x * 0.04, y * 0.026 - 0.006 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: FACE * 0.7)
        skin(m, [lid], lambda *_: EYE, end=ball)


def ear(m, level, side):
    """Out and a little back from under the horn base, the hollow forward: a spoon (rabbit.py)."""
    sx = -side
    base = np.array([sx * 0.16, 1.44, -1.24])
    tip = np.array([sx * 0.46, 1.42, -1.10])  # front panel: tips at +-0.47; side: behind the eye
    axis = unit(tip - base)
    face = unit(np.array([0.2 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.25, 0.025, 0.02), (0.15, 0.05, 0.025), (0.45, 0.07, 0.025), (0.75, 0.06, 0.02), (0.98, 0.015, 0.01)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - UP * 0.03 * max(s, 0.0) ** 2
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j == 1 and 0.08 < f < 0.92 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - UP * 0.03)


def blade(m, pts, sizes, sides, tip_len, col, tip_col):
    """A tapered tube (sizes: front-to-back and side half-widths per point), closed in a
    point; pale at the base, dark at the tip (bison.py)."""
    pts = np.array(pts, float)
    fr = transport(pts)
    rings = []
    for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
        fb = unit(np.array([0.0, 0.0, 1.0]) - t * t[2])
        lat = unit(np.cross(t, fb))
        rings.append(place(p, lat, fb, poly(sides, w, d, 0.0)))
    n = len(pts)
    skin(m, rings, lambda c, i, j: mix(mix(col, HORN_MID, smooth(0.5, max(n - 3.0, 1.5), i)), tip_col, smooth(n - 2.5, n - 1.0, i)),
         start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * tip_len)


def horns(m, level, side):
    """Out from the poll, sweeping forward, then up, the tips turning in a little: the
    front panel's span (tips +-0.57 at 2.0 m) and the side's forward reach."""
    s = np.array([side, 1.0, 1.0])
    # top panel: the tips come forward to above the nose; side: 45 degrees forward and up
    beam = [(0.12, 1.60, -1.32), (0.26, 1.63, -1.37), (0.40, 1.67, -1.45), (0.51, 1.74, -1.55),
            (0.57, 1.83, -1.64), (0.58, 1.93, -1.70), (0.55, 2.01, -1.73)]
    sizes = [(0.066, 0.066), (0.060, 0.060), (0.052, 0.052), (0.044, 0.044), (0.035, 0.035), (0.026, 0.026),
             (0.015, 0.015)]
    if level:
        keep = (0, 2, 4, 6)
        beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    blade(m, [s * np.array(p) for p in beam], sizes, 6 if level == 0 else 4, 0.05, HORN, HORN_TIP)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.24, -0.62, 1.55, 0.08, 0.12, 0.12),   # top of the shoulder blade
    (0.34, -0.66, 1.20, 0.16, 0.30, 0.24),   # shoulder mass
    (0.31, -0.60, 0.90, 0.135, 0.24, 0.18),  # point of the shoulder, upper arm
    (0.27, -0.53, 0.66, 0.11, 0.13, 0.11),   # elbow, top of the forearm
    (0.25, -0.515, 0.47, 0.10, 0.09, 0.08),  # forearm
    (0.24, -0.515, 0.36, 0.09, 0.075, 0.07),  # knee
    (0.24, -0.515, 0.22, 0.072, 0.06, 0.055),  # cannon
    (0.24, -0.53, 0.10, 0.08, 0.075, 0.065),  # fetlock
    (0.24, -0.55, 0.0, 0.085, 0.10, 0.06),    # hoof
]


HIND = [
    (0.24, 0.62, 1.55, 0.08, 0.15, 0.15),    # hip
    (0.34, 0.66, 1.25, 0.15, 0.34, 0.34),    # haunch
    (0.31, 0.72, 0.95, 0.13, 0.28, 0.24),    # thigh, stifle
    (0.27, 0.82, 0.72, 0.11, 0.17, 0.19),    # gaskin
    (0.25, 0.90, 0.55, 0.09, 0.10, 0.11),   # hock, pointed behind
    (0.24, 0.92, 0.35, 0.078, 0.06, 0.06),   # cannon
    (0.24, 0.90, 0.20, 0.072, 0.055, 0.055),
    (0.24, 0.88, 0.10, 0.08, 0.07, 0.065),   # fetlock
    (0.24, 0.86, 0.0, 0.085, 0.10, 0.06),    # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = (0, 1, 2, 3, 4, 5, 7, 8) if fore else (0, 1, 2, 3, 4, 5, 7, 8)
    else:
        keep = (0, 1, 3, 5, 7, 8)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.19, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.35, 1.4))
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
        if i >= n - 2 and c[1] < 0.07:
            return HOOF
        return mix(LEG, body_colour(c), smooth(0.75, 1.0, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the thighs to a dark tuft below the hocks."""
    path = [(0, 1.52, 0.96), (0, 1.48, 1.06), (0, 1.30, 1.10), (0, 0.95, 1.12), (0, 0.62, 1.14), (0, 0.42, 1.15)]
    widths = (0.06, 0.045, 0.035, 0.03, 0.06, 0.05)
    if level:
        path, widths = [path[i] for i in (0, 2, 4, 5)], [widths[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else COAT, start="flat", end=(0, 0.36, 1.15),
         organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.25, -0.85])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.95, -1.25, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bison's rig (library/creatures/bison.json; the aurochs is `like` bison). Joints in
# metres on the rest pose. The neck joint is placed so the graze motor's 1.3 rad turn
# carries the head joint to just above the grass before the fore hooves.
BONES = [
    ("body", None, (0.0, 1.20, 0.05), 0.0),
    ("neck", "body", (0.0, 1.08, -0.59), 0.60),
    ("head", "neck", (0.0, 1.38, -1.22), 0.08),
    ("leg_fl", "body", (-0.30, 1.20, -0.62), 0.18),
    ("leg_fl_low", "leg_fl", (-0.24, 0.38, -0.515), 0.07),
    ("leg_fr", "body", (0.30, 1.20, -0.62), 0.18),
    ("leg_fr_low", "leg_fr", (0.24, 0.38, -0.515), 0.07),
    ("leg_hl", "body", (-0.30, 1.20, 0.66), 0.18),
    ("leg_hl_low", "leg_hl", (-0.25, 0.55, 0.92), 0.07),
    ("leg_hr", "body", (0.30, 1.20, 0.66), 0.18),
    ("leg_hr_low", "leg_hr", (0.25, 0.55, 0.92), 0.07),
    ("tail", "body", (0.0, 1.52, 1.00), 0.05),
]

FEED = {"feed_head": -0.5, "feed_crouch": 0.04}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck: see the skill (the boar)
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
    m.tag = "head:rigid"
    for side in (-1, 1):
        horns(m, level, side)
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

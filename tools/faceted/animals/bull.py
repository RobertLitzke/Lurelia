"""Domestic bull, traced from refs/bull_sheet.jpeg (the user's four-view sheet).

The library creature `cow` is the male of domestic cattle; cow.py (cow_female)
and cow_juvenile.py are its other forms. Built on cow.py (whose code came from
the aurochs) with the aurochs's `blade` horns: a plain red-brown bull, darker
on the neck, shoulders and lower legs, a pale muzzle round a grey-pink nose,
short cream horns that run out level from the poll and turn up at the tips,
broad ears under them. Heavier than the cow in the neck and shoulders, with a
deep dewlap to the brisket. The sheet has no udder; it shows the scrotum
between the hind legs, which is here as a small lump.

Traced at 2.6 m nose to rump, which puts the withers at 1.67 m, a real bull's
size. The game's cow is `like` bison and shares its rig, so the graze numbers
go in the mesh file (FEED).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bull"
TITLE = "Bull"
GAME_CREATURE = "cow"
REFS = {
    "side": dict(image="refs/bull_sheet.jpeg", crop=(1440, 120, 2440, 790), bg="sat", nose_px=43,
                 rump_px=930, ground_px=656, nose_z=-1.61, length=2.6),
}
# The voxel bull (`cow`) is 1.08x the voxel cow (`cow_female`) in height and length;
# the trace at a real bull's size is 1.09x the faceted cow, so it stays at 1.0.
SCALE = 1.0
HEAD_FOCUS = (0.0, 1.40, -1.35)

ORGANIC = 1.0

COAT = rgb(150, 90, 58)
COAT_TOP = rgb(176, 112, 72)     # the lit back and the top of the haunch
COAT_LOW = rgb(112, 68, 44)      # the barrel's underside, in the sheet's shade
SHOULDER = rgb(128, 78, 50)      # the heavy neck and shoulders are a shade darker
FACE = rgb(170, 110, 70)
FOREHEAD = rgb(186, 126, 82)     # the curly poll between the horns
MUZZLE = rgb(214, 180, 138)      # the pale ring round the nose
NOSE = rgb(128, 102, 92)
EYE = rgb(22, 16, 14)
LEG = rgb(116, 72, 47)
LEG_LOW = rgb(92, 60, 42)
HOOF = rgb(72, 60, 54)
HORN = rgb(222, 206, 170)
HORN_MID = rgb(196, 180, 150)
HORN_TIP = rgb(70, 62, 56)
EAR_IN = rgb(104, 62, 40)
TUFT = rgb(92, 60, 42)
ACCENTS = [MUZZLE, NOSE, EYE, HOOF, HORN_TIP]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.35, 1.60, c[1]))
    col = mix(col, SHOULDER, smooth(-0.30, -0.65, c[2]) * smooth(0.85, 1.20, c[1]) * smooth(1.70, 1.50, c[1]))
    return mix(col, COAT_LOW, 0.85 * smooth(1.00, 0.70, c[1]))


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns, widths between the top and front panels
    (-0.92, 1.20, 0.80, 0.22, 0.30),   # kept low: the neck skin makes the crest, so nothing
    (-0.82, 1.40, 0.62, 0.32, 0.30),   # stands up as a shelf over the neck when it drops to graze
    (-0.66, 1.56, 0.56, 0.40, 0.34),   # under the shoulder mass, the brisket
    (-0.47, 1.62, 0.60, 0.40, 0.44),   # the crease behind the shoulder
    (-0.25, 1.55, 0.61, 0.44, 0.55),   # ribs
    (0.00, 1.50, 0.60, 0.46, 0.60),
    (0.17, 1.49, 0.57, 0.44, 0.58),
    (0.33, 1.50, 0.64, 0.39, 0.52),    # flank hollow
    (0.49, 1.52, 0.72, 0.39, 0.48),    # haunch
    (0.65, 1.50, 0.80, 0.39, 0.45),
    (0.78, 1.48, 0.88, 0.35, 0.45),
    (0.87, 1.44, 0.96, 0.28, 0.50),
    (0.93, 1.35, 1.05, 0.16, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad flat back, full ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.03 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11, 12)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.08, -0.95), end=(0, 1.20, 0.96), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


def scrotum(m, level):
    """The sheet's bull shows it between the hind legs: a small hanging lump, rooted in the belly."""
    rows = [(0.68, 0.05, 0.07), (0.58, 0.065, 0.08), (0.50, 0.05, 0.065)]
    rings = [place(np.array([0.0, y, 0.56]), np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), poly(5, w, d))
             for y, w, d in rows]
    skin(m, rings, lambda *_: COAT_LOW, start=(0, 0.76, 0.56), end=(0, 0.46, 0.565))


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head; thick and deep, the dewlap under it
    (-0.52, 1.62, 0.70, 0.33),   # inside the body, so the neck stretches out of it when it drops
    (-0.80, 1.67, 0.60, 0.32),   # the dewlap down to the brisket
    (-0.95, 1.66, 0.72, 0.29),
    (-1.06, 1.65, 0.90, 0.25),
    (-1.17, 1.62, 1.04, 0.21),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2, 3, 4) if level == 0 else (0, 1, 3, 4))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(COAT_LOW, SHOULDER, smooth(0.80, 1.20, c[1]))
        return mix(col, COAT, smooth(1.45, 1.65, c[1]))

    skin(m, rings, col, start="flat", end=(0, 1.35, -1.21), jitter=0.007 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.36, -1.18])
HEAD_NOSE = np.array([0.0, 1.12, -1.60])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, lower jaw, chin."""
    return [(0, a), (0.55 * w, 0.96 * a), (brow * w, 0.70 * a), (w, 0.20 * a), (0.98 * w, -0.30 * b),
            (jaw * w, -0.70 * b), (0.55 * jaw * w, -0.97 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths from the front panel (0.22 at the eyes, 0.15
# at the muzzle). A broad flat poll, a deep jaw, a muzzle that flares a little.
HEAD = [
    (-0.05, (0.20, 0.27, 0.30, 0.92, 0.90)),
    (0.14, (0.22, 0.265, 0.34, 0.98, 1.00)),
    (0.30, (0.215, 0.245, 0.32, 0.97, 0.95)),
    (0.48, (0.18, 0.19, 0.27, 0.92, 0.92)),
    (0.66, (0.155, 0.13, 0.18, 0.93, 0.92)),
    (0.82, (0.15, 0.095, 0.145, 0.96, 0.90)),
    (0.96, (0.13, 0.05, 0.07, 0.95, 0.85)),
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
        if s >= 0.78:
            return NOSE if side_j <= 1 and s >= 0.9 else MUZZLE  # the pale ring round the nose
        if s < 0.06 and side_j <= 1:
            return FOREHEAD  # the curly poll between the horns
        if side_j >= 4:
            return mix(FACE, COAT_LOW, 0.4)  # the jaw, in shade against the throat
        return FACE

    skin(m, rings, col, start=head_at(-0.15), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (the front panel shows both eyes)
        c0 = head_at(EYE_S) + v * (0.32 * a)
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
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.052, y * 0.036 - 0.005 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        # a closed band (an open one may come out inward, see the skill); its flat end cap
        # over the lid is the eye itself, black. A ball sunk under it, as cow.py has, is hidden.
        skin(m, [outer, lid], lambda c, i, j: EYE if i == 1 else FACE * 0.7, start="flat", end="flat")


def ear(m, level, side):
    """Broad, out level from under the horn base and a little back, the dark hollow
    forward: a spoon (rabbit.py)."""
    sx = -side
    base = np.array([sx * 0.15, 1.50, -1.15])
    tip = np.array([sx * 0.44, 1.47, -1.03])  # front panel: tips at +-0.44 under the horns; side: behind the horn base
    axis = unit(tip - base)
    face = unit(np.array([0.2 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.30, 0.03, 0.02), (0.15, 0.065, 0.03), (0.45, 0.085, 0.03), (0.75, 0.07, 0.025), (0.98, 0.02, 0.01)]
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
    point; pale at the base, dark at the tip (aurochs.py)."""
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
    """Out level from the poll's corners, then up, the tips a little forward: the front
    panel's span (tips +-0.41 at 1.80 m) and the top panel's forward sweep."""
    s = np.array([side, 1.0, 1.0])
    beam = [(0.13, 1.60, -1.17), (0.24, 1.62, -1.19), (0.33, 1.645, -1.22), (0.39, 1.69, -1.26),
            (0.41, 1.75, -1.29), (0.40, 1.80, -1.31)]
    sizes = [(0.048, 0.048), (0.044, 0.044), (0.038, 0.038), (0.031, 0.031), (0.023, 0.023), (0.014, 0.014)]
    if level:
        keep = (0, 2, 4, 5)
        beam, sizes = [beam[i] for i in keep], [sizes[i] for i in keep]
    blade(m, [s * np.array(p) for p in beam], sizes, 6 if level == 0 else 4, 0.03, HORN, HORN_TIP)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.22, -0.62, 1.42, 0.07, 0.10, 0.10),    # top of the shoulder blade, inside the withers
    (0.30, -0.64, 1.15, 0.13, 0.28, 0.22),    # shoulder mass, 3 cm proud of the body
    (0.28, -0.60, 0.88, 0.12, 0.23, 0.17),    # point of the shoulder, upper arm
    (0.25, -0.52, 0.64, 0.12, 0.15, 0.12),    # elbow, top of the forearm
    (0.21, -0.49, 0.47, 0.10, 0.12, 0.10),    # forearm
    (0.20, -0.47, 0.33, 0.09, 0.075, 0.065),  # knee
    (0.20, -0.47, 0.20, 0.075, 0.07, 0.06),   # cannon
    (0.21, -0.50, 0.09, 0.08, 0.075, 0.065),  # fetlock
    (0.22, -0.52, 0.0, 0.09, 0.11, 0.07),     # hoof
]


HIND = [
    (0.22, 0.62, 1.40, 0.07, 0.13, 0.13),    # hip, under the back line
    (0.29, 0.66, 1.18, 0.13, 0.30, 0.28),    # haunch
    (0.27, 0.70, 0.92, 0.12, 0.25, 0.21),    # thigh, stifle
    (0.25, 0.76, 0.70, 0.11, 0.14, 0.13),    # gaskin
    (0.23, 0.82, 0.50, 0.09, 0.11, 0.12),    # hock, pointed behind
    (0.22, 0.85, 0.34, 0.075, 0.065, 0.065),  # cannon
    (0.22, 0.85, 0.20, 0.07, 0.06, 0.06),
    (0.22, 0.82, 0.09, 0.08, 0.07, 0.065),   # fetlock
    (0.22, 0.80, 0.0, 0.09, 0.10, 0.08),     # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 2, 3, 4, 5, 7, 8) if level == 0 else (0, 1, 3, 5, 7, 8)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.22, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.42, 1.4))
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
        leg_col = mix(LEG_LOW, LEG, smooth(0.25, 0.55, c[1]))
        return mix(leg_col, body_colour(c), smooth(0.70, 0.95, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the thighs to a tuft below the hocks."""
    path = [(0, 1.40, 0.86), (0, 1.36, 0.95), (0, 1.15, 0.975), (0, 0.88, 0.985), (0, 0.60, 1.01), (0, 0.44, 1.04)]
    widths = (0.055, 0.04, 0.032, 0.028, 0.06, 0.05)
    if level:
        path, widths = [path[i] for i in (0, 2, 4, 5)], [widths[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else COAT, start="flat", end=(0, 0.37, 1.05),
         organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.20, -0.75])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.80, -1.18, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bison's rig (library/creatures/bison.json; the cow is `like` bison). Joints in
# metres on the rest pose; the cow's, moved to these tables. Head joint at the poll
# with a short blend, neck joint high in the chest (see the cow's notes in the skill).
BONES = [
    ("body", None, (0.0, 1.15, 0.05), 0.0),
    ("neck", "body", (0.0, 1.02, -0.62), 0.60),
    ("head", "neck", (0.0, 1.26, -1.16), 0.22),
    ("leg_fl", "body", (-0.28, 1.15, -0.62), 0.18),
    ("leg_fl_low", "leg_fl", (-0.20, 0.34, -0.47), 0.07),
    ("leg_fr", "body", (0.28, 1.15, -0.62), 0.18),
    ("leg_fr_low", "leg_fr", (0.20, 0.34, -0.47), 0.07),
    ("leg_hl", "body", (-0.28, 1.17, 0.66), 0.18),
    ("leg_hl_low", "leg_hl", (-0.23, 0.50, 0.82), 0.07),
    ("leg_hr", "body", (0.28, 1.17, 0.66), 0.18),
    ("leg_hr_low", "leg_hr", (0.23, 0.50, 0.82), 0.07),
    ("tail", "body", (0.0, 1.40, 0.90), 0.05),
]

FEED = {"feed_head": -0.30, "feed_crouch": 0.10}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    scrotum(m, level)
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

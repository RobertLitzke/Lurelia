"""Pileated woodpecker, traced from refs/pileated_woodpecker_sheet.jpg (clinging
to a trunk in every panel: back view top-left, side top-right, a dorsal view
bottom-left, 3/4 bottom-right).

From the raven (raven.py): the same wings, tilt and folded twins on the
starling's bird rig, which the library pileated_woodpecker takes through
`like: woodpecker` -> `like: starling` (body, head, two-bone wings, tail, two
one-bone legs, no neck bone).

The attitude. flight.rs poses a clinging bird (`cling`) by pitching the body
1.35 rad head-up about the body joint from the rest pose and the head 0.405
back down (0.3 of that pitch); legs straight, wings folded. The tables are
traced in "L", the sheet's upright bird turned 1.25 rad forward about the
body joint (ROT); the rest pose is L turned 0.1 back up (EXTRA). Clinging,
the game turns it 1.35 head-up, which leaves the bird 0.2 rad more upright
than the sheet draws it (DELTA + EXTRA): the bill just reaches the bark and
the tail comes in toward the trunk. At rest the head is turned up by the
cling's 0.405 less that 0.2 (HEAD_REST), so clinging it sits as the sheet
draws it, and the tail is turned 0.4 toward the trunk (TAIL_PROP) so it
reads as braced. The head, bill and feet are built in the sheet's own frame
(upright, bill to -z) and turned into L.

In flight the body tips forward by fly_tip (0.27, its rest slope and 0.12
more). The head is built pointing well down at rest, so fly_head (about 3)
turns it back up to fly with the bill a little below level.

`build(0)` (the pictures and the side overlay) gives the bird as the sheet
draws it, wings folded; `build(rest=True)` the rest pose export.py binds;
`attitude="dorsal"` the bird levelled out as the dorsal panel draws it.

woodpecker.rs puts the bird's pivot 0.13 m out from the trunk's surface, so
the sheet's trunk edge is placed at z = -0.13 m in game (ZT, divided by
SCALE). The pivot is the origin; the body joint is the rotation's centre.

Traced at 0.43 m bill tip to tail tip along the bird (a real pileated is about
0.42-0.45 m). The voxel pileated woodpecker is 0.89 m long (the starling's
voxel model at 1.05 x 2.1): SCALE 1.54 is about halfway, 0.66 m. The sheet
draws no spread wing: the wing is the raven's broad planform cut to a real
pileated's 0.72 m span (1.11 m in game), black above with a white crescent at
the base of the primaries, white coverts below.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "pileated_woodpecker"
TITLE = "Pileated woodpecker"
GAME_CREATURE = "pileated_woodpecker"
SCALE = 1.54
ORGANIC = 1.0

# ---------------------------------------------------------------- frames
K = 0.43 / 550  # metres a pixel on the side panel (and the back panel)
XT = 75  # the trunk's edge on the side crop, px
YG = 497  # the tail tip's row on the side crop: y = 0
ZT = -0.13 / SCALE  # the trunk's surface: 0.13 m in front of the pivot in game (woodpecker.rs `spot`)


def crop_pt(x, y):
    """A side-crop pixel -> (z, y) in the sheet frame, metres."""
    return np.array([(x - XT) * K + ZT, (YG - y) * K])


P_S = crop_pt(150, 260)  # the body joint, mid-body: (z, y)
CLING = 1.35  # flight.rs: the body's pitch while clinging
DELTA = 0.10  # how much more upright than the sheet the bird clings
ROT = -(CLING - DELTA)  # sheet -> L, the frame the tables are traced in
# The rest pose is L turned this much more head-up about the body joint, so
# clinging the bird stands DELTA + EXTRA (0.2 rad) more upright than the
# sheet: its bill just reaches the bark and its tail comes in toward it.
EXTRA = 0.10
HEAD_PRE = 0.3 * CLING  # the head's turn back down while clinging (flight.rs: 0.3 of the pitch)
TAIL_PROP = 0.40
HEAD_REST = HEAD_PRE - DELTA - EXTRA
HEAD_LEVEL = 1.31  # the head turned level for the dorsal view


def pitch_about(V, J, a):
    """Pitch points about joint J by a (positive turns -z toward +y)."""
    V = np.asarray(V, float)
    c, s = math.cos(a), math.sin(a)
    d = V - J
    out = V.copy()
    out[..., 1] = J[1] + d[..., 1] * c - d[..., 2] * s
    out[..., 2] = J[2] + d[..., 1] * s + d[..., 2] * c
    return out


P3 = np.array([0.0, P_S[1], P_S[0]])


def s2l(p):
    return pitch_about(p, P3, ROT)


def l2s(p):
    return pitch_about(p, P3, -ROT)


def sp(z, y, x=0.0):
    """A sheet-frame point in L."""
    return s2l(np.array([x, y, z]))


# flight.rs stands a perched bird on its rig's floor (11 voxels up the
# starling's grid at the pileated's 0.0075 x 1.05 x 2.1 m a voxel: 0.182 m)
# and drops it by that when perched or clinging. Built on y = 0 and lifted by
# that, divided by SCALE since the lift comes before it.
FLOOR = 11 * 0.0075 * 1.05 * 2.1 / SCALE
FLY_TIP = 0.27  # the rest body's own slope (about 0.15 head-up) and 0.12 more
WING_TILT = FLY_TIP - EXTRA  # the wing's tilt in L; EXTRA turns it the rest of the way

# ---------------------------------------------------------------- colours
BLACK = rgb(40, 41, 43)
INK = rgb(50, 51, 52)
SOOT = rgb(31, 32, 33)
LIT = rgb(70, 72, 76)
EDGE = rgb(84, 84, 86)
BROWN = rgb(70, 60, 52)  # the worn tips of the primaries and tail
WHITE = rgb(238, 234, 219)
CREAM = rgb(222, 214, 194)
TAN = rgb(190, 166, 128)
RED = rgb(214, 60, 44)
RED_LIT = rgb(236, 92, 64)
RED_DARK = rgb(160, 36, 28)
MOUS = rgb(186, 42, 32)
BILL = rgb(118, 120, 122)
BILL_LIT = rgb(170, 168, 160)
BILL_DARK = rgb(70, 72, 76)
LEGS = rgb(86, 84, 82)
CLAW = rgb(40, 38, 38)
LID = rgb(44, 40, 36)
EYE = rgb(8, 7, 7)
ACCENTS = [EYE]


def coat(c, seed=23.0, bright=0.0):
    """A facet of the black coat: four tones by hash."""
    h = hash3(np.asarray(c) * seed) * 0.5 + 0.5
    col = SOOT if h < 0.28 else BLACK if h < 0.58 else INK if h < 0.86 else LIT
    return mix(col, LIT, bright) if bright else col


def seg_dist(p, pts):
    """Distance from a 2D point to a polyline."""
    best = 1e9
    for a, b in zip(pts[:-1], pts[1:]):
        a, b = np.asarray(a), np.asarray(b)
        t = np.clip((p - a) @ (b - a) / max((b - a) @ (b - a), 1e-12), 0, 1)
        best = min(best, float(np.linalg.norm(p - a - (b - a) * t)))
    return best


# The white stripe down the side of the neck to the bend of the wing, then a
# thin line down the wing's front (sheet frame, z and y)
NECK_STRIPE = [(0.002, 0.326), (-0.009, 0.316), (-0.016, 0.300), (-0.030, 0.291), (-0.044, 0.281), (-0.057, 0.264)]
STRIPE_W = 0.0055

# ---------------------------------------------------------------- body
# Sections in L: z, top, bottom, half-width. Top and bottom from the side mask
# turned into L, the half-width between the back panel's (5.9 cm) and the
# dorsal panel's (7.7 cm, its wings held a little out). The first rings are
# the neck, run up into the head. This is the round body (the folded twin);
# in flight the body is SLEEK of it.
BODY = [
    (-0.158, 0.250, 0.215, 0.020),  # inside the head
    (-0.142, 0.252, 0.188, 0.030),
    (-0.124, 0.254, 0.170, 0.040),
    (-0.103, 0.256, 0.154, 0.052),
    (-0.075, 0.258, 0.145, 0.060),
    (-0.042, 0.257, 0.146, 0.062),
    (-0.008, 0.253, 0.161, 0.058),
    (0.027, 0.247, 0.178, 0.050),
    (0.058, 0.240, 0.188, 0.040),
    (0.085, 0.232, 0.193, 0.030),
]
BODY_END = (0.0, 0.212, 0.108)
BODY_START = (0.0, 0.238, -0.166)
FAR_BODY = (0, 2, 4, 5, 7, 9)
SLEEK = (0.86, 0.88)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def seg_side(p, pts):
    """Signed distance from a 2D point to a polyline (+ to its left)."""
    best, sign = 1e9, 1.0
    for a, b in zip(pts[:-1], pts[1:]):
        a, b = np.asarray(a), np.asarray(b)
        t = np.clip((p - a) @ (b - a) / max((b - a) @ (b - a), 1e-12), 0, 1)
        d = float(np.linalg.norm(p - a - (b - a) * t))
        if d < best:
            e = b - a
            best, sign = d, 1.0 if e[0] * (p - a)[1] - e[1] * (p - a)[0] > 0 else -1.0
    return best * sign


def stripe_side(p):
    s = l2s(np.asarray(p, float))
    return seg_side(np.array([s[2], s[1]]), NECK_STRIPE)


def stripe_field(p):
    """Negative inside the white neck stripe (p in L)."""
    return abs(stripe_side(p)) - STRIPE_W


def stripe_where(p):
    s = l2s(np.asarray(p, float))
    return abs(s[0]) > 0.008 and s[1] > 0.255


def body_colour(c, i=0, j=0):
    s = l2s(np.asarray(c, float))
    if stripe_where(c) and stripe_field(c) < 0:
        return WHITE
    if s[2] < -0.025 and s[1] > 0.312:  # the white chin and throat under the bill
        return CREAM
    return coat(c, 23.0)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        pts = section(mid + half, mid - half, w * kw, level)
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    tmp = Model()
    skin(tmp, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0015 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        for w in (-STRIPE_W, STRIPE_W):
            V, T = split_at(V, T, lambda p, w=w: stripe_side(p) - w, 0.0, stripe_where)
    V, T = np.asarray(V), np.asarray(T)
    m.add(V, T, [np.clip(body_colour(V[t].mean(0)) * (1 + 0.04 * hash3(V[t].mean(0) * 3.1)), 0, 1) for t in T])


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head (sheet frame)
HEAD_BACK = np.array([0.0, 0.344, 0.006])
HEAD_NOSE = np.array([0.0, 0.341, -0.051])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.60 * w, 0.94 * a), (brow * w, 0.55 * a), (w, 0.02 * a), (0.97 * w, -0.45 * b),
           (0.74 * w, -0.86 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.019, 0.024, 0.026, 0.92)),
    (0.22, (0.023, 0.030, 0.027, 0.95)),
    (0.45, (0.024, 0.031, 0.024, 0.98)),
    (0.66, (0.022, 0.028, 0.019, 1.00)),
    (0.84, (0.017, 0.021, 0.013, 0.98)),
    (1.00, (0.012, 0.013, 0.009, 0.95)),
]
FAR_HEAD = (0, 2, 3, 5)
EYE_S = 0.60
EYE_UP = 0.010
EYE_R = 0.0048


def crest_line(z):
    """Red above this (the crest and forehead), on the head's side."""
    return float(np.interp(z, [-0.056, -0.040, -0.020, 0.000, 0.012], [0.356, 0.359, 0.360, 0.353, 0.345]))


def stripe_bot(z):
    """The black stripe back from the eye: its lower edge."""
    return float(np.interp(z, [-0.022, 0.000, 0.012], [0.343, 0.333, 0.328]))


def white_bot(z):
    """The white face's lower edge, from the bill's base under the eye to the nape; the moustache's upper."""
    return float(np.interp(z, [-0.058, -0.034, -0.022, 0.000, 0.012], [0.343, 0.336, 0.332, 0.322, 0.316]))


def mous_bot(z):
    return float(np.interp(z, [-0.056, -0.040, -0.026, -0.021], [0.336, 0.329, 0.321, 0.322]))


SUPER = 0.004  # the white line under the crest, over the black stripe
STRIPE_FROM = -0.023  # the black stripe starts behind the eye
MOUS_END = -0.021


def head_colour(c, *_):
    z, y, ax = c[2], c[1], abs(c[0])
    tone = hash3(np.asarray(c) * 29.0) * 0.5 + 0.5
    if y > crest_line(z) or (ax < 0.006 and z < -0.036 and y > 0.346):
        return mix(RED, RED_LIT, 0.5 * tone) if y > crest_line(z) + 0.008 else mix(RED, RED_DARK, 0.4 * tone)
    if z < -0.044 and y > 0.349:  # the tan lores
        return TAN
    if z > STRIPE_FROM and stripe_bot(z) < y < crest_line(z) - SUPER:  # the black stripe back from the eye
        return coat(c, 29.0)
    if y > white_bot(z):
        return WHITE
    if z < MOUS_END and y > mous_bot(z) and ax > 0.0085:
        return mix(MOUS, RED_DARK, 0.3 * tone)
    if z < -0.030:  # the chin
        return CREAM
    return coat(c, 31.0)


def _side(z0, z1):
    def where(p):
        return z0 < p[2] < z1 and abs(p[0]) > 0.004
    return where


HEAD_EDGES = [
    (lambda p: p[1] - crest_line(p[2]), _side(-0.050, 0.014)),
    (lambda p: p[1] - stripe_bot(p[2]), _side(STRIPE_FROM, 0.014)),
    (lambda p: p[1] - white_bot(p[2]), _side(-0.050, 0.014)),
    (lambda p: p[1] - mous_bot(p[2]), _side(-0.050, MOUS_END)),
]


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start=head_at(-0.16), end=head_at(1.0) + fr[-1][0] * 0.003,
         seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    if level == 0:
        for f, where in HEAD_EDGES:
            V, T = split_at(V, T, f, 0.0, where)
    V, T = np.asarray(V), np.asarray(T)
    m.add(V, T, [np.clip(head_colour(V[t].mean(0)) * (1 + 0.04 * hash3(V[t].mean(0) * 3.3)), 0, 1) for t in T])
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond in a lid band, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.65 + t * 0.75 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R * 1.1, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.9)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0006)
        mid = lid.mean(0)
        if level == 0:
            skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
            skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0014)
        else:
            skin(m, [outer], lambda *_: EYE, end=mid + o * 0.0012)
    crest(m, level)


# The crest: a ridged wedge from the forehead back past the nape to a point,
# laid over the crown (sheet frame: z, y of the path; half-width, above, below)
CREST = [
    (-0.040, 0.352, 0.010, 0.006, 0.006),
    (-0.020, 0.358, 0.019, 0.016, 0.010),
    (0.002, 0.352, 0.021, 0.023, 0.030),
    (0.022, 0.356, 0.016, 0.018, 0.020),
    (0.036, 0.364, 0.009, 0.010, 0.010),
]
CREST_TIP = np.array([0.0, 0.373, 0.053])


def crest_half(w, a, b):
    return [(0, a), (0.55 * w, 0.55 * a), (w, 0.0), (0.70 * w, -0.55 * b), (0, -b)]


def crest_colour(c, *_):
    tone = hash3(np.asarray(c) * 17.0) * 0.5 + 0.5
    if c[1] < 0.338:  # the hanging nape feathers, in shade
        return mix(RED_DARK, RED, 0.4 * tone)
    if c[2] > 0.030:
        return mix(RED, RED_DARK, 0.3 * tone)
    return mix(RED, RED_LIT, 0.6 * tone)


def crest(m, level):
    rows = CREST if level == 0 else [CREST[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(crest_half(w, a, b))) for p, (t, u, v), (_, _, w, a, b) in zip(path, fr, rows)]
    skin(m, rings, crest_colour, start=path[0] - fr[0][0] * 0.006, end=CREST_TIP, organic=0.5 * ORGANIC, seed=7)


# The bill: a long straight chisel, grey, rising a little to the tip (sheet frame)
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.047, 0.342, 0.0085, 0.0090),
    (-0.064, 0.346, 0.0066, 0.0070),
    (-0.082, 0.350, 0.0050, 0.0052),
    (-0.100, 0.354, 0.0032, 0.0034),
]
BILL_TIP = np.array([0.0, 0.357, -0.112])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.55 * w, 0.62 * d), (w, -0.05 * d), (0.62 * w, -0.78 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-p[0] for p in BILL_PATH], [p[1] for p in BILL_PATH]

    def col(c, i, j):
        top = c[1] > float(np.interp(-c[2], zs, ys)) + 0.002
        if c[2] > -0.056:  # the dark base
            return mix(BILL_DARK, BILL, 0.3)
        return mix(BILL, BILL_LIT, (0.55 if top else 0.1) + 0.2 * (hash3(np.asarray(c) * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail (L)
# Long, stiff and pointed, a prop against the trunk: the middle feathers
# longest, the shafts stiff, the tip two-pointed on the sheet.
TAIL = [  # z, y, half-width, half-thickness
    (0.050, 0.190, 0.026, 0.014),
    (0.088, 0.192, 0.034, 0.007),
    (0.122, 0.193, 0.033, 0.005),
    (0.148, 0.194, 0.024, 0.004),
]
TAIL_WEDGE = 0.022


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    return 0.004 + TAIL_WEDGE * (1.0 - min(1.0, abs(p[0]) / max(w, 1e-6)))


def tail_colour(c, *_):
    under = c[1] < float(np.interp(c[2], [t[0] for t in TAIL], [t[1] for t in TAIL])) - 0.002
    tone = hash3(np.asarray(c) * 29.0) * 0.5 + 0.5
    if under:
        return mix(SOOT, BROWN, 0.3 * tone)
    if c[2] > 0.140:
        return mix(BLACK, BROWN, 0.35)
    return mix(BLACK, LIT, 0.35 * tone)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs (sheet frame)
# A feathered thigh inside the belly, the grey tarsus forward to the trunk,
# then four toes splayed on the bark (zygodactyl: two up, two down), clawed.
LEG = [  # x, y, z, radius
    (0.024, 0.176, -0.034, 0.012),
    (0.030, 0.176, -0.060, 0.0065),
    (0.038, 0.180, -0.086, 0.0050),
]
LEG_FEATHER = -0.052  # the feathered thigh ends here (z)
# toes on the trunk's face: angle from straight up, + outward; length
TOES = [(-0.18, 0.034), (0.55, 0.030), (math.pi - 0.35, 0.028), (math.pi - 1.15, 0.032)]


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for x, y, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return coat(c, 41.0) if c[2] > LEG_FEATHER else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + fr[0][0] * -0.012, end=foot + fr[-1][0] * 0.004)
    for ang, ln in TOES if level == 0 else TOES[::2]:
        d = np.array([math.sin(ang) * side, math.cos(ang), 0.0])
        p0 = foot + d * 0.002
        p1 = foot + d * ln * 0.72 - np.array([0.0, 0.0, 0.002])
        tipp = foot + d * ln - np.array([0.0, 0.0, 0.006])  # the claw hooks into the bark
        fr2 = path_frames([p0, p1], lateral=np.array([0.0, 0.0, 1.0]))
        r = 0.0034
        rr = [place(p, u, v, poly(3, q, q, math.pi / 2)) for p, (t, u, v), q in zip((p0, p1), fr2, (r, r * 0.7))]
        # Both closed: Model.add tells an open shell's outside by its place about the
        # origin, and got two toes inside out, which export.py then dropped as unseen.
        skin(m, rr, lambda c, i, j: LEGS, start="flat", end="flat")
        skin(m, [rr[-1]], lambda *_: CLAW, start="flat", end=tipp)


# ---------------------------------------------------------------- wings (L)
# The raven's planform (raven.py) cut to a pileated's: a broad, rounded wing,
# 0.72 m across at the traced size, the four fingered primaries short.
SHEET_K = 0.589
SPAN_K = 1.0
CHORD_K = 1.08
SHOULDER = np.array([0.032, 0.236, -0.086])  # the right wing's joint, inside the body, at rest
SHOULDER_SHEET = (0.050 * SHEET_K, 0.215 * SHEET_K)
WING_SHEET = [(x * SHEET_K, a * SHEET_K, b * SHEET_K, t * SHEET_K) for x, a, b, t in [
    (0.050, 0.188, 0.405, 0.030),
    (0.110, 0.195, 0.412, 0.026),
    (0.170, 0.194, 0.416, 0.022),
    (0.230, 0.178, 0.404, 0.018),
    (0.270, 0.170, 0.391, 0.015),
    (0.330, 0.178, 0.380, 0.012),
    (0.390, 0.189, 0.380, 0.010),
    (0.440, 0.198, 0.370, 0.008),
    (0.480, 0.206, 0.350, 0.007),
]]
NOTCH = 0.006
FINGER_X = 0.455 * SHEET_K
FINGERS = [(zb * SHEET_K, (FINGER_X + (tx * SHEET_K - FINGER_X) * 0.80, tz * SHEET_K), hc * SHEET_K * 1.35)
           for zb, (tx, tz), hc in [
    (0.218, (0.603, 0.231), 0.012),
    (0.252, (0.611, 0.276), 0.013),
    (0.287, (0.590, 0.311), 0.012),
    (0.318, (0.560, 0.342), 0.011),
]]
WING = [(SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K, lead - SHOULDER_SHEET[1],
         lead + (trail - lead) * CHORD_K - SHOULDER_SHEET[1], t) for x, lead, trail, t in WING_SHEET]
WRIST = 4
WRIST_X = WING[WRIST][0]
HAND_X = SHOULDER[0] + (0.250 * SHEET_K - SHOULDER_SHEET[0]) * SPAN_K
FAR_WING = (0, 2, 4, 6, 8)


def tilt(p, a=None):
    a = WING_TILT if a is None else a
    c, s = math.cos(a), math.sin(a)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def sheet_point(side, x, y, z):
    return wing_point(side, SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K, y, z - SHOULDER_SHEET[1])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.70 * c, 0.34 * t),
           (trail, 0.03 * t), (lead + 0.50 * c, -0.20 * t), (lead + 0.10 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def upper_colour(c, f):
    x = abs(c[0])
    tone = hash3(np.asarray(c) * 13.0) * 0.5 + 0.5
    if HAND_X < x < HAND_X + 0.035 and 0.35 < f < 0.75:  # the white crescent at the primaries' base
        return mix(WHITE, CREAM, 0.4 * tone)
    if x < HAND_X and f < 0.45:  # the coverts
        return coat(c, 17.0)
    if f > 0.72:
        return mix(SOOT, EDGE, 0.25 * tone)
    return mix(SOOT, BLACK, tone)


def lower_colour(c, f=0.0):
    x = abs(c[0])
    if f < 0.62 and x < WRIST_X + 0.02:  # the white underwing coverts
        return mix(WHITE, CREAM, 0.5 * (hash3(np.asarray(c) * 13.0) * 0.5 + 0.5))
    return mix(SOOT, BLACK, hash3(np.asarray(c) * 13.0) * 0.5 + 0.5)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 3 <= k < len(rows) - 1:
            trail -= NOTCH
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3

    def col(c, i, j):
        if j >= top_n - 1:  # under the wing: f from the leading edge, by the point's place across the chord
            x = abs(c[0])
            xs = [r[0] for r in WING]
            lead = float(np.interp(x, xs, [r[1] for r in WING]))
            trail = float(np.interp(x, xs, [r[2] for r in WING]))
            zz = (np.asarray(c) - SHOULDER * np.array([0, 1, 1]))
            zl = zz[1] * math.sin(-WING_TILT) + zz[2] * math.cos(-WING_TILT)  # back into the wing's own frame
            return lower_colour(c, (zl - lead) / max(trail - lead, 1e-6))
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    for k, (zb, (tx, tz), hc) in enumerate(FINGERS):
        t = 0.004
        d = np.array([tx - FINGER_X, tz - zb])
        d = d / np.linalg.norm(d)
        nrm = np.array([-d[1], d[0]])
        stations = [((FINGER_X, zb), hc, t)]
        if level == 0:
            stations.append(((FINGER_X + (tx - FINGER_X) * 0.62, zb + (tz - zb) * 0.62), hc * 0.9, t * 0.7))
        frs = []
        for (px, pz), w, th in stations:
            pts = [(px - nrm[0] * w, 0.0, pz - nrm[1] * w), (px, th, pz), (px + nrm[0] * w, 0.0, pz + nrm[1] * w),
                   (px, -th * 0.5, pz)]
            frs.append(np.array([sheet_point(side, *p) for p in pts]))
        tip = sheet_point(side, tx, 0.0, tz)
        tilt_up = tilt(np.array([0.0, 1.0, 0.0]))

        def fcol(c, i, j, k=k, ring=frs[-1]):
            up = (np.asarray(c) - ring.mean(0)) @ tilt_up > 0
            return mix(SOOT, EDGE, 0.1 + 0.08 * k) if up else mix(SOOT, BLACK, 0.5)

        skin(m, frs, fcol, start="flat", end=tip)


# ---------------------------------------------------------------- folded wings (L)
FOLD_Z = [-0.100, -0.070, -0.035, 0.000, 0.035, 0.065, 0.088]
FOLD_TIP = np.array([0.012, 0.224, 0.130])
LIFT = 0.004
THICK = 0.005
# the folded wing's lower (front, toward the trunk) edge, sheet-crop pixels
_EDGE_PX = [(108, 150), (112, 205), (135, 275), (175, 335), (215, 385), (255, 400)]
_EDGE_L = [sp(*crop_pt(x, y)) for x, y in _EDGE_PX]
_EDGE_Z = [p[2] for p in _EDGE_L]
_EDGE_Y = [p[1] for p in _EDGE_L]
PATCH = (np.array([-0.010, 0.171]), 0.0085)  # the white patch at the primaries' base on the folded wing (sheet z, y)


def wing_low(z):
    order = np.argsort(_EDGE_Z)
    return float(np.interp(z, np.array(_EDGE_Z)[order], np.array(_EDGE_Y)[order]))


def folded_colour(c, outer, j, n):
    if not outer:
        return SOOT
    s = l2s(np.asarray(c, float))
    zy = np.array([s[2], s[1]])
    if np.linalg.norm(zy - PATCH[0]) < PATCH[1]:
        return WHITE
    if c[2] > 0.075:  # the primaries' worn brown tips over the tail
        return mix(BLACK, BROWN, 0.45)
    if c[2] < -0.020 and j < n - 1:  # the coverts
        return coat(c, 17.0)
    if j == n - 1:
        return mix(BLACK, EDGE, 0.4)
    return mix(SOOT, LIT, 0.35 * (hash3(np.asarray(c) * 11.0) * 0.5 + 0.5))


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 6)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = wing_low(z)
        a, b = math.radians(18.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(16.0)
        bot = max(a, top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.010])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n or j == k - 1, j, n), start=front, end=tip, organic=0.0)


def build_folded(level=0, grounded=False, frame="rest"):
    """The folded wings and the round body, in the rest frame, each tagged with
    its bone: (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0, round_=True)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    m.tag = "body"
    body(m, level, round_=True)
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    if frame == "rest":
        V = pitch_about(V, P3, EXTRA)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    """At mid-chord, a little outside the wrist's row (archaeopteryx.py: on the
    leading edge, the inner wing's faces went to the tip bone)."""
    mid = (WING[WRIST][1] + WING[WRIST][2]) / 2
    return wing_point(side, WRIST_X + 0.003, 0.0, mid)


HEAD_JOINT = tuple(sp(-0.012, 0.318))  # the base of the skull on the neck
TAIL_JOINT = (0.0, 0.190, 0.068)
HIP = s2l(np.array(LEG[0][:3]))
# The library starling's rig. Bone, parent, joint (L, traced metres), blend
# (game metres on the scaled model).
BONES = [
    ("body", None, tuple(P3), 0.0),
    ("head", "body", HEAD_JOINT, 0.034),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.024),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.030),
    ("wing_r", "body", tuple(SHOULDER), 0.024),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.030),
    ("tail", "body", TAIL_JOINT, 0.024),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.020),
    ("leg_r", "body", tuple(HIP), 0.020),
]

FOLD_INNER = dict(back=37.3, lean=57.3, turn=-7.0)
FOLD_HAND = dict(back=184.9, lean=50.5, turn=-19.1)


def fold_frame(back, lean, turn):
    p, b, y = map(math.radians, (back, lean, turn))
    d = np.array([-math.sin(y) * math.sin(p), -math.cos(p), math.cos(y) * math.sin(p)])
    up = np.array([0.0, math.sin(p), math.cos(p)])
    up = unit(up - d * (up @ d))
    out = unit(np.cross(up, d))
    c = unit(up * math.cos(b) - out * math.sin(b))
    return d, np.cross(c, d), c


def to_euler(R):
    b = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    a = math.atan2(R[0, 2], R[2, 2])
    c = math.atan2(R[1, 0], R[1, 1])
    alt = (a - math.copysign(math.pi, a), math.copysign(math.pi, b) - b, c - math.copysign(math.pi, c))
    one = (b, a, c)
    two = (alt[1], alt[0], alt[2])
    return min((one, two), key=lambda e: sum(abs(x) for x in e))


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp_ = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp_], [0, sp_, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


def fold_angles(inner=None, hand=None):
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0]), FLY_TIP), tilt(np.array([0.0, 0.0, 1.0]), FLY_TIP)], 1)
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


SHEET_PARTS = ("head", "bill", "leg_l", "leg_r")  # built in the sheet's frame, turned into L


def marks():
    return [("body", "body", body, ()), ("head", "head", head, ()), ("bill", "head", bill, ()),
            ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings=None, attitude=None, grounded=None):
    """attitude: 'rest' (export.py's, with rest=True), 'cling' (the sheet's
    upright bird; the default, for the pictures), 'dorsal' (levelled out, the
    head turned level, as the dorsal panel draws it)."""
    attitude = attitude or ("rest" if rest else "cling")
    wings = wings or ("spread" if attitude == "rest" else "folded")
    if grounded is None:
        grounded = attitude != "rest"
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    for name in SHEET_PARTS:
        a, b = RANGES[name]
        V[a:b] = s2l(V[a:b])
    TAGS[:] = m.tags
    J = {b: np.array(j, float) for b, _, j, _ in BONES}
    if wings == "folded":
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level, grounded=True, frame="L")
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    heads = np.zeros(len(V), bool)
    for name in ("head", "bill"):
        heads[RANGES[name][0]:RANGES[name][1]] = True
    tails = np.zeros(len(V), bool)
    tails[RANGES["tail"][0]:RANGES["tail"][1]] = True
    if attitude == "rest":
        V[heads] = pitch_about(V[heads], J["head"], HEAD_REST)
        V[tails] = pitch_about(V[tails], J["tail"], TAIL_PROP)
        V = pitch_about(V, P3, EXTRA)
        J = {b: pitch_about(j, P3, EXTRA) for b, j in J.items()}
    elif attitude == "cling":
        V = l2s(V)
        J = {b: l2s(j) for b, j in J.items()}
    elif attitude == "dorsal":
        V[heads] = pitch_about(V[heads], J["head"], HEAD_LEVEL)
    if head_turn:
        c, s = math.cos(head_turn), math.sin(head_turn)
        d = V[heads] - J["head"]
        V[heads] = J["head"] + np.stack([d[:, 0] * c + d[:, 2] * s, d[:, 1], -d[:, 0] * s + d[:, 2] * c], 1)
    JOINTS.clear()
    JOINTS.update({b: j * SCALE for b, j in J.items()})
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
        for b in JOINTS:
            JOINTS[b] = JOINTS[b] + np.array([0.0, FLOOR, 0.0]) * SCALE
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    V = V.copy()
    tags = np.array(TAGS[:len(V)])
    J = {b: np.array(j) for b, _, j, _ in BONES}
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":
            V[inner | tip] = SHOULDER * np.array([sd, 1.0, 1.0])
            continue
        J0, J1 = J[f"wing_{nm}"], J[f"wing_{nm}_tip"]
        (p0, y0, u0), (p1, y1, u1) = fold or WING_FOLD
        R0 = euler_yxz(p0, sd * y0, sd * u0)
        R1 = euler_yxz(p1, sd * y1, sd * u1)
        ax = unit(J1 - J0)
        for i in np.flatnonzero(inner | tip):
            p = V[i]
            if tip[i] or (p - J1) @ ax > 0:
                V[i] = J0 + R0 @ (J1 - J0 + R1 @ (p - J1))
            else:
                V[i] = J0 + R0 @ (p - J0)
    return V


WING_FOLD = fold_angles()


def _head_dir(rest_head=True):
    """The bill's direction at rest (L), as an angle below level."""
    a = head_at(1.0)
    b = BILL_TIP
    d = s2l(b) - s2l(a)
    if rest_head:
        d = pitch_about(d, np.zeros(3), HEAD_REST + EXTRA)
    return math.atan2(-d[1], -d[2])


# In flight the body tips forward by fly_tip and the head turns up by
# fly_head x fly_tip. The head is built pointing well down at rest (the cling
# turns it up), so it needs most of a radian back up to fly with the bill
# level: fly_head is that over fly_tip.
FLY_HEAD = round((_head_dir() + FLY_TIP - 0.12) / FLY_TIP, 2)
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
HEAD_FOCUS = tuple(head_at(0.6) * SCALE)  # the head in the default (cling) pictures, game metres

REFS = {
    "side": dict(image="refs/pileated_woodpecker_sheet.jpg", crop=(1370, 75, 1660, 580),
                 mask="refs/pileated_woodpecker_side_mask.png",
                 nose_px=40, rump_px=248, ground_px=YG, nose_z=float(crop_pt(40, 0)[0]), length=208 * K,
                 build=dict(attitude="cling", wings="folded")),
    "top": dict(image="refs/pileated_woodpecker_sheet.jpg", crop=(170, 680, 880, 1010),
                mask="refs/pileated_woodpecker_top_mask.png",
                nose_px=5, rump_px=697, mid_px=175, nose_z=-0.245, length=0.419,
                build=dict(attitude="dorsal", wings="folded")),
}


if __name__ == "__main__":
    print("wing_fold", WING_FOLD, "FEED", FEED)
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")
    V, T, C = build(0, attitude="dorsal")
    V = V / SCALE
    print("dorsal: bill tip z", V[:, 2].min().round(4), "tail z", V[:, 2].max().round(4))
    Vs, _, _ = build(0, rest=True, grounded=True)
    print("span", np.ptp(Vs[:, 0]).round(3), "m in game")

"""Common starling, traced from refs/starling_perched_sheet.jpeg and
refs/starling_flying_sheet.jpeg (the user's two four-view sheets: perched, and
flying with the wings spread).

From the gull (gull.py): the same wings, tilt and folded twins on a rig with
no neck, here the library starling's (library/creatures/starling.json): body,
head, two-bone wings, a tail and two one-bone legs. The legs and toes are the
heron's (heron.py), the round standing body twin the mallard's (mallard.py).

The rest pose is the bird perched, feet on y = 0, traced from the perched
side view, whose body leans head-up about 20 degrees. anim/flight.rs tips the
body forward by the rig's `fly_tip` (0.3) in flight and turns the head back
up by as much, so the bird flies about level, as the flying sheet draws it.
The wings are built level in their own frame and tilted head-up by FLY_TIP
about the shoulder (as the eagle's), so they come level in a glide.

Traced at 0.40 m bill tip to tail tip, the voxel starling's length (a real
starling is about 0.21 m; the voxel one is drawn at about twice that). The
flying top view spans 0.73 m at that scale, and the wings are built at that
span (SPAN_K 1.0; the voxel starling's is 0.63 m, which made short, blunt
paddles).

The flying top view is the sheet's panel turned a quarter left so the bill
points left, saved as refs/starling_flying_top.png (see REFS),
and the perched top view's lower half is lost in its cast shadow, so its mask
(ptop_mask.png beside it) is the clean upper half mirrored.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "starling"
TITLE = "Starling"
GAME_CREATURE = "starling"
HEAD_FOCUS = (0.0, 0.235, -0.110)
SCALE = 1.0
ORGANIC = 1.0
FLY_TIP = 0.42  # the rig's 0.3 and 0.12 more, so it flies a little nose-down
# The user (2026-12-17): flying bodies and heads read too upward and the wings thin.
FEED = {"fly_tip": FLY_TIP, "fly_head": 0.1}
SPAN_K = 1.0
PERCH = None  # a form that stands otherwise puts a _form.Perch here (nightjar.py)
CHORD_K = 1.2  # the chord grown back from the leading edge (2026-12-17: wings a little thin)
# The game stands a perched bird on its rig's `floor` (anim/flight.rs: the
# root drops by the lowest voxel's height), and the voxel starling's feet are
# 11 voxels up its grid. The mesh is built feet on y = 0 and lifted by that
# much, or it would perch with its feet 8 cm underground. `grounded=True`
# (the REFS) leaves it on y = 0.
FLOOR = 11 * 0.0075
REFS = {
    "side": dict(image="refs/starling_perched_sheet.jpeg", crop=(1500, 120, 2480, 800), nose_px=22, rump_px=962,
                 ground_px=655, floor_cut=650, nose_z=-0.20, length=0.40, build=dict(wings="folded", grounded=True)),
    # the perched top view, its clean upper half mirrored (the shadow joins the lower)
    "ptop": dict(image="refs/starling_perched_sheet.jpeg", crop=(190, 940, 1270, 1340), mask="refs/starling_ptop_mask.png",
                 nose_px=22, rump_px=1051, mid_px=213, nose_z=-0.20, length=0.41, build=dict(wings="folded", grounded=True)),
    # the flying top view turned so the bill points left, the model in a glide
    "top": dict(image="refs/starling_flying_top.png", bg="rows", nose_px=15, rump_px=656, mid_px=590, nose_z=-0.217,
                length=0.41, build=dict(wings="flight", grounded=True)),
}

# Iridescent black: purple, green and bronze facets, buff spangles
NIGHT = rgb(34, 32, 40)
PURPLE = rgb(66, 48, 78)
GREEN = rgb(42, 80, 62)
TEAL = rgb(56, 92, 94)
BRONZE = rgb(108, 88, 62)
SPOT = rgb(206, 184, 140)
LORE = rgb(22, 20, 20)            # the dark patch between the bill and the eye
WING_BROWN = rgb(74, 64, 56)
WING_DARK = rgb(48, 43, 40)
EDGE = rgb(146, 122, 92)         # the buff feather edges
UNDERWING = rgb(92, 86, 82)
TAIL_COL = rgb(62, 56, 54)
BILL = rgb(208, 188, 152)
BILL_BASE = rgb(160, 144, 128)
LEGS = rgb(134, 100, 90)
CLAW = rgb(46, 40, 38)
IRIS = rgb(58, 36, 28)
EYE = rgb(10, 8, 8)
ACCENTS = [EYE]


def coat(c, seed=23.0, spots=0.0):
    """A facet of the iridescent coat: purple, green, teal or bronze by hash,
    with a buff spangle on a share `spots` of the faces."""
    h = hash3(c * seed) * 0.5 + 0.5
    if spots and hash3(c * 57.0 + 3.0) * 0.5 + 0.5 > 1.0 - spots:
        return mix(SPOT, NIGHT, 0.4)
    if h < 0.30:
        return mix(PURPLE, NIGHT, 0.45)
    if h < 0.55:
        return mix(GREEN, NIGHT, 0.4)
    if h < 0.72:
        return mix(TEAL, NIGHT, 0.5)
    if h < 0.86:
        return mix(BRONZE, NIGHT, 0.55)
    return NIGHT


# ---------------------------------------------------------------- body
# Sections square to the length, perched: z, top, bottom, half-width. Top and
# bottom from the perched side view, less the folded wing's lift; widths from
# the perched top and front views, less the wing over the flank. This is the
# round standing body (the folded twin); in flight the body is SLEEK of it.
BODY = [
    (-0.126, 0.228, 0.152, 0.024),  # the throat, inside the head
    (-0.110, 0.240, 0.116, 0.038),
    (-0.090, 0.250, 0.094, 0.052),
    (-0.068, 0.248, 0.079, 0.062),
    (-0.045, 0.229, 0.069, 0.068),
    (-0.020, 0.206, 0.064, 0.070),
    (0.010, 0.188, 0.064, 0.068),
    (0.040, 0.168, 0.067, 0.062),
    (0.070, 0.150, 0.071, 0.053),
    (0.098, 0.132, 0.073, 0.042),
    (0.122, 0.116, 0.074, 0.030),
]
BODY_END = (0.0, 0.094, 0.142)
FAR_BODY = (0, 2, 4, 6, 8, 10)
SLEEK = (0.82, 0.86)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < -0.06 and y > 0.20:  # the nape, green and purple
        return coat(c, 19.0)
    if z < -0.03 and y < 0.20:  # the breast, darkest and unspotted at the top
        return coat(c, 23.0, spots=0.06 if y < 0.13 else 0.0)
    return coat(c, 23.0, spots=0.10)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=(0.0, 0.196, -0.136), end=BODY_END, jitter=0.0015 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.234, -0.058])
HEAD_NOSE = np.array([0.0, 0.236, -0.148])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.60 * w, 0.94 * a), (brow * w, 0.55 * a), (w, 0.02 * a), (0.92 * w, -0.42 * b),
           (0.60 * w, -0.82 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A flat forehead sloping to the bill
    (0.00, (0.032, 0.022, 0.034, 0.90)),
    (0.20, (0.039, 0.032, 0.038, 0.92)),
    (0.42, (0.041, 0.037, 0.036, 0.96)),
    (0.62, (0.038, 0.035, 0.031, 1.00)),
    (0.82, (0.029, 0.027, 0.023, 1.00)),
    (1.00, (0.017, 0.016, 0.014, 0.96)),
]
FAR_HEAD = (0, 2, 3, 5)
EYE_S = 0.72
EYE_UP = 0.006
EYE_R = 0.0062


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    e = head_at(EYE_S)
    if s > EYE_S - 0.06 and abs(c[0]) > 0.012 and e[1] - 0.010 < c[1] < e[1] + 0.008:  # the lores, eye to bill
        return LORE
    return coat(c, 29.0)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.004,
         jitter=0.0008 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark brown iris round a black pupil, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.35 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.92)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.0005)
        mid = lid.mean(0)
        pupil = mid + (lid - mid) * 0.6
        skin(m, [outer, lid, pupil], lambda *_: IRIS, start="flat", end="flat")
        skin(m, [pupil], lambda *_: EYE, end=mid + o * 0.0010)
    return t, u, v


# The bill: long, straight and sharp, pale horn with a darker base.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.140, 0.236, 0.016, 0.015),
    (-0.155, 0.236, 0.012, 0.012),
    (-0.172, 0.235, 0.008, 0.009),
    (-0.188, 0.233, 0.005, 0.006),
]
BILL_TIP = np.array([0.0, 0.231, -0.201])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.70 * w, 0.60 * d), (w, -0.05 * d), (0.62 * w, -0.78 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[2] > -0.152:
            return BILL_BASE
        return mix(BILL, BILL_BASE, 0.15 + 0.25 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Short and square, angled down from the rump as the perched sheet holds it.
TAIL = [  # z, y, half-width, half-thickness
    (0.085, 0.104, 0.022, 0.014),
    (0.125, 0.088, 0.026, 0.008),
    (0.165, 0.072, 0.029, 0.005),
    (0.195, 0.061, 0.031, 0.004),
]


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a square end,
    the middle a little short (the slight notch)."""
    return 0.010 + 0.004 * min(1.0, abs(p[0]) / max(w, 1e-6))


def tail_colour(c, *_):
    if c[1] < 0.075 and c[2] < 0.15:  # the undertail coverts, buff-edged
        return mix(TAIL_COL, EDGE, 0.35)
    return mix(TAIL_COL, WING_DARK, 0.4 * (hash3(c * 29.0) * 0.5 + 0.5))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.015, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, the bare pink-brown tarsus angled
# forward to the foot, three toes forward and one back, each clawed.
HIP = np.array([0.030, 0.088, -0.004])
LEG = [  # y, x, z, radius
    (0.088, 0.030, -0.004, 0.014),
    (0.062, 0.033, -0.006, 0.0075),
    (0.040, 0.035, -0.014, 0.0055),
    (0.012, 0.036, -0.026, 0.0055),
]
TOES = [(-0.40, 0.052), (0.0, 0.062), (0.38, 0.050), (math.pi, 0.040)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in (0, 1, 3)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return coat(c, 41.0) if c[1] > 0.066 else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.012, end=foot - UP * 0.007)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.006, foot[2]])
        p0 = base + d * 0.004
        p1 = base + d * ln * 0.75 - UP * 0.002
        tipp = base + d * ln - UP * 0.005
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.0042
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.7))]
        skin(m, rings, lambda c, i, j: LEGS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: CLAW, end=tipp)


# ---------------------------------------------------------------- wings
# The planform from the flying top view: for each station its distance out
# from the midline (x, before SPAN_K), the leading and trailing edges (z, on
# the sheet, bill tip at -0.20) and the thickness. A broad triangular wing,
# the wrist well forward and the hand swept back to a point.
SHOULDER = np.array([0.032, 0.196, -0.062])  # the right wing's joint, inside the body, perched
SHOULDER_SHEET = (0.035, -0.074)  # where that joint is on the flying top view (x, z)
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness; measured row by row on the top view's mask
    (0.035, -0.098, 0.055, 0.016),
    (0.064, -0.097, 0.056, 0.014),
    (0.096, -0.101, 0.059, 0.012),
    (0.128, -0.112, 0.053, 0.011),
    (0.160, -0.117, 0.043, 0.009),
    (0.176, -0.117, 0.036, 0.008),
    (0.192, -0.112, 0.032, 0.008),
    (0.208, -0.111, 0.024, 0.007),
    (0.224, -0.111, 0.024, 0.007),
    (0.240, -0.110, 0.015, 0.006),
    (0.256, -0.109, 0.011, 0.006),
    (0.272, -0.108, 0.001, 0.005),
    (0.288, -0.106, -0.012, 0.005),
    (0.304, -0.105, -0.016, 0.004),
    (0.320, -0.104, -0.035, 0.004),
    (0.336, -0.103, -0.040, 0.003),
    (0.352, -0.102, -0.060, 0.003),
]
WING_TIP_SHEET = (0.366, -0.094)  # the long, pointed hand: the tip sits forward, near the leading edge
NOTCH = 0.011  # how far the trailing edge cuts in between the flight feathers' tips, out from the wrist
WING = [(SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K, lead - SHOULDER_SHEET[1], lead + (trail - lead) * CHORD_K - SHOULDER_SHEET[1], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_X = WING[4][0]
WRIST_LEAD = WING[4][1]
HAND_X = SHOULDER[0] + (0.185 - SHOULDER_SHEET[0]) * SPAN_K  # the coverts end, the brown flight feathers begin
FAR_WING = (0, 2, 4, 7, 10, 13, 16)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.70 * c, 0.34 * t),
           (trail, 0.03 * t), (lead + 0.50 * c, -0.20 * t), (lead + 0.10 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def upper_colour(c, f):
    """The upper wing at |x|, f 0 at the leading edge to 1 at the trailing edge."""
    x = abs(c[0])
    tone = hash3(c * 13.0) * 0.5 + 0.5
    if x < HAND_X and f < 0.45:  # the iridescent, spangled coverts
        return coat(c, 17.0, spots=0.04)
    if f > 0.72:  # the buff tips of the flight feathers
        return mix(WING_BROWN, EDGE, 0.3)
    return mix(WING_BROWN, WING_DARK, 0.15 + 0.5 * tone)


def lower_colour(c):
    return mix(UNDERWING, WING_DARK, 0.35 * (hash3(c * 13.0) * 0.5 + 0.5))


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and k >= 5:
            trail -= NOTCH  # the notches between the flight feathers' tips
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return lower_colour(c)
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    tx, tz = WING_TIP_SHEET
    tip = wing_point(side, SHOULDER[0] + (tx - SHOULDER_SHEET[0]) * SPAN_K, 0.0, tz - SHOULDER_SHEET[1])
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the perched starling shows of its wings: a big shell over the upper
# flank and back, the iridescent spangled coverts in front, the brown flight
# feathers with buff edges behind, the primaries crossed over the tail.
# Swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.062, -0.040, -0.010, 0.020, 0.050, 0.078, 0.104]
FOLD_TIP = np.array([0.016, 0.090, 0.145])
LIFT = 0.004
THICK = 0.004
COVERT_Z = -0.015  # the coverts end here along the wing's top, further back lower down


def wing_low(z):
    """y of the folded wing's lower edge at z, from the perched side view."""
    return float(np.interp(z, [-0.06, -0.02, 0.05, 0.10, 0.16], [0.150, 0.126, 0.104, 0.093, 0.082]))


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_DARK
    z, y = c[2], c[1]
    if z < COVERT_Z + (0.20 - y) * 0.45:  # the coverts' line slants back toward the wing's lower edge
        return coat(c, 17.0, spots=0.16)
    if j == n - 1 or j == n - 2 and z > 0.04:  # the buff edges of the tertials and secondaries
        return mix(WING_BROWN, EDGE, 0.6)
    if z > 0.100:  # the primaries over the tail, buff-tipped
        return mix(WING_BROWN, EDGE, 0.4) if hash3(c * 11.0) > 0.3 else WING_DARK
    return mix(WING_BROWN, WING_DARK, 0.15 + 0.5 * (hash3(c * 11.0) * 0.5 + 0.5))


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

    def lower_y(z):
        front = 0.215 - (z + 0.062) * 1.4  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(18.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(18.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.008])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n or j == k - 1, j, n), start=front, end=tip, organic=0.0)


def build_folded(level=0, grounded=False):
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
    if PERCH is not None:
        V = PERCH.move(V, m.tags, folded=True)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library starling's rig. Bone, parent, joint, blend.
HEAD_JOINT = (0.0, 0.205, -0.068)
BONES = [
    ("body", None, (0.0, 0.140, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.025),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.02),
    ("wing_r", "body", tuple(SHOULDER), 0.015),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.02),
    ("tail", "body", (0.0, 0.100, 0.095), 0.015),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("leg_r", "body", tuple(HIP), 0.015),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the gull's:
# with folded twins it only steers the spread wing while it shrinks.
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
    """R = Ry(yaw) Rx(pitch) Rz(roll) (glam EulerRot::YXZ), the smaller of the two solutions."""
    b = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    a = math.atan2(R[0, 2], R[2, 2])
    c = math.atan2(R[1, 0], R[1, 1])
    alt = (a - math.copysign(math.pi, a), math.copysign(math.pi, b) - b, c - math.copysign(math.pi, c))
    one = (b, a, c)
    two = (alt[1], alt[0], alt[2])
    return min((one, two), key=lambda e: sum(abs(x) for x in e))


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


def fold_angles(inner=None, hand=None):
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def marks():
    return [("body", "body", body, ()), ("head", "head", head, ()), ("bill", "head", bill, ()),
            ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", grounded=False):
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    if PERCH is not None:
        V = PERCH.move(V, TAGS)
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        # as the game draws it perched: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level, grounded=True)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
        for b in JOINTS:
            JOINTS[b] = JOINTS[b] + np.array([0.0, FLOOR, 0.0]) * SCALE
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight'): legs trailed,
    the head turned back up by FLY_TIP, the body tipped forward by it."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP, 0.0, 0.0))
        _turn(V, np.ones(len(V), bool), J["body"], euler_yxz(-FLY_TIP, 0.0, 0.0))
        return V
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


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")
        Vf, _, _ = build(lv, wings="flight")
        print(f"  flight: bill tip z {Vf[:, 2].min():.3f}")

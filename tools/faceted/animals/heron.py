"""Grey heron, traced from refs/heron_standing.jpg and refs/heron_flying.jpg
(the user's two four-view sheets: standing, and flying with the wings spread).

The second bird, from the eagle. Its rig is the library heron's
(library/creatures/heron.json): body, an upright neck bone and the head,
two-bone wings (inner, then the hand from the wrist), a tail and two one-bone
legs. anim/flight.rs poses it:

- The rest pose is the standing bird with its wings spread. In flight the body
  tips forward by the rig's `fly_tip` (0.45 rad), the neck leans out by
  `fly_neck` (1.0) and the head turns back level, which lays the S of the
  neck out ahead of the chest as a heron flies. The wings are built level in
  their own frame and tilted head-up by FLY_TIP about the shoulder, so they
  come level once the body tips.
- Standing, flight.rs folds each wing by the mesh file's `wing_fold`
  (WING_FOLD below): both pieces fold inside the body, whose flanks and back
  are painted as the folded wing, as on the eagle.
- Legs are one bone each, trailed straight back in flight as the sheet draws.

Traced at 0.89 m bill tip to the folded primaries on the standing side view
(0.96 m to the crown); the flying top view at a 1.85 m span puts the shoulder
0.44 m ahead of the tail tip, as the standing view does.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "heron"
TITLE = "Grey heron"
GAME_CREATURE = "heron"
HEAD_FOCUS = (0.0, 0.90, -0.24)
SCALE = 1.0
ORGANIC = 1.0
# The standing spine slopes about 0.38 rad; 0.12 more flies it a little
# nose-down (2026-12-17: bodies and heads flew too upright).
FLY_TIP = 0.50
# The head is drawn level standing, so it turns back up by most of FLY_TIP and
# the bill points a little down.
FLY_HEAD = 0.7
# The rig's fly_neck is 1.0, which swung the faceted S out ahead and hung the
# head 13 cm below the back; the sheet's flying heron holds its head about
# level with the back, the bill some 0.55 m ahead of the wing. 0.35 left the
# head standing above the back; 0.55 lays it forward. FEED writes these into
# the mesh file, for this body alone (facets.rs).
FLY_NECK = 0.55
FEED = {"fly_neck": FLY_NECK, "fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
SPAN_K = 1.08  # the wing past the shoulder, against the flying sheet's (feedback: a little short)
REFS = {
    # the toes stand on the floor's shadow: the mask is the edges cut above
    # the soles plus the olive toes picked out by their saturation
    "side": dict(image="refs/heron_standing.jpg", crop=(1180, 80, 1680, 590), mask="refs/heron_side_mask.png",
                 nose_px=20, rump_px=480, ground_px=497, nose_z=-0.51, length=0.89, build=dict(wings="folded")),
    # the flying top view turned so the bill points left (heron_flying_top.png
    # is the sheet's panel turned a quarter left), at the span's scale
    # (1.85 m over 853 px); the model posed as in a glide
    "top": dict(image="refs/heron_flying_top.png", bg="edges", nose_px=11, rump_px=400, mid_px=453, nose_z=-0.546,
                length=0.8437, build=dict(wings="flight")),
}

WHITE = rgb(242, 238, 228)
WHITE_SHADE = rgb(218, 212, 202)
NECK = rgb(214, 206, 200)        # the neck's pale lavender-grey
NECK_SHADE = rgb(190, 182, 178)
STREAK = rgb(38, 42, 50)         # the black dashes down the front of the neck
BLACK = rgb(44, 49, 60)          # crest, eye stripe, shoulder patch, belly stripe
BACK = rgb(166, 172, 180)        # mantle and the inner wing's coverts, lighter
WING_GREY = rgb(140, 148, 160)
WING_DARK = rgb(118, 126, 140)
PRIMARY = rgb(74, 80, 92)        # flight feathers
UNDERWING = rgb(128, 134, 146)
BELLY = rgb(226, 222, 214)
BILL = rgb(222, 178, 92)
BILL_DARK = rgb(184, 140, 72)    # the ridge of the upper mandible
TIBIA = rgb(176, 156, 140)       # the bare pinkish shank
TARSUS = rgb(136, 122, 74)       # olive legs and toes
CLAW = rgb(42, 38, 32)
LID = rgb(150, 128, 58)
EYE = rgb(14, 12, 11)
ACCENTS = [EYE, LID, CLAW, STREAK]
CREST_COL = BLACK  # a recoloured form sets its own (the faerie heron's glows)
TAIL_COL = None  # the tail's colour, if not the wing greys


# ---------------------------------------------------------------- body
# A spine from the chest down to the folded primaries, standing; at each
# point the depth to the back (up) and to the belly (down) square to it, cast
# onto the side view's outline. Half-widths are narrower than the front
# panel's fluffed 0.15 m: the eagle at its sheet's width looked much too fat
# in flight, and the flying sheet's body is about 0.11.
BODY = [  # z, y, up, down, half-width
    (-0.190, 0.600, 0.090, 0.090, 0.060),
    (-0.140, 0.585, 0.140, 0.130, 0.090),
    (-0.080, 0.570, 0.158, 0.146, 0.110),
    (-0.020, 0.545, 0.156, 0.160, 0.120),
    (0.040, 0.510, 0.150, 0.160, 0.120),
    (0.100, 0.480, 0.134, 0.150, 0.114),
    (0.160, 0.445, 0.114, 0.128, 0.100),
    (0.220, 0.405, 0.086, 0.096, 0.084),
    (0.270, 0.370, 0.072, 0.086, 0.066),
    (0.320, 0.335, 0.052, 0.078, 0.046),
    (0.360, 0.310, 0.030, 0.036, 0.026),
]


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.88 * w, 0.62 * up), (w, 0.12 * up), (0.96 * w, -0.34 * down),
           (0.78 * w, -0.70 * down), (0.42 * w, -0.94 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def wing_front(y):
    """z of the folded wing's front edge at height y: from the shoulder down
    the side of the breast, leaning back as it drops."""
    return -0.115 + (0.69 - y) * 0.16


def wing_low(z):
    """y of the folded wing's lower edge at z, sloping down to the tail."""
    return 0.445 - (z + 0.05) * 0.50


def body_colour(c, i, j):
    z, y, ax = c[2], c[1], abs(c[0])
    front = wing_front(y)
    if z < front:  # the chest, under the neck
        return mix(NECK, WHITE, 0.3 + 0.3 * hash3(c * 21.0))
    low = wing_low(z)
    if y < low:  # under the wing: a black stripe along its edge, pale belly
        if y > low - 0.035 and ax > 0.03 and z < 0.25:
            return BLACK
        return mix(BELLY, WHITE_SHADE, 0.3 + 0.3 * hash3(c * 17.0))
    tone = 0.5 + 0.35 * math.sin(math.floor((z * 0.8 - y * 0.6) / 0.04) * 2.4) + 0.2 * hash3(c * 13.0)
    if z > 0.17 + (y - 0.30) * 0.35:  # the primaries, crossed over the tail
        return mix(PRIMARY, WING_DARK, 0.35 * tone)
    if ax < 0.05 and y > low + 0.10:  # the mantle along the back
        return mix(BACK, WING_GREY, 0.3 * tone)
    return mix(WING_GREY, WING_DARK, 0.6 * tone)


# Standing, a heron is round (the sheet's body, BODY); in flight it is sleek.
# The mesh's own body is the flight one, SLEEK of the standing width and
# depth, and the standing one is its folded twin (build_folded), which the
# game swaps in as the wings fold (feedback: birds look rounder perched).
SLEEK = (0.80, 0.84)  # half-width, depth


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10)]
    if not round_:
        kw, kd = SLEEK
        rows = [(z, y, up * kd, dn * kd, w * kw) for z, y, up, dn, w in rows]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(body_half(up, dn, w, level))) for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.03,
         jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- neck
# The S of the neck, standing: slices square to its middle line, from inside
# the chest up into the head; each with its half-width (the front panel's
# 0.04) and its depth ahead of the line (the throat, where the black-streaked
# feathers hang) and behind it, from the side view's rows.
NECK_ROWS = [  # z, y, half-width, front, back
    (-0.165, 0.560, 0.062, 0.060, 0.060),
    (-0.232, 0.640, 0.050, 0.064, 0.044),
    (-0.258, 0.700, 0.042, 0.050, 0.042),
    (-0.250, 0.750, 0.040, 0.054, 0.046),
    (-0.226, 0.790, 0.039, 0.056, 0.048),
    (-0.200, 0.818, 0.037, 0.048, 0.045),
    (-0.184, 0.845, 0.035, 0.044, 0.042),
    (-0.176, 0.872, 0.033, 0.040, 0.040),
    (-0.172, 0.900, 0.028, 0.030, 0.030),
]


def neck_half(w, f, b, level=0):
    pts = [(0, f), (0.62 * w, 0.82 * f), (w, 0.08 * f), (0.72 * w, -0.74 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in (0, 2, 4, 6, 8)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)  # v ahead of the line all the way up the S
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    k = len(rings[0])

    def col(c, i, j):
        front = j in (0, k - 1)
        if front and 0.6 < c[1] < 0.84 and hash3(c * 37.0) > 0.35:
            return STREAK
        back = j in (k // 2 - 1, k // 2)
        base = NECK_SHADE if back else NECK
        return mix(base, WHITE, 0.25 + 0.25 * hash3(c * 19.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.02,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# The long plumes hanging from the foot of the neck over the chest: a
# flattened lens, ragged at its end.
PLUMES = [  # z, y, half-width, half-depth
    (-0.236, 0.690, 0.040, 0.026),
    (-0.250, 0.610, 0.046, 0.026),
    (-0.236, 0.540, 0.040, 0.018),
    (-0.206, 0.480, 0.028, 0.010),
]


def plumes(m, level):
    rows = PLUMES if level == 0 else [PLUMES[i] for i in (0, 1, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    n = 6 if level == 0 else 4
    rings = [place(p, u, v, poly(n, w, d, math.pi / 2)) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    tip = [p + fr[-1][0] * (0.030 if q % 2 else 0.008) for q, p in enumerate(rings[-1])]
    rings.append(np.array(tip))

    def col(c, i, j):
        if (i + j) % 3 == 0 and i < len(rings) - 2:
            return mix(STREAK, NECK_SHADE, 0.4)
        return mix(NECK, WHITE_SHADE, 0.3 + 0.3 * hash3(c * 23.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat")


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.897, -0.130])
HEAD_NOSE = np.array([0.0, 0.892, -0.345])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.55 * w, 0.94 * a), (brow * w, 0.56 * a), (w, 0.10 * a), (0.92 * w, -0.36 * b),
           (0.68 * w, -0.76 * b), (0.30 * w, -0.97 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.026, 0.028, 0.032, 0.90)),
    (0.16, (0.034, 0.050, 0.043, 0.92)),
    (0.36, (0.038, 0.058, 0.046, 0.95)),
    (0.56, (0.036, 0.056, 0.044, 1.00)),
    (0.73, (0.032, 0.049, 0.040, 1.02)),
    (0.87, (0.025, 0.040, 0.036, 1.00)),
    (1.00, (0.019, 0.031, 0.031, 0.96)),
]
EYE_S = 0.64
EYE_UP = 0.022


def head_colour(c, i, j):
    z, y, ax = c[2], c[1], abs(c[0])
    # the black stripe from over the eye back to the crest, the crown white between
    line = 0.934 - (z + 0.28) * 0.07
    if z > -0.282 and ax > 0.012 and abs(y - line) < 0.0095:
        return BLACK
    if z < -0.31 and y < 0.90:  # the lore by the bill, yellowish
        return mix(WHITE, BILL, 0.35)
    return mix(WHITE, WHITE_SHADE, 0.25 + 0.25 * hash3(c * 23.0))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.10), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.001 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: black (the user's rule since the coyote) in a yellow lid, on the side
    # of the head, turned a little forward down the bill
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.30 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.0105, y * 0.0085))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0010, sink=0.0006)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.72
        skin(m, [outer, lid, iris], lambda *_: LID, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0016)
    return t, u, v


# The dagger bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, to a point.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.300, 0.893, 0.022, 0.036),
    (-0.330, 0.891, 0.0205, 0.0325),
    (-0.360, 0.888, 0.018, 0.028),
    (-0.400, 0.882, 0.0135, 0.021),
    (-0.440, 0.875, 0.0095, 0.014),
    (-0.476, 0.869, 0.006, 0.008),
]
BILL_TIP = np.array([0.0, 0.862, -0.512])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.62 * w, 0.70 * d), (w, 0.0), (0.70 * w, -0.72 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 3, 5)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    k = len(rings[0])

    def col(c, i, j):
        if j in (0, k - 1):  # the ridge
            return BILL_DARK
        return mix(BILL, BILL_DARK, 0.2 + 0.2 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# The crest: two black plumes from the back of the crown, trailing down the nape.
CREST = [(-0.165, 0.930, 0.007, 0.010), (-0.120, 0.906, 0.006, 0.008), (-0.080, 0.882, 0.005, 0.006),
         (-0.050, 0.864, 0.004, 0.004)]
CREST_TIP = (-0.030, 0.850)


def crest(m, level):
    rows = CREST if level == 0 else [CREST[i] for i in (0, 3)]
    for side in (-1, 1):
        spread = lambda f: side * (0.008 + 0.012 * f)  # noqa: E731
        n = len(rows)
        path = [np.array([spread(q / n), y, z]) for q, (z, y, _, _) in enumerate(rows)]
        fr = path_frames(path)
        rings = [place(p, u, v, poly(4, w, d)) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
        tip = np.array([spread(1.0), CREST_TIP[1], CREST_TIP[0]])
        skin(m, rings, lambda *_: CREST_COL, start="flat", end=tip)


# ---------------------------------------------------------------- tail
# A short grey fan under the folded primaries.
TAIL = [  # z, y, half-width, half-thickness, droop
    (0.240, 0.360, 0.040, 0.024, 0.000),
    (0.300, 0.325, 0.058, 0.018, 0.006),
    (0.350, 0.298, 0.080, 0.012, 0.010),
    (0.385, 0.282, 0.088, 0.008, 0.012),
]


def tail_half(w, h, droop, level=0):
    pts = [(0, h), (0.6 * w, 0.8 * h - 0.45 * droop), (w, -droop), (0.6 * w, -0.8 * h - 0.45 * droop), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, dr, level))) for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    last = rings[-1]
    rings.append(np.array([p + fr[-1][0] * (0.022 * (1.0 - abs(p[0]) / 0.08)) for p in last]))
    skin(m, rings, lambda c, i, j: TAIL_COL if TAIL_COL is not None else mix(WING_DARK, WING_GREY, 0.3 + 0.3 * hash3(c * 29.0)),
         start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- wings
# The planform from the flying top view at a 1.85 m span: for each station
# its distance out from the midline (x), the leading and trailing edges (z,
# back from the root's leading edge) and the thickness. Broad and rounded,
# the hand longer than the arm, with five slotted primaries. Built level in
# the wing's own frame, then tilted head-up by FLY_TIP about the shoulder.
SHOULDER = np.array([0.070, 0.640, -0.090])  # the right wing's joint, inside the body, rest frame
WRIST_X = 0.48
WING = [  # x, lead, trail, thickness
    (0.040, 0.010, 0.260, 0.034),
    (0.120, 0.012, 0.320, 0.026),
    (0.220, 0.008, 0.330, 0.020),
    (0.330, -0.025, 0.305, 0.016),
    (0.420, -0.052, 0.282, 0.014),
    (WRIST_X, -0.056, 0.267, 0.013),
    (0.560, -0.041, 0.245, 0.010),
    (0.650, -0.030, 0.240, 0.008),
    (0.730, -0.020, 0.222, 0.006),
    (0.790, -0.008, 0.200, 0.005),
]
FINGERS = [  # root (x, z), tip (x, z), root width
    ((0.770, 0.004), (0.900, 0.018), 0.044),
    ((0.775, 0.050), (0.926, 0.068), 0.046),
    ((0.775, 0.098), (0.910, 0.120), 0.046),
    ((0.770, 0.142), (0.880, 0.172), 0.042),
    ((0.760, 0.180), (0.835, 0.206), 0.036),
]
CHORD = 1.15  # the wing's depth against the flying sheet's, a little broader (2026-12-17: wings thin)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    """A point of the right-hand wing frame (x from the midline, y up from the
    shoulder, z back from its leading edge) in the rest frame, on `side`."""
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    trail = lead + (trail - lead) * CHORD
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.10 * c, 0.50 * t), (lead + 0.34 * c, 0.62 * t), (lead + 0.68 * c, 0.38 * t),
           (trail, 0.03 * t), (lead + 0.66 * c, -0.12 * t), (lead + 0.30 * c, -0.28 * t), (lead + 0.08 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in (0, 2, 4, 5, 7, 9)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.1:
            trail += 0.014  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        if j >= top_n - 1:
            return UNDERWING
        f = j / max(top_n - 2, 1)  # 0 leading edge, 1 trailing edge
        wx = SHOULDER[0] + (WRIST_X - SHOULDER[0]) * SPAN_K
        hand = smooth(wx - 0.06, wx + 0.04, x)
        if f < 0.2 and 0.25 < x < wx + 0.02:  # the pale leading edge to the wrist
            return mix(WHITE_SHADE, BACK, 0.4)
        cov = mix(BACK, WING_GREY, smooth(0.0, 0.45, f))
        feather = PRIMARY
        return mix(mix(cov, feather, smooth(0.45, 0.7, f)), feather, 0.85 * hand)

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for (rx, rz), (tx, tz), wd in FINGERS if level == 0 else FINGERS[::2]:
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        pts = []
        for s, wscale in ((0.0, 1.0), (0.6, 0.75)):
            cx, cz = rx + d[0] * s, rz + d[1] * s
            th = 0.005 * (1.0 - 0.5 * s)
            pts.append([wing_point(side, cx + a * n2[0] * wscale, yy, cz + a * n2[1] * wscale) for a, yy in
                        ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        skin(m, [np.array(p) for p in pts], lambda c, i, j: PRIMARY if j < 2 else UNDERWING, start="flat", end=tipp)


# ---------------------------------------------------------------- folded wings
# What the standing heron shows of its wings: a thin shell over the flank,
# from the bend of the wing behind the neck back to the primaries crossing
# over the tail, as the sheet paints it. The game draws it in place of the
# spread wing as the bird folds (anim/mod.rs `push_parts_at`): a rigid spread
# wing can't stack its feathers, and folded whole it stood out as a plate.
# Cast from the spine onto the body, lifted off it by LIFT.
FOLD_Z = [-0.108, -0.085, -0.040, 0.030, 0.100, 0.170, 0.240, 0.300, 0.345]
FOLD_TIP = np.array([0.030, 0.288, 0.392])
LIFT = 0.011
THICK = 0.008


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY])), z])


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 6, 8)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm  # surface_hit turns the normal back along the ray: inward

    def lower_y(z):
        front = 0.69 - (z + 0.115) / 0.16  # above this the wing's front edge passes
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        # the upper edge just off the back's ridge; the lower edge where the
        # hit falls to the wing's lower line (or its front edge, at the bend)
        lo_y = lower_y(z)
        a, b = math.radians(28.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(28.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face, against the body
            return WING_DARK
        z, y = c[2], c[1]
        if z < -0.06:  # the bend: a white spot over the black patch
            return WHITE if y > 0.655 else BLACK
        if z > 0.17 + (y - 0.30) * 0.35:  # the primaries
            return mix(PRIMARY, WING_DARK, 0.25 + 0.2 * hash3(c * 13.0))
        tone = 0.5 + 0.35 * math.sin(math.floor((z * 0.8 - y * 0.6) / 0.04) * 2.4) + 0.2 * hash3(c * 11.0)
        if j == 0:  # along the back, the scapulars lighter
            return mix(BACK, WING_GREY, 0.3 * tone)
        return mix(WING_GREY, WING_DARK, 0.6 * tone)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The folded wings alone, in the rest frame, each tagged with its wing
    bone: (V, T, C, tags), for export.py's `folded`."""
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
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- legs
HIP = np.array([0.055, 0.400, 0.020])
LEG = [  # y, x, z, radius: feathered inside the belly, the bare pink shank, the joint, the olive tarsus
    (0.400, 0.055, 0.020, 0.024),
    (0.345, 0.058, 0.022, 0.017),
    (0.280, 0.060, 0.024, 0.0125),
    (0.215, 0.062, 0.025, 0.0135),
    (0.160, 0.063, 0.024, 0.0095),
    (0.080, 0.064, 0.022, 0.0090),
    (0.022, 0.065, 0.020, 0.0105),
]
TOES = [(-0.42, 0.092), (0.0, 0.112), (0.40, 0.088), (math.pi, 0.052)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in (0, 2, 3, 5, 6)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > 0.35:
            return mix(BELLY, WHITE_SHADE, 0.4)
        return TIBIA if c[1] > 0.205 else TARSUS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.02, end=foot - UP * 0.010)
    # toes: three long ones spread forward and one back, each with a dark claw
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.010, foot[2]])
        p0 = base + d * 0.006
        p1 = base + d * ln * 0.75 - UP * 0.003
        tipp = base + d * ln - UP * 0.006
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.0065
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.75))]
        skin(m, rings, lambda c, i, j: TARSUS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: CLAW, end=tipp)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, -0.056)


# The library heron's rig (library/creatures/heron.json). The neck bone turns
# at the foot of the S inside the chest and the head bone where the neck meets
# the back of the skull. Bone, parent, joint, blend.
NECK_JOINT = (0.0, 0.610, -0.200)
HEAD_JOINT = (0.0, 0.870, -0.170)
BONES = [
    ("body", None, (0.0, 0.450, 0.050), 0.0),
    ("neck", "body", NECK_JOINT, 0.08),
    ("head", "neck", HEAD_JOINT, 0.05),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.05),
    ("wing_r", "body", tuple(SHOULDER), 0.04),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.05),
    ("tail", "body", (0.0, 0.350, 0.250), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("leg_r", "body", tuple(HIP), 0.04),
]

# How flight.rs folds the standing heron's wings (the mesh file's
# `wing_fold`): the inner wing and the hand on it, each (pitch, yaw, up) for
# the right wing. Set by fold_frame from where each folded piece should lie,
# inside the body, whose flanks are painted as the folded wing.
FOLD_INNER = dict(back=37.3, lean=57.3, turn=-7.0)
FOLD_HAND = dict(back=184.9, lean=50.5, turn=-19.1)


def fold_frame(back, lean, turn):
    """Span, normal and chord directions of a folded piece of the right wing:
    the span `back` degrees from straight down toward the tail, turned in by
    `turn`; the chord at right angles in the upright plane through the span,
    leaning in over the back by `lean`."""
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
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)  # span, normal, chord
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))  # roll = side * up, side +1
    return out


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    # the neck is one skin over three bones: inside the chest it stays with
    # the body, its top rides the head, so it bends along the S in flight
    marks = [("body", "body", body, ()), ("neck", "body+neck+head", neck, ()), ("plumes", "body+neck", plumes, ()),
             ("head", "head", head, ()), ("bill", "head", bill, ()), ("crest", "head", crest, ()),
             ("tail", "tail", tail, ()),
             ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
             ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        # as the game draws it standing: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The wings folded as flight.rs folds them standing ('folded'), taken out
    ('none'), or the whole bird posed in a glide ('flight'), for the overlays
    and views."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        # legs trailed back, the neck leaned out, the head turned back level,
        # the body tipped forward
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        ax = unit(J["head"] - J["neck"])
        neckish = np.isin(tags, ["body+neck+head", "body+neck"]) & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "body+neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-FLY_NECK, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP * FLY_HEAD + FLY_NECK, 0.0, 0.0))
        _turn(V, np.ones(len(V), bool), J["body"], euler_yxz(-FLY_TIP, 0.0, 0.0))
        return V
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        if how == "none":
            V[inner | (tags == f"wing_{nm}_tip")] = SHOULDER * np.array([sd, 1.0, 1.0])
            continue
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":
            V[inner | tip] = (0.0, 0.45, 0.05)  # every face shrinks to a point inside the body
            continue
        J0, J1 = J[f"wing_{nm}"], J[f"wing_{nm}_tip"]
        (p0, y0, u0), (p1, y1, u1) = fold or WING_FOLD or ((0.0, -1.45, -0.25), (0.0, -2.8, 0.0))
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            pass

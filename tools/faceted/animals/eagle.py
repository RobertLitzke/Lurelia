"""Bald eagle, traced from refs/eagle_perched.jpg and refs/eagle_flying.jpg
(the user's two four-view sheets: perched, and flying with the wings spread).

The first bird. Its rig is the hawk's (library/creatures/hawk.json, which the
eagle is `like`): a body, a head, two-bone wings (inner, then tip from the
wrist), a tail and two one-bone legs. anim/flight.rs poses it:

- The rest pose is the perched bird with its wings spread. In flight the body
  tips forward by the rig's `fly_tip` (0.55 rad) and the head turns back up by
  as much, so the body here is drawn in the perched attitude and the wings in
  a plane tilted head-up by FLY_TIP: level once the body tips.
- Perched, flight.rs folds each wing by the mesh file's `wing_fold` (see
  WING_FOLD below): the inner wing hangs down the flank, its leading edge
  along the back, and the hand turns flat over the tail.
- Legs are one bone each, tucked back in flight.

Traced at 0.91 m beak to tail tip on the perched side view (0.81 m tall); the
flying top view at the same body gives a 1.9 m span.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "eagle"
TITLE = "Bald eagle"
GAME_CREATURE = "eagle"
HEAD_FOCUS = (0.0, 0.72, -0.21)
SCALE = 1.0
ORGANIC = 1.0
# The perched body's own slope is about the hawk rig's 0.55; 0.12 more flies it
# a little nose-down, and the head turns back up by only FLY_HEAD of that, so it
# leads forward instead of standing upright over the breast (2026-12-17).
FLY_TIP = 0.67
FLY_HEAD = 0.35  # at 0.1 the perched head hung 24 degrees down, watching the ground
FLY_NECK = 0.45  # the eagle rig's fly_neck
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD, "fly_neck": 0.8}  # the neck reaches out further with the head led forward
SPAN_K = 1.08  # the wing past the shoulder, against the flying sheet's (feedback: a little short)
REFS = {
    "side": dict(image="refs/eagle_perched.jpg", crop=(1600, 100, 2400, 800), nose_px=33, rump_px=770,
                 ground_px=672, nose_z=-0.33, length=0.91, floor_cut=650, bg="edges", build=dict(wings="folded")),
    # the flying top view at the span's scale (1.88 m over 698 px), the model
    # posed as in a glide; its backdrop needed a mask cut by hand
    "top": dict(image="refs/eagle_flying.jpg", crop=(540, 760, 980, 1500), mask="refs/eagle_flying_top_mask.png",
                nose_px=37, rump_px=410, mid_px=373, nose_z=-0.474, length=1.005, build=dict(wings="flight")),
}

WHITE = rgb(238, 234, 224)
WHITE_SHADE = rgb(214, 206, 192)
BROWN = rgb(78, 54, 38)          # body
BREAST = rgb(96, 64, 44)
COVERT = rgb(124, 84, 56)        # the upper wing's coverts, lighter
COVERT_LIGHT = rgb(136, 94, 64)
REMIGES = rgb(64, 47, 38)        # flight feathers
PRIMARY = rgb(54, 42, 36)
UNDERWING = rgb(50, 35, 27)
BEAK = rgb(234, 178, 52)
BEAK_TIP = rgb(206, 140, 36)
CERE = rgb(240, 200, 84)
FOOT = rgb(230, 178, 62)
TALON = rgb(30, 27, 26)
LID = rgb(96, 74, 40)
EYE = rgb(14, 12, 11)


# ---------------------------------------------------------------- body
# A spine from the top of the neck down through the breast to the rump, in
# the perched attitude, traced from the side view along its normals: point,
# then the depth to the back (up) and to the breast (down), and the half-width
# from the front panel without the folded wings. The breast and belly are
# shallower than the sheet's perched bird, which is fluffed up: at its depth
# the eagle was much too fat in flight, where the flying sheet's body
# is a quarter of its length deep.
BODY = [  # z, y, up, down, half-width
    (-0.150, 0.700, 0.080, 0.062, 0.078),
    (-0.160, 0.660, 0.104, 0.070, 0.086),
    (-0.150, 0.600, 0.128, 0.080, 0.100),
    (-0.120, 0.530, 0.156, 0.100, 0.118),
    (-0.080, 0.470, 0.158, 0.094, 0.122),
    (-0.030, 0.410, 0.160, 0.090, 0.124),
    (0.040, 0.355, 0.160, 0.090, 0.124),
    (0.110, 0.310, 0.150, 0.084, 0.116),
    (0.190, 0.270, 0.130, 0.072, 0.100),
    (0.270, 0.240, 0.108, 0.064, 0.082),
    (0.340, 0.210, 0.088, 0.060, 0.066),
    (0.400, 0.185, 0.050, 0.040, 0.042),
]


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.86 * w, 0.64 * up), (w, 0.16 * up), (0.96 * w, -0.30 * down),
           (0.80 * w, -0.66 * down), (0.46 * w, -0.92 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def hood(c):
    """True where the white hood covers: the head and the top of the neck,
    with a ragged edge like the sheet's painted feathers."""
    return c[1] > 0.545 + 0.40 * (c[2] + 0.20) + 0.014 * hash3(c * 31.0)


def wing_zone(c):
    """Where the folded wing lies on the body: behind a front edge from the shoulder down the side of the breast,
    above a lower edge running back to the tail. 0 outside, 1 coverts, 2
    flight feathers."""
    z, y = c[2], c[1]
    front = -0.135 + (0.62 - y) * 0.25  # the wing's front edge, leaning back as it drops
    low = 0.32 - (z + 0.06) * 0.36      # its lower edge, sloping down to the tail
    if z < front or y < low or abs(c[0]) < 0.02 and y > 0.5:
        return 0
    return 1 if (z - 0.16) < (y - 0.42) * 1.3 else 2


def body_colour(c, i, j):
    if hood(c):
        return mix(WHITE, WHITE_SHADE, 0.35 + 0.3 * hash3(c * 17.0))
    w = wing_zone(c)
    if w:
        # rows of feathers across the wing, lighter and darker in turn
        row = math.floor((c[2] * 0.8 - c[1] * 0.6) / 0.045)
        tone = 0.5 + 0.5 * math.sin(row * 2.4) * 0.6 + 0.2 * hash3(c * 13.0)
        return mix(COVERT, COVERT_LIGHT, tone) if w == 1 else mix(REMIGES, COVERT, 0.3 * tone)
    front = smooth(0.0, -0.1, c[2]) * smooth(0.25, 0.45, c[1])
    return mix(BROWN, BREAST, 0.6 * front)


# BODY is the sleek flying body. Perched, an eagle is round, its breast and
# belly fluffed out as the sheet paints it: ROUND of BODY's half-width, back
# and breast depth, the folded twin (build_folded) that the game swaps in as
# the wings fold (feedback: birds look rounder perched).
ROUND = (1.15, 1.22, 1.35)  # half-width, up, down; the neck's rows (0, 1) kept


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 10, 11)]
    if round_:
        kw, ku, kd = ROUND
        g = [0.0, 0.0, 0.5] + [1.0] * len(rows)
        if level:
            g = [0.0, 0.5] + [1.0] * len(rows)
        rows = [(z, y, up * (1 + (ku - 1) * f), dn * (1 + (kd - 1) * f), w * (1 + (kw - 1) * f))
                for (z, y, up, dn, w), f in zip(rows, g)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(body_half(up, dn, w, level))) for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    end = path[-1] + fr[-1][0] * 0.03
    skin(m, rings, body_colour, start=path[0] + fr[0][0] * -0.02, end=end, jitter=0.004 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.735, -0.075])
HEAD_NOSE = np.array([0.0, 0.708, -0.262])  # the front of the cere, where the beak starts


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow ridge over the eye, cheek, jaw, throat. brow pushes the
    ridge out (an eagle's scowl)."""
    pts = [(0, a), (0.55 * w, 0.95 * a), (brow * w, 0.60 * a), (w, 0.18 * a), (0.94 * w, -0.32 * b),
           (0.72 * w, -0.74 * b), (0.32 * w, -0.97 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.062, 0.030, 0.050, 0.90)),
    (0.15, (0.078, 0.050, 0.062, 0.92)),
    (0.35, (0.086, 0.064, 0.066, 0.94)),
    (0.55, (0.084, 0.070, 0.063, 1.02)),
    (0.70, (0.074, 0.068, 0.056, 1.10)),
    (0.84, (0.058, 0.060, 0.046, 1.06)),
    (1.00, (0.036, 0.046, 0.032, 0.96)),
]
EYE_S = 0.68
EYE_UP = 0.016


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]

    def col(c, i, j):
        return mix(WHITE, WHITE_SHADE, 0.25 + 0.25 * hash3(c * 23.0))

    skin(m, rings, col, start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.006, jitter=0.0015 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: black (the user's rule since the coyote), set forward under the brow
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.40 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.016, y * 0.0115 - 0.002 * max(0.0, x)))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0012, sink=0.0008)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.84
        skin(m, [outer, lid, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0024)
    return t, u, v


# The hooked beak: deep and narrow, curving down to the hook. A path along
# its middle from inside the cere, with each ring's half-width and half-depth.
BEAK_PATH = [  # z, y, half-width, half-depth (upper mandible)
    (-0.245, 0.716, 0.032, 0.040),
    (-0.270, 0.716, 0.028, 0.036),
    (-0.292, 0.712, 0.022, 0.031),
    (-0.311, 0.702, 0.016, 0.025),
    (-0.324, 0.689, 0.011, 0.018),
    (-0.330, 0.675, 0.007, 0.011),
]
BEAK_HOOK = np.array([0.0, 0.660, -0.326])
JAW = [  # the lower mandible, under the upper's front
    (-0.240, 0.676, 0.026, 0.013),
    (-0.268, 0.675, 0.020, 0.011),
    (-0.292, 0.674, 0.012, 0.008),
]
JAW_TIP = np.array([0.0, 0.676, -0.306])


def beak_half(w, d, level=0):
    pts = [(0, d), (0.55 * w, 0.72 * d), (w, 0.05 * d), (0.82 * w, -0.70 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def beak(m, level):
    for table, end, cols in ((BEAK_PATH, BEAK_HOOK, (CERE, BEAK, BEAK_TIP)), (JAW, JAW_TIP, (BEAK, BEAK, BEAK_TIP))):
        rows = table if level == 0 else [table[i] for i in range(0, len(table), 2)] + ([table[-1]] if len(table) % 2 == 0 else [])
        path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
        fr = path_frames(path)
        rings = [place(p, u, v, full_ring(beak_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
        n = len(rows)

        def col(c, i, j, n=n, cols=cols):
            f = (i + 0.5) / n
            base = cols[0] if f < 0.2 else cols[1]
            return mix(base, cols[2], smooth(0.6, 1.0, f))

        skin(m, rings, col, start="flat", end=end, organic=0.0)


# ---------------------------------------------------------------- tail
# A flat white fan from inside the rump, down and back with the body's slope.
TAIL = [  # z, y, half-width, half-thickness, droop (how far the fan's edges hang below its middle)
    (0.300, 0.215, 0.052, 0.036, 0.000),
    (0.370, 0.183, 0.074, 0.030, 0.010),
    (0.430, 0.156, 0.096, 0.024, 0.020),
    (0.490, 0.130, 0.118, 0.018, 0.028),
    (0.545, 0.108, 0.136, 0.014, 0.034),
]


def tail_half(w, h, droop, level=0):
    pts = [(0, h), (0.6 * w, 0.8 * h - 0.45 * droop), (w, -droop), (0.6 * w, -0.8 * h - 0.45 * droop), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, dr, level))) for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    # the fan's end: each feather's tip a point, the middle ones longest
    last = rings[-1]
    tip = [p + fr[-1][0] * (0.030 * (1.0 - abs(p[0]) / 0.14)) for p in last]
    rings.append(np.array(tip))

    def col(c, i, j):
        if i == 0:
            return BROWN
        return mix(WHITE, WHITE_SHADE, 0.3 + 0.3 * hash3(c * 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- wings
# The planform from the flying top view, scaled to this body: for each station
# its distance out from the midline (x), the leading and trailing edges (z,
# back from the root's leading edge) and the thickness. Built level in the
# wing's own frame, then tilted head-up by FLY_TIP about the shoulder.
SHOULDER = np.array([0.070, 0.510, -0.085])  # inside the body: the spread wing grows out of the flank  # the right wing's joint, rest frame
WRIST_X = 0.46
WING = [  # x, lead, trail, thickness
    (0.040, 0.010, 0.260, 0.070),
    (0.150, 0.000, 0.340, 0.054),
    (0.310, -0.020, 0.372, 0.036),
    (0.400, -0.042, 0.352, 0.030),
    (WRIST_X, -0.050, 0.338, 0.027),
    (0.530, -0.042, 0.322, 0.022),
    (0.600, -0.028, 0.316, 0.018),
    (0.740, -0.004, 0.292, 0.012),
    (0.800, 0.010, 0.268, 0.010),
]
FINGERS = [  # root (x, z), tip (x, z), root width: the slotted primaries
    ((0.790, 0.030), (0.940, 0.170), 0.042),
    ((0.790, 0.078), (0.925, 0.214), 0.040),
    ((0.785, 0.126), (0.900, 0.252), 0.040),
    ((0.775, 0.172), (0.866, 0.282), 0.038),
    ((0.765, 0.215), (0.832, 0.302), 0.034),
]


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


CHORD = 1.1  # the wing's depth against the flying sheet's: a little broader (2026-12-17: wings thin)
THIN = 0.5  # of WING's thickness: a bird's wing is a thin blade


def airfoil(lead, trail, t, level=0):
    trail = lead + (trail - lead) * CHORD
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.10 * c, 0.50 * t), (lead + 0.34 * c, 0.62 * t), (lead + 0.68 * c, 0.38 * t),
           (trail, 0.03 * t), (lead + 0.66 * c, -0.12 * t), (lead + 0.30 * c, -0.28 * t), (lead + 0.08 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in (0, 2, 3, 5, 8)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.2:
            trail += 0.016  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t * THIN, level)]))
    k = len(rings[0])
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        if j >= top_n - 1:
            return UNDERWING
        f = j / max(top_n - 2, 1)  # 0 leading edge, 1 trailing edge
        wx = SHOULDER[0] + (WRIST_X - SHOULDER[0]) * SPAN_K
        hand = smooth(wx - 0.03, wx + 0.05, x)
        cov = mix(COVERT_LIGHT, COVERT, smooth(0.0, 0.35, f))
        feather = mix(REMIGES, PRIMARY, hand)
        return mix(mix(cov, feather, smooth(0.35, 0.6, f)), feather, 0.5 * hand)

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    if level == 1:
        return
    for (rx, rz), (tx, tz), wd in FINGERS:
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        pts = []
        for s, wscale in ((0.0, 1.0), (0.6, 0.7)):
            cx, cz = rx + d[0] * s, rz + d[1] * s
            th = 0.006 * (1.0 - 0.5 * s)
            hw = wscale
            pts.append([wing_point(side, cx + a * n2[0] * hw, yy, cz + a * n2[1] * hw) for a, yy in
                        ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        skin(m, [np.array(p) for p in pts], lambda c, i, j: PRIMARY if j < 2 else UNDERWING, start="flat", end=tipp)


# ---------------------------------------------------------------- legs
HIP = np.array([0.064, 0.300, 0.030])


def leg(m, level, side):
    s = np.array([side, 1.0, 1.0])
    # feathered thigh: brown "trousers" hanging from the belly, ragged hem
    path = [HIP * s, np.array([0.070, 0.235, 0.010]) * s, np.array([0.074, 0.165, -0.004]) * s]
    fr = path_frames(path)
    n = 6 if level == 0 else 4
    rings = []
    for k, (p, (t, u, v), r) in enumerate(zip(path, fr, (0.070, 0.066, 0.046))):
        rings.append(place(p, u, v, poly(n, r, r * 1.1, 0.3)))
    hem = [p + np.array([0, -0.022 * (q % 2), 0]) for q, p in enumerate(rings[-1])]
    rings.append(np.array(hem))
    skin(m, rings, lambda c, i, j: mix(BROWN, BREAST, 0.3 + 0.3 * hash3(c * 19.0)), start=path[0] + UP * 0.02, end="flat",
         organic=0.0)
    # bare yellow tarsus down to the foot
    foot = np.array([0.074 * side, 0.030, 0.000])
    path = [np.array([0.073 * side, 0.185, 0.004]), np.array([0.074 * side, 0.10, 0.000]), foot]
    fr = path_frames(path, lateral=UP)
    rings = [place(p, u, v, poly(5 if level == 0 else 4, r, r, 0.0)) for p, (t, u, v), r in zip(path, fr, (0.025, 0.021, 0.023))]
    skin(m, rings, lambda *_: FOOT, start="flat", end=foot - UP * 0.012)
    # toes: three forward, spread, and one back; each ends in a black talon
    toes = [(-0.42, 0.078), (0.0, 0.092), (0.44, 0.074), (math.pi, 0.056)]
    for ang, ln in toes if level == 0 else toes[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        p0 = foot + d * 0.010
        p1 = foot + d * ln * 0.55 + UP * 0.002
        p2 = foot + d * ln - UP * 0.010
        fr = path_frames([p0, p2], lateral=UP) if abs(d[2]) > 0.3 else path_frames([p0, p2])
        r = 0.014 if level == 0 else 0.015
        k_ = 4 if level == 0 else 3
        rings = [place(p, u, v, poly(k_, rr, rr, 0.785)) for p, (t, u, v), rr in zip((p0, p2), fr, (r, r * 0.8))]
        claw = p2 + d * 0.026 - UP * 0.020
        skin(m, rings, lambda c, i, j: FOOT, start="flat", end=None if level == 0 else p2 + d * 0.02)
        if level == 1:
            continue
        tr = [place(p2, u, v, poly(k_, r * 0.8, r * 0.8, 0.785)) for (t, u, v) in [fr[-1]]]
        skin(m, [tr[0]], lambda *_: TALON, end=claw)


# ---------------------------------------------------------------- folded wings
# What the perched eagle shows of its wings: a thin shell over each flank,
# from the bend of the wing below the hood back to the primaries crossing
# over the tail, as the sheet paints it. The game draws it in place of the
# spread wing as the bird folds (anim/mod.rs `push_parts_at`), as the heron's
# (heron.py). Cast from the spine onto the round body, lifted off it by LIFT.
FOLD_Z = [-0.150, -0.120, -0.070, 0.000, 0.070, 0.140, 0.210, 0.270]
BLADE = (0.30, 0.55, 0.80)  # rings of the primaries past the rump, part way to the tip
FOLD_TIP = np.array([0.034, 0.170, 0.575])
LIFT = 0.012
THICK = 0.010
FOLD_TOP = 0.585  # the wing's upper edge stops below the hood


def spine_at(z):
    zs = [r[0] for r in BODY[2:]]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY[2:]])), z])


def wing_low(z):
    return 0.32 - (z + 0.06) * 0.36


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 7)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.62 - (z + 0.135) / 0.25  # above this the wing's front edge passes
        return max(wing_low(z), front)

    def search(c, lo_y, a, b):
        """The angle off straight up where the body falls below lo_y."""
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        return a

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        top = max(math.radians(24.0), search(c, FOLD_TOP, 0.0, math.radians(120.0)))
        bot = max(search(c, lower_y(z), math.radians(24.0), math.radians(170.0)), top + 0.06)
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
    # past the rump the primaries leave the body: the last ring carried back
    # toward the tip, narrowing
    last = rings[-1]
    mid = last.mean(0)
    for t in (BLADE if level == 0 else BLADE[1:2]):
        rings.append(mid + (tip - mid) * t + (last - mid) * (1.0 - 0.75 * t))
    k = len(rings[0])

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face, against the body
            return REMIGES
        z, y = c[2], c[1]
        tone = 0.5 + 0.3 * math.sin(math.floor((z * 0.8 - y * 0.6) / 0.045) * 2.4) + 0.2 * hash3(c * 13.0)
        if z > 0.30 + (y - 0.30) * 0.5:  # the primaries, crossed over the tail
            return mix(PRIMARY, REMIGES, 0.3 * tone)
        if (z - 0.16) < (y - 0.42) * 1.3:  # coverts
            return mix(COVERT, COVERT_LIGHT, tone)
        return mix(REMIGES, COVERT, 0.3 * tone)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The round body and the folded wings, in the rest frame, each tagged
    with its bone: (V, T, C, tags), for export.py's `folded`."""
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


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, -0.050)


# The eagle's rig (library/creatures/eagle.json): the hawk's with a neck bone,
# so the neck, drawn upright as the bird perches, leans out ahead in flight
# by the rig's fly_neck and the head turns back level. Without it the head sat
# on top of the chest in flight, and the eagle looked much too fat.
# Bone, parent, joint, blend.
BONES = [
    ("body", None, (0.0, 0.40, 0.0), 0.0),
    ("neck", "body", (0.0, 0.540, -0.110), 0.08),
    ("head", "neck", (0.0, 0.640, -0.120), 0.16),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.05),
    ("wing_r", "body", tuple(SHOULDER), 0.04),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.05),
    ("tail", "body", (0.0, 0.225, 0.310), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("leg_r", "body", tuple(HIP), 0.04),
]

# How flight.rs folds a perched eagle's wings, for the mesh file: the inner
# wing and the tip on its inner wing, each (pitch, yaw, up) for the right
# wing; the left mirrors (yaw and roll by side, as flight.rs's own fold).
# Set by where each folded piece should lie in the rest frame (fold_frame).
# A folded wing has its feathers stacked; this one is rigid, its inner wing
# 37 cm deep, and laid on the flank it showed as a big square. So both
# pieces fold inside the body, whose flanks and back are painted as the
# folded wing (body_colour), and only the slotted primaries show, crossing
# over the tail as on the sheet. The angles came from a search that kept the
# most of the wing inside the body with the shoulder where the flying top
# view puts it (scratch fold_search.py): the inner wing hangs down and a
# little back, the hand lies flat across the rump and tail.
FOLD_INNER = dict(back=27.0, lean=33.4, turn=0.0)
FOLD_HAND = dict(back=90.0, lean=36.4, turn=1.9)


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


def fold_angles():
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)  # span, normal, chord
    R0 = np.stack(fold_frame(**FOLD_INNER), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**FOLD_HAND), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))  # roll = side * up, side +1
    return out


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    # the neck's top turns with the head, so it stretches when the head turns
    # back up in flight instead of opening at the throat
    marks = [("body", "body+neck", body, ()), ("head", "head", head, ()), ("beak", "head", beak, ()),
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
        # as the game draws it perched: the spread wings gone into the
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


def pose_wings(V, how):
    """The wings folded as flight.rs folds them perched ('folded'), or taken
    out ('none'), for the overlays and views of the perched bird."""
    V = V.copy()
    tags = np.array(TAGS)
    if how == "flight":  # the body tipped level by FLY_TIP, the head turned back up, the legs tucked
        Jb, Jh = JOINTS["body"] / SCALE, JOINTS["head"] / SCALE
        R = euler_yxz(-FLY_TIP, 0.0, 0.0)
        head = np.isin(tags, ["head"])
        legs = np.char.startswith(tags.astype(str), "leg_")
        for nm in ("leg_l", "leg_r"):
            Jl = JOINTS[nm] / SCALE
            sel = tags == nm
            V[sel] = Jl + (V[sel] - Jl) @ euler_yxz(-1.4, 0.0, 0.0).T
        V[head] = Jh + (V[head] - Jh) @ euler_yxz(FLY_TIP * FLY_HEAD, 0.0, 0.0).T
        return Jb + (V - Jb) @ R.T
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":  # shrunk into the shoulder, as the game draws a folded wing
            V[inner | tip] = SHOULDER * np.array([sd, 1.0, 1.0])
            continue
        J0, J1 = JOINTS[f"wing_{nm}"] / SCALE, JOINTS[f"wing_{nm}_tip"] / SCALE
        (p0, y0, u0), (p1, y1, u1) = WING_FOLD or ((0.0, -1.45, -0.25), (0.0, -2.8, 0.0))
        R0 = euler_yxz(p0, sd * y0, sd * u0)
        R1 = euler_yxz(p1, sd * y1, sd * u1)
        ax = unit(J1 - J0)
        sel = np.flatnonzero(inner | tip)
        for i in sel:
            p = V[i]
            beyond = tip[i] or (p - J1) @ ax > 0
            if beyond:
                V[i] = J0 + R0 @ (J1 - J0 + R1 @ (p - J1))
            else:
                V[i] = J0 + R0 @ (p - J0)
    return V


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


WING_FOLD = fold_angles()


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")

"""Toco toucan, traced from refs/toco_toucan_sheet.jpg (the user's four-view
sheet of a toucan perched on a branch: front, side, top and 3/4; no flying
views). The branch is not modelled.

The sandhill crane's code (sandhill_crane.py: a body along a sloping spine,
folded twins, the heron's wing planform cut down) without its neck, on the
library toucan's own rig: body, head, two-bone wings, tail and two one-bone
legs, no neck bone (as the starling's). Perched upright, the body leans about
0.55 rad head-up and the long tail hangs below the feet.

- Black, a white bib from under the eye down the breast, red under the tail,
  blue bare skin round the eye with an orange ring inside it.
- The bill is its own skin, nearly as long as the body: yellow over orange,
  a red ridge along the culmen, a black band at its base and a black tip.
- anim/flight.rs stands a perched bird on its rig's `floor`, the voxel model's
  lowest-voxel height (6 voxels of 0.02 m): the mesh is built feet on y = 0
  and lifted by FLOOR (as the starling); `grounded=True` (the REFS) leaves it.
- Short rounded wings from the heron's planform at about 0.72 m span, a
  little over the body's length, as a toucan's are short.

Traced at 0.70 m bill tip to tail tip, a big toco (a real one is about 0.6 m).
The voxel toucan is 0.86 m long: this one is 0.81 of its length.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "toco_toucan"
TITLE = "Toco toucan"
GAME_CREATURE = "toco_toucan"
SCALE = 1.0
HEAD_FOCUS = tuple(np.array([0.0, 0.42, -0.08]) * SCALE)
ORGANIC = 1.0
# The perched body leans 0.55 rad head-up; 0.12 more flies it a little
# nose-down (2026-12-17).
FLY_TIP = 0.67
# The bill is drawn 0.32 rad down; the head turns back up by FLY_HEAD of
# FLY_TIP so the bill points a little below level in flight.
FLY_HEAD = 1.2
FEED_HEAD = 0.0
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD, "feed_head": FEED_HEAD}
FLOOR = 6 * 0.02
REFS = {
    # dark, white and saturated pixels less the brown branch, the backdrop fit
    # round the bill and bib (refs/toco_toucan_side_mask.png); the ground is the
    # branch's top under the feet
    "side": dict(image="refs/toco_toucan_sheet.jpg", crop=(1090, 80, 1790, 575), mask="refs/toco_toucan_side_mask.png",
                 nose_px=19, rump_px=668, ground_px=382, nose_z=-0.30, length=0.70,
                 build=dict(wings="folded", grounded=True)),
}

BLACK = rgb(34, 34, 40)
BLACK_LIGHT = rgb(70, 72, 86)    # the lit facets, blue-grey
BROWN_BLACK = rgb(52, 42, 38)    # the crown's brown sheen
WING_BLACK = rgb(44, 46, 58)
UNDERWING = rgb(30, 30, 34)
WHITE = rgb(240, 234, 210)       # the bib
WHITE_SHADE = rgb(222, 208, 172)
RED = rgb(200, 40, 36)           # under the tail
YELLOW = rgb(244, 204, 64)       # the bill
ORANGE = rgb(240, 136, 36)
RIDGE = rgb(212, 62, 40)
BILL_BLACK = rgb(28, 24, 24)
SKIN = rgb(60, 150, 226)         # the bare skin round the eye
RING = rgb(244, 140, 40)
LEGS = rgb(108, 124, 152)
CLAW = rgb(40, 40, 46)
EYE = rgb(10, 8, 10)
ACCENTS = [EYE, BILL_BLACK, SKIN, RING, RED]
TAIL_COL = None


def with_mids(rows, after):
    """rows with a catmull midpoint slice after each index in `after`."""
    flat = [np.array([r[0], *r[1]], float) if isinstance(r[1], tuple) else np.array(r, float) for r in rows]
    P = [2 * flat[0] - flat[1]] + flat + [2 * flat[-1] - flat[-2]]
    out = []
    for i, r in enumerate(rows):
        out.append(r)
        if i in after:
            p0, p1, p2, p3 = P[i], P[i + 1], P[i + 2], P[i + 3]
            q = 0.5 * p1 + 0.5 * p2 + 0.125 * ((p1 - p0) - (p3 - p2))
            out.append((float(q[0]), tuple(float(v) for v in q[1:])) if isinstance(r[1], tuple) else tuple(float(v) for v in q))
    return out


def tone(c, seed=23.0):
    return mix(BLACK, BLACK_LIGHT, 0.5 * (hash3(c * seed) * 0.5 + 0.5) ** 2)


# ---------------------------------------------------------------- body
# The spine from the throat under the head down to the vent, perched; at each
# point the outline's height above (up) and below (down) it, measured upright
# on the side view, and turned square to the spine in body(). Half-widths from
# the front panel (0.12 m with the wings folded).
BODY = [  # z, y, up, down, half-width
    (-0.045, 0.250, 0.060, 0.060, 0.045),
    (-0.015, 0.238, 0.100, 0.115, 0.075),
    (0.025, 0.218, 0.130, 0.140, 0.092),
    (0.075, 0.180, 0.122, 0.130, 0.098),
    (0.130, 0.140, 0.104, 0.105, 0.092),
    (0.185, 0.112, 0.088, 0.084, 0.078),
    (0.235, 0.086, 0.066, 0.064, 0.058),
    (0.275, 0.060, 0.042, 0.040, 0.038),
]
BODY_FAR = (0, 2, 4, 6, 7)
BODY_END = 0.02


def body_half(up, down, w, level=0):
    if level == 0:
        return [(0, up), (0.52 * w, 0.92 * up), (0.88 * w, 0.60 * up), (w, 0.04 * up), (0.80 * w, -0.62 * down),
                (0.40 * w, -0.94 * down), (0, -down)]
    return [(0, up), (w, 0.0), (0, -down)]


def wing_front(y):
    """z of the folded wing's front edge at height y."""
    return 0.045 + (0.30 - y) * 0.10


def wing_low(z):
    """y of the folded wing's lower edge at z, sloping down to the tips."""
    return 0.170 - (z - 0.05) * 0.50


def bib(c):
    """The white bib: below the eye, down the breast's front."""
    return c[1] > 0.135 and c[2] < -0.005 - (0.33 - c[1]) * 0.22 + 0.06


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if bib(c):
        return mix(WHITE, WHITE_SHADE, 0.25 * (hash3(c * 21.0) * 0.5 + 0.5))
    if bib(c + np.array([0.0, 0.012, -0.012])) and y < 0.16:  # the thin red band under the bib
        return RED
    if z > 0.19 and y < 0.07 + (z - 0.19) * 0.2:  # the red undertail
        return mix(RED, BLACK, 0.15)
    return tone(c, 21.0)


SLEEK = (0.85, 0.88)  # flight body against the standing one: half-width, depth


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    if not round_:
        kw, kd = SLEEK
        rows = [(z, y, up * kd, dn * kd, w * kw) for z, y, up, dn, w in rows]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = []
    for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows):
        sq = math.sqrt(max(0.2, 1.0 - t[1] ** 2))  # upright heights -> square to the spine
        rings.append(place(p, u, v, full_ring(body_half(up * sq, dn * sq, w, level))))
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * BODY_END,
         jitter=0.002 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.330, 0.052])
HEAD_NOSE = np.array([0.0, 0.328, -0.058])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, throat."""
    if level == 0:
        return [(0, a), (0.62 * w, 0.88 * a), (brow * w, 0.40 * a), (0.88 * w, -0.45 * b), (0, -b)]
    return [(0, a), (w, 0.0), (0, -b)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.034, 0.032, 0.034, 0.90)),
    (0.28, (0.048, 0.062, 0.062, 0.94)),
    (0.60, (0.050, 0.070, 0.068, 0.98)),
    (1.00, (0.042, 0.064, 0.068, 0.96)),
]
HEAD_FAR = (0, 2, 3)
EYE_S = 0.65
EYE_UP = 0.023
EYE_AHEAD = 0.15
SKIN_R = 0.024  # the blue skin round the eye
RING_R = 0.0135  # the orange ring inside it


def eye_point():
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    return head_at(EYE_S) + v * EYE_UP


def head_colour(c):
    e = eye_point()
    d = math.hypot(c[1] - e[1], c[2] - e[2])
    if abs(c[0]) > 0.015 and c[1] < e[1] - 0.012:  # the white cheek and throat
        return mix(WHITE, WHITE_SHADE, 0.25 * (hash3(c * 23.0) * 0.5 + 0.5))
    if c[1] < e[1] - 0.030:
        return mix(WHITE, WHITE_SHADE, 0.25 * (hash3(c * 23.0) * 0.5 + 0.5))
    return mix(tone(c, 23.0), BROWN_BLACK, 0.3 if c[1] > e[1] + 0.03 else 0.0)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda *_: WHITE, start=head_at(-0.15), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    e = eye_point()
    V, T = np.asarray(V), np.asarray(T)
    m.add(V, T, [np.clip(head_colour(V[t].mean(0)) * (1 + 0.05 * hash3(V[t].mean(0) * 3.3)), 0, 1) for t in T])
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a small dark almond in the orange ring, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.35 + v * 0.05)
        ray = unit(u * side + t * EYE_AHEAD)
        c, n = surface_hit(HV, HT, e + ray * 0.3, -ray)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.15 * max(0.0, x)
            ring.append((x * 0.0090, y * 0.0084))
        # the bare blue skin and the orange ring inside it: hexagons laid on
        # the face point by point, a little proud of it, so the patch reads
        # round where the head's facets are coarse
        cs, ns = surface_hit(HV, HT, eye_point() + ray * 0.3, -ray)
        for col, r, lift in ((SKIN, SKIN_R, 0.0022), (RING, RING_R, 0.0030)):
            if level > 0 and col is RING:
                continue
            k = 7 if col is SKIN else 6
            rim = []
            for q in range(k):
                ang = 2 * math.pi * (q + 0.5) / k
                p = cs + (tt * math.cos(ang) * 1.05 + vv * math.sin(ang)) * r
                hit, hn = surface_hit(HV, HT, p + o * 0.3, -o)
                rim.append((p if hit is None else hit) + o * lift)
            hit, _ = surface_hit(HV, HT, cs + o * 0.3, -o)
            ctr = (cs if hit is None else hit) + o * (lift + 0.0008)
            rim = np.array(rim)
            if side < 0:
                rim = rim[::-1]
            skin(m, [rim], lambda *_, col=col: col, end=ctr)
        _, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0040, sink=0.0006)
        mid = lid.mean(0)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0035)
    return t, u, v


# The bill: deep and flattened from the sides, the culmen arched, the lower
# edge near straight, hooked down at the tip. Slices square to its middle line.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.052, 0.328, 0.032, 0.066),
    (-0.068, 0.329, 0.031, 0.065),
    (-0.110, 0.333, 0.028, 0.060),
    (-0.155, 0.327, 0.024, 0.056),
    (-0.200, 0.315, 0.019, 0.049),
    (-0.240, 0.299, 0.015, 0.042),
    (-0.272, 0.282, 0.010, 0.032),
]
BILL_TIP = np.array([0.0, 0.240, -0.302])
BILL_FAR = (0, 2, 4, 6)
BASE_BAND = -0.068  # behind this the bill's black band


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in BILL_FAR]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    if level == 0:  # the ridge, flat sides, a narrow keel
        half = lambda w, d: [(0, d), (0.70 * w, 0.82 * d), (w, 0.30 * d), (w, -0.30 * d), (0.62 * w, -0.85 * d), (0, -d)]  # noqa: E731
    else:
        half = lambda w, d: [(0, d), (w, 0.0), (0, -d)]  # noqa: E731
    rings = [place(p, u, v, full_ring(half(w, d))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys, ds = [-r[0] for r in BILL_PATH], [r[1] for r in BILL_PATH], [r[3] for r in BILL_PATH]

    def col(c, i, j):
        mid = float(np.interp(-c[2], zs, ys))
        d = float(np.interp(-c[2], zs, ds))
        h = (c[1] - mid) / max(d, 1e-6)
        if c[2] > BASE_BAND:
            return BILL_BLACK
        if c[2] < -0.245 + 0.03 * max(0.0, h):  # the black tip, an oval running back along the ridge
            return BILL_BLACK
        if h > 0.70:  # the red culmen
            return RIDGE
        if h > -0.05:
            return mix(YELLOW, ORANGE, 0.15 * (hash3(c * 31.0) * 0.5 + 0.5))
        return mix(ORANGE, RIDGE, 0.25 * (hash3(c * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Long and square, hanging down and back below the feet.
TAIL = [  # z, y, half-width, half-thickness
    (0.250, 0.085, 0.034, 0.022),
    (0.300, 0.020, 0.040, 0.013),
    (0.345, -0.035, 0.043, 0.008),
    (0.380, -0.078, 0.044, 0.005),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring([(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)] if level == 0
                                      else [(0, h), (w, 0.0), (0, -h)]))
             for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: TAIL_COL if TAIL_COL is not None else tone(c, 29.0),
         start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.012, seed=5, organic=0.5 * ORGANIC)


# ---------------------------------------------------------------- wings
# The heron's planform (heron.py) scaled by WING_K to a toucan's short,
# rounded wing, about 0.72 m across: for each station its distance out from the midline (x), the leading
# and trailing edges (z, back from the root's leading edge) and the thickness;
# then the slotted primaries as separate fingers on the tip bone. The chord is
# grown by CHORD_K about the leading edge. Built level in the wing's own
# frame, then tilted head-up by FLY_TIP about the shoulder.
WING_K = 0.36
SPAN_K = 1.0
CHORD_K = 1.45
SHOULDER = np.array([0.035, 0.255, 0.065])  # the right wing's joint, inside the body, rest frame
WRIST_X = 0.48 * WING_K
WRIST_LEAD = -0.056 * WING_K
WING = [(x * WING_K, lead * WING_K, (lead + (trail - lead) * CHORD_K) * WING_K, t) for x, lead, trail, t in [
    (0.060, 0.010, 0.260, 0.040),
    (0.140, 0.010, 0.300, 0.031),
    (0.220, 0.008, 0.330, 0.024),
    (0.330, -0.025, 0.305, 0.019),
    (0.405, -0.042, 0.288, 0.017),
    (0.480, -0.056, 0.267, 0.015),
    (0.650, -0.030, 0.240, 0.010),
    (0.770, -0.012, 0.205, 0.007),
]]
WING_FAR = (0, 2, 5, 7)
FINGERS = [  # root (x, z), tip (x, z), root width, in the heron's units
    ((0.750, 0.006), (0.912, 0.024), 0.056),
    ((0.754, 0.074), (0.926, 0.096), 0.060),
    ((0.748, 0.140), (0.888, 0.170), 0.054),
    ((0.745, 0.152), (0.878, 0.180), 0.044),  # far level only
]


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    if level == 0:
        return [(lead, 0.0), (lead + 0.14 * c, 0.52 * t), (lead + 0.42 * c, 0.58 * t), (trail, 0.03 * t),
                (lead + 0.30 * c, -0.28 * t)]
    return [(lead, 0.0), (lead + 0.32 * c, 0.62 * t), (trail, 0.03 * t), (lead + 0.30 * c, -0.28 * t)]


def wing_colour(c, top, f=0.0):
    """f: 0 at the leading edge to 1 at the trailing edge."""
    if not top:
        return mix(UNDERWING, BLACK, 0.5 * (hash3(c * 11.0) * 0.5 + 0.5))
    return mix(WING_BLACK, BLACK_LIGHT, 0.4 * (hash3(c * 11.0) * 0.5 + 0.5) ** 2)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in WING_FAR]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 0 < k < len(rows) - 1:
            trail += 0.008  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 4 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface
    up = tilt(np.array([0.0, 1.0, 0.0]))

    def col(c, i, j):
        return wing_colour(c, j < top_n - 1, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for q, ((rx, rz), (tx, tz), wd) in enumerate(FINGERS[:3] if level == 0 else FINGERS[::2]):
        rx, rz, tx, tz, wd = rx * WING_K, rz * WING_K * CHORD_K, tx * WING_K, tz * WING_K * CHORD_K, wd * WING_K
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        th = 0.003
        ring = np.array([wing_point(side, rx + a * n2[0], yy, rz + a * n2[1]) for a, yy in
                         ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        mid = ring.mean(0)

        def fcol(c, i, j, mid=mid):
            return mix(WING_BLACK, UNDERWING, 0.5 * (hash3(np.asarray(c) * 11.0) * 0.5 + 0.5))

        skin(m, [ring], fcol, start=mid - (tipp - mid) * 0.12, end=tipp)


# ---------------------------------------------------------------- folded wings
# What the perched toucan shows of its wings: a thin shell over each flank,
# from the shoulder under the nape back to the tips over the tail's base, cast from the spine
# onto the round body and lifted off it by LIFT.
FOLD_Z = [0.050, 0.095, 0.140, 0.185, 0.225]
FOLD_FAR = (0, 2, 4)
FOLD_TIP = np.array([0.030, 0.050, 0.300])
LIFT = 0.005
THICK = 0.005


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in FOLD_FAR]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.30 - (z - 0.045) / 0.10  # above this the wing's front edge passes
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(22.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(22.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, -0.010, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face, against the body
            return BLACK
        return mix(WING_BLACK, BLACK_LIGHT, 0.45 * (hash3(c * 13.0) * 0.5 + 0.5) ** 2)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0, grounded=False):
    """The folded wings and the round standing body, in the rest frame, each
    tagged with its bone: (V, T, C, tags), for export.py's `folded`."""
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
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- legs
# Short blue-grey legs from inside the belly to the feet on the branch, two
# toes forward and two back (zygodactyl), clawed.
HIP = np.array([0.040, 0.090, 0.095])
LEG = [  # y, x, z, radius
    (0.090, 0.040, 0.095, 0.022),
    (0.058, 0.048, 0.085, 0.0090),
    (0.030, 0.052, 0.078, 0.0085),
    (0.010, 0.054, 0.075, 0.0080),
]
LEG_FAR = (0, 1, 3)
TOES = [(-0.30, 0.040), (0.25, 0.042), (math.pi - 0.35, 0.034), (math.pi + 0.30, 0.030)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in LEG_FAR]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r, math.pi / 4 if n == 4 else math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    if side < 0:
        rings = [r[::-1] for r in rings]

    def col(c, i, j):
        if c[1] > 0.065:
            return tone(c, 41.0)
        return mix(LEGS, BLACK_LIGHT, 0.2 * (hash3(c * 41.0) * 0.5 + 0.5))

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.015, end=foot - UP * 0.006)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.005, foot[2]])
        tipp = base + d * ln - UP * 0.012
        t, u, v = path_frames([base, tipp], lateral=UP)[0]
        ring = place(base, u, v, poly(3, 0.0050, 0.0045, math.pi / 2))
        if side < 0:
            ring = ring[::-1]
        skin(m, [ring], lambda c, i, j: LEGS if np.linalg.norm(c - tipp) > 0.012 else CLAW, start="flat", end=tipp)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library toucan's rig: no neck bone, so the head turns alone about a
# joint at the back of the skull, low over the throat. Bone, parent, joint
# (traced metres), blend (game metres).
HEAD_JOINT = (0.0, 0.290, 0.030)
BONES = [
    ("body", None, (0.0, 0.150, 0.120), 0.0),
    ("head", "body", HEAD_JOINT, 0.035),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.025),
    ("wing_r", "body", tuple(SHOULDER), 0.02),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.025),
    ("tail", "body", (0.0, 0.085, 0.255), 0.02),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("leg_r", "body", tuple(HIP), 0.015),
]

# How flight.rs folds the wings while the twins swap in (the heron's angles).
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
    the head turned back up by FLY_HEAD of FLY_TIP, the body tipped forward."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP * FLY_HEAD, 0.0, 0.0))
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
        print("  " + ", ".join(f"{k} {int(((T >= a) & (T < b)).all(1).sum())}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")

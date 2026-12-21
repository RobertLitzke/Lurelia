"""Mallard drake, traced from refs/mallard_swimming.jpg and refs/mallard_flying.jpg
(the user's two four-view sheets: swimming, and flying with the wings spread).

The third bird, from the heron (heron.py): the same wings, folded twins and
fold, with a duck's body. Its rig is the library mallard's, the goose's
(library/creatures/goose.json): body, a neck bone and the head, two-bone
wings, a tail and two one-bone legs. anim/flight.rs poses it as it does the
heron: in flight the body tips forward by the rig's `fly_tip` (0.35) and the
neck leans out by `fly_neck`.

The rest pose is the bird afloat with its feet on y = 0: the swimming side
view's waterline is WATERLINE above the feet, where the voxel mallard's belly
is, so the faceted bird keeps the voxel one's heights (fowl.rs floats both by
the model's voxel size). Below the waterline a rounded keel the sheet hides.

Traced at 0.58 m bill tip to tail tip on the swimming side view (the voxel
mallard's length). The flying top view at that scale spans 1.15 m, more than a
real mallard (0.8 to 1.0 m) or the voxel one (0.98 m), so the wings are built
at SPAN_K of the sheet's span.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "mallard"
TITLE = "Mallard"
GAME_CREATURE = "mallard"
HEAD_FOCUS = (0.0, 0.31, -0.16)
SCALE = 1.0
ORGANIC = 1.0
FLY_TIP = 0.35  # the goose rig's fly_tip
# The goose rig's fly_neck 0.6 leaned the short upright neck over and, with
# the body tipped by fly_tip, laid the head on the breast. The flying sheet
# holds the head out ahead, level with the back: the body's tip alone nearly
# does that. FEED writes it into the mesh file, for this body alone.
FEED = {"fly_neck": 0.0}
WATERLINE = 0.085
SPAN_K = 0.87
REFS = {
    # the waterline is the panel's ground; afloat, the model sinks by WATERLINE
    "side": dict(image="refs/mallard_swimming.jpg", crop=(1450, 150, 2520, 622), nose_px=52, rump_px=1025,
                 ground_px=470, nose_z=-0.291, length=0.58, bg="fit", build=dict(wings="folded", afloat=True)),
    # the flying top view turned so the bill points left (mallard_flying_top.png
    # is the sheet's panel turned a quarter left), the model in a glide
    "top": dict(image="refs/mallard_flying_top.png", bg="fit", nose_px=33, rump_px=664, mid_px=649, nose_z=-0.30,
                length=0.58, build=dict(wings="flight")),
}

GREEN = rgb(30, 112, 64)
GREEN_DARK = rgb(18, 70, 52)
GREEN_BLUE = rgb(24, 84, 96)     # the sheen toward the nape
COLLAR = rgb(238, 236, 228)
CHESTNUT = rgb(112, 50, 34)
CHESTNUT_LIGHT = rgb(140, 70, 46)
FLANK = rgb(194, 186, 172)
FLANK_SHADE = rgb(170, 160, 146)
BELLY = rgb(220, 214, 204)
BACK = rgb(128, 106, 86)         # the brown back between the wings
WING_BROWN = rgb(150, 132, 112)  # coverts
WING_DARK = rgb(116, 100, 86)
PRIMARY = rgb(100, 88, 78)
UNDERWING = rgb(214, 210, 202)
SPECULUM = rgb(58, 62, 170)
SPEC_EDGE = rgb(240, 238, 232)
RUMP = rgb(26, 30, 36)           # the black rump and undertail
TAIL_WHITE = rgb(232, 228, 220)
BILL = rgb(226, 182, 52)
BILL_DARK = rgb(196, 150, 40)
NAIL = rgb(40, 36, 32)
LEGS = rgb(232, 128, 48)
LID = rgb(20, 40, 30)
EYE = rgb(14, 10, 8)
ACCENTS = [EYE, LID, NAIL, SPECULUM]


# ---------------------------------------------------------------- body
# Sections square to the length, afloat: z, top, bottom, half-width. Above
# the waterline from the swimming side view; the widths from its top view
# (about 0.115 m at the middle).
BODY = [
    (-0.212, 0.182, 0.122, 0.035),  # the breast's front, under the neck
    (-0.194, 0.208, 0.066, 0.078),
    (-0.158, 0.224, 0.046, 0.100),
    (-0.105, 0.229, 0.038, 0.112),
    (-0.040, 0.233, 0.036, 0.116),
    (0.030, 0.237, 0.038, 0.115),
    (0.095, 0.232, 0.044, 0.107),
    (0.150, 0.224, 0.056, 0.093),
    (0.198, 0.217, 0.080, 0.072),
    (0.236, 0.205, 0.116, 0.048),
]
BODY_END = (0.0, 0.188, 0.258)
FAR_BODY = (0, 2, 4, 6, 8, 9)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.52 * d),
           (0.86 * w, top - 0.80 * d), (0.48 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def breast_z(y):
    """z of the chestnut breast's back edge at height y, leaning forward as it drops."""
    return -0.072 - (0.222 - y) * 0.32


def body_colour(c, i, j):
    z, y, ax = c[2], c[1], abs(c[0])
    tone = hash3(c * 23.0)
    if z < breast_z(y):
        return mix(CHESTNUT, CHESTNUT_LIGHT, 0.2 + 0.4 * tone)
    if z > 0.198 or (z > 0.180 and y > 0.16):
        return mix(RUMP, GREEN_DARK, 0.15 * tone)
    if z > 0.176 and y < 0.16:  # the white band before the black
        return TAIL_WHITE
    if y > 0.205 and ax < 0.06:  # the back, black from the upper tail coverts on
        return mix(RUMP, GREEN_DARK, 0.15 * tone) if z > 0.12 else mix(BACK, WING_DARK, 0.4 * tone)
    if y > 0.195:  # the scapulars before the folded wing
        return mix(FLANK_SHADE, BACK, 0.5 + 0.3 * tone)
    if y < WATERLINE - 0.01:
        return mix(BELLY, FLANK_SHADE, 0.3 * tone)
    return mix(FLANK, FLANK_SHADE, 0.25 + 0.35 * tone)


# Afloat a duck is round (the sheet's body, BODY); in flight it is sleek. The
# mesh's own body is the flight one, SLEEK of the round width and depth, and
# the round one is its folded twin (build_folded), as on the heron.
SLEEK = (0.72, 0.86)  # half-width, depth


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=(0.0, 0.150, -0.222), end=BODY_END, jitter=0.003 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
NECK_ROWS = [  # z, y, half-width, front, back: up from inside the breast into the head
    (-0.128, 0.180, 0.060, 0.052, 0.050),
    (-0.128, 0.224, 0.042, 0.041, 0.040),
    (-0.123, 0.252, 0.036, 0.040, 0.038),
    (-0.118, 0.282, 0.031, 0.036, 0.034),
]


def neck_half(w, f, b, level=0):
    pts = [(0, f), (0.66 * w, 0.80 * f), (w, 0.05 * f), (0.70 * w, -0.74 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    y = c[1] + (c[2] + 0.128) * 0.35  # the collar dips toward the nape
    if y < 0.214:
        return mix(CHESTNUT, CHESTNUT_LIGHT, 0.3 * hash3(c * 19.0))
    if y < 0.232:
        return COLLAR
    return mix(GREEN, GREEN_DARK, 0.5 * hash3(c * 19.0))


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    skin(m, rings, neck_colour, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.01,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.300, -0.080])
HEAD_NOSE = np.array([0.0, 0.290, -0.207])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.58 * w, 0.92 * a), (brow * w, 0.55 * a), (w, 0.05 * a), (0.92 * w, -0.40 * b),
           (0.62 * w, -0.80 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A round, high crown
    (0.00, (0.022, 0.034, 0.030, 0.90)),
    (0.16, (0.030, 0.054, 0.044, 0.92)),
    (0.38, (0.034, 0.063, 0.047, 0.96)),
    (0.62, (0.033, 0.063, 0.044, 1.00)),
    (0.84, (0.029, 0.052, 0.038, 1.00)),
    (1.00, (0.023, 0.034, 0.032, 0.96)),
]
EYE_S = 0.66
EYE_UP = 0.030


def head_colour(c, i, j):
    tone = hash3(c * 29.0)
    if c[2] > -0.120 and c[1] > 0.300:  # the nape's blue sheen
        return mix(GREEN_BLUE, GREEN, 0.5 * tone)
    return mix(GREEN, GREEN_DARK, 0.15 + 0.55 * tone)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0015 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: black in a dark lid, on the side of the head, a little forward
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
            ring.append((math.cos(ang) * 0.0062, math.sin(ang) * 0.0055))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.72
        skin(m, [outer, lid, iris], lambda *_: LID, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0012)
    return t, u, v


# The flat bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, to the dark nail at the tip.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.196, 0.292, 0.024, 0.028),
    (-0.218, 0.284, 0.023, 0.026),
    (-0.238, 0.272, 0.022, 0.019),
    (-0.258, 0.263, 0.019, 0.014),
    (-0.276, 0.257, 0.015, 0.010),
]
BILL_TIP = np.array([0.0, 0.250, -0.292])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.70 * w, 0.62 * d), (w, -0.10 * d), (0.62 * w, -0.80 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    n = len(rings)

    def col(c, i, j):
        if i >= n - 1:
            return NAIL
        return mix(BILL, BILL_DARK, 0.15 + 0.3 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# A short white fan under the black coverts, and the drake's curl over it.
TAIL = [  # z, y, half-width, half-thickness
    (0.212, 0.190, 0.036, 0.020),
    (0.250, 0.182, 0.052, 0.011),
    (0.280, 0.170, 0.058, 0.006),
]


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    last = rings[-1]
    rings.append(np.array([p + fr[-1][0] * (0.018 * (1.0 - abs(p[0]) / 0.07)) for p in last]))
    k = len(rings[0])

    def col(c, i, j):
        if i == 0 and j in (0, 1, k - 1):  # the black coverts over its root
            return RUMP
        return mix(TAIL_WHITE, FLANK_SHADE, 0.3 * hash3(c * 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


CURL = [(0.0, 0.200, 0.226), (0.0, 0.214, 0.244), (0.0, 0.226, 0.250), (0.0, 0.232, 0.243)]
CURL_TIP = (0.0, 0.228, 0.234)


def curl(m, level):
    path = [np.array(p) for p in (CURL if level == 0 else CURL[::2])]
    fr = path_frames(path)
    r = 0.0065
    rings = [place(p, u, v, poly(3, r * (1 - 0.15 * q), r * (1 - 0.15 * q), math.pi / 2))
             for q, (p, (t, u, v)) in enumerate(zip(path, fr))]
    skin(m, rings, lambda *_: RUMP, start="flat", end=np.array(CURL_TIP))


# ---------------------------------------------------------------- wings
# The planform from the flying top view, its span cut to SPAN_K: for each
# station its distance out from the midline (x, before SPAN_K), the leading
# and trailing edges (z) and the thickness. A duck's narrow pointed wing, the
# wrist well forward. Built level in the wing's own frame (z back from the
# shoulder), then tilted head-up by FLY_TIP about the shoulder.
SHOULDER = np.array([0.040, 0.205, -0.092])  # the right wing's joint, inside the body
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness
    (0.046, -0.098, 0.118, 0.022),
    (0.083, -0.088, 0.136, 0.017),
    (0.152, -0.086, 0.125, 0.013),
    (0.221, -0.103, 0.114, 0.011),
    (0.267, -0.109, 0.100, 0.009),
    (0.335, -0.097, 0.086, 0.007),
    (0.404, -0.086, 0.078, 0.006),
    (0.473, -0.074, 0.060, 0.005),
    (0.519, -0.064, 0.036, 0.004),
    (0.556, -0.057, 0.004, 0.003),
]
WING = [(SHOULDER[0] + (x - 0.046) * SPAN_K, lead - SHOULDER[2], trail - SHOULDER[2], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_X = WING[4][0]
WRIST_LEAD = WING[4][1]
SPEC_X = (0.085, 0.235)  # the speculum along the secondaries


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


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in (0, 2, 4, 6, 8, 9)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.1:
            trail += 0.010  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return UNDERWING
        f = (j + 0.5) / (top_n - 1)  # 0 leading edge, 1 trailing edge
        if SPEC_X[0] < x < SPEC_X[1] and j == top_n - 2:  # the last face before the trailing edge
            return SPECULUM
        if x > WRIST_X - 0.01:  # the hand's primaries
            return mix(PRIMARY, WING_DARK, 0.3 * hash3(c * 13.0))
        return mix(WING_BROWN, WING_DARK, 0.2 + 0.3 * hash3(c * 13.0) + 0.3 * f)

    skin(m, rings, col, start="flat", end=wing_point(side, WING[-1][0] + 0.02, 0.0, WING[-1][1] + 0.03),
         organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the floating duck shows of its wings: a thin shell over the upper
# flank, from behind the breast back to the dark primaries crossed over the
# black rump, as the swimming sheet paints it, the speculum's blue showing at
# its lower edge. Swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.070, -0.040, 0.000, 0.050, 0.100, 0.150, 0.195]
FOLD_TIP = np.array([0.022, 0.214, 0.252])
LIFT = 0.006
THICK = 0.005


def wing_low(z):
    """y of the folded wing's lower edge at z: the pale flank feathers cover the
    rest. Behind the speculum it rises to a narrow band of primaries."""
    if z < 0.13:
        return 0.180 - (z + 0.05) * 0.16
    return 0.151 + (z - 0.13) * 0.75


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
        front = 0.232 - (z + 0.072) * 1.6  # the wing's front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(22.0), math.radians(160.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.010])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n and j != k - 1:  # the inner face, against the body
            return WING_DARK
        z = c[2]
        if z > 0.150:  # the primaries over the rump
            return mix(PRIMARY, WING_DARK, 0.4 * hash3(c * 11.0))
        if 0.04 < z < 0.15 and c[1] < wing_low(z) + 0.014:  # the speculum along the lower edge
            return SPECULUM
        if j == 0:
            return mix(BACK, WING_DARK, 0.3 * hash3(c * 11.0))
        return mix(WING_BROWN, WING_DARK, 0.2 + 0.35 * hash3(c * 11.0))

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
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
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- legs
HIP = np.array([0.040, 0.075, 0.030])
LEG = [  # y, x, z, radius: inside the belly, the short orange shank
    (0.075, 0.040, 0.030, 0.016),
    (0.040, 0.042, 0.038, 0.009),
    (0.012, 0.044, 0.044, 0.0065),
]


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    foot = path[-1]
    skin(m, rings, lambda c, *_: FLANK_SHADE if c[1] > 0.05 else LEGS, start=path[0] + UP * 0.01,
         end=foot - UP * 0.008)
    # the webbed foot: three toes spread forward, the web between them, a flat lens
    spread = [-0.42, -0.20, 0.0, 0.20, 0.42] if level == 0 else [-0.42, 0.0, 0.42]
    outline = [np.array([foot[0] - 0.008 * side, 0.004, foot[2] + 0.006])]
    for q, a in enumerate(spread):
        ln = 0.052 if q % 2 == 0 else 0.040  # toes, and the web's scallops between
        outline.append(np.array([foot[0] + math.sin(a * side) * ln, 0.003, foot[2] - math.cos(a) * ln]))
    outline.append(np.array([foot[0] + 0.008 * side, 0.004, foot[2] + 0.006]))
    if side > 0:
        outline = outline[::-1]
    c0 = np.mean(outline, 0)
    skin(m, [np.array(outline)], lambda *_: LEGS, start=c0 + UP * 0.004, end=c0 - UP * 0.002)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library mallard's rig (the goose's). Bone, parent, joint, blend.
NECK_JOINT = (0.0, 0.200, -0.128)
HEAD_JOINT = (0.0, 0.272, -0.112)
BONES = [
    ("body", None, (0.0, 0.150, 0.030), 0.0),
    ("neck", "body", NECK_JOINT, 0.04),
    ("head", "neck", HEAD_JOINT, 0.03),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.03),
    ("wing_r", "body", tuple(SHOULDER), 0.02),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.03),
    ("tail", "body", (0.0, 0.190, 0.205), 0.02),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("leg_r", "body", tuple(HIP), 0.02),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the heron's:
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


def build(level=0, head_turn=0.0, rest=False, wings="spread", afloat=False):
    m = Model()
    marks = [("body", "body", body, ()), ("neck", "body+neck+head", neck, ()),
             ("head", "head", head, ()), ("bill", "head", bill, ()),
             ("tail", "tail", tail, ()), ("curl", "tail", curl, ()),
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
        # as the game draws it afloat: the spread wings gone into the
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
    if afloat:
        V = V - np.array([0.0, WATERLINE, 0.0])
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    fly_neck = FEED.get("fly_neck", 0.6)
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        ax = unit(J["head"] - J["neck"])
        neckish = (tags == "body+neck+head") & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "body+neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-fly_neck, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP + fly_neck, 0.0, 0.0))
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

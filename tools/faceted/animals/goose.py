"""Canada goose, traced from refs/canada_goose_sheet.jpeg (the user's four-view
sheet of the goose afloat) and refs/canada_goose_flying_sheet.jpeg (flight).

The mallard's code (mallard.py, the template for waterfowl) with the heron's
long neck: one neck skin (tagged `neck+head`, as the boar's), its frames with
`flip_up=False`, and folded twins (`build_folded`). Its rig is the library
goose's (library/creatures/goose.json): body, a neck bone and the head,
two-bone wings, a tail and two one-bone legs. anim/flight.rs tips the body
forward by `fly_tip` (0.35) in flight and leans the neck out by `fly_neck`
(1.2), which lays the upright neck out ahead of the breast, as the flying
sheet holds it.

The rest pose is the bird afloat with its feet on y = 0, as the sheet draws
it and as the mallard is: the swimming side view's waterline is WATERLINE
above the feet, where the voxel goose's belly is (fowl.rs floats both by the
model's voxel size), with a rounded keel below it that the sheet hides.

Traced at 0.90 m bill tip to tail tip (a real Canada goose) and built at
SCALE, so the model is the voxel goose's length and nearly its height.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "goose"
TITLE = "Canada goose"
GAME_CREATURE = "goose"
HEAD_FOCUS = (0.0, 0.53, -0.29)
# The voxel goose is 1.00 m bill to tail and 0.77 m to the crown; traced at a
# real goose's 0.90 m, 1.15 gives 1.04 m and 0.70 m.
SCALE = 1.15
ORGANIC = 1.0
# The user wants the goose to fly level, neck out ahead, not tipped nose-down as
# the rig's fly_tip (0.35) tips a bird drawn level: 0 here, written into the
# mesh file (facets.rs reads it), as on the gull. The wings are built untilted.
# Feedback, 2026-12-17: bodies and heads flew too upright. The body now tips 0.12,
# a little nose-down, and the head turns back up by only FLY_HEAD of that.
FLY_TIP = 0.12
FLY_HEAD = 0.1
# The rig's fly_neck (1.2) left the upright neck rising 45 degrees in a glide;
# 1.85 lays it straight out ahead, the head at the back's height, as the flying
# sheet holds it. Written into the mesh file for this body.
FEED = {"fly_neck": 1.85, "fly_tip": FLY_TIP, "fly_head": FLY_HEAD}  # neck straight out ahead
# export.py's carry on the head took the upright neck's front faces (the head's
# axis points forward, so the throat below lay "ahead" of the head joint): the
# neck's last slice already runs into the head, so only the neck carries.
CARRY = ["neck"]
WATERLINE = 0.117  # 0.135 m at SCALE, the voxel goose's belly
# The sheet's span (1.24 m) is short for a goose 1.1 m beak to tail in a glide;
# 1.6 brings it near 1.6 times the length (2026-12-17: wings a little short).
SPAN_K = 1.6
CHORD_K = 1.15  # the chord grown back from the leading edge (feedback: wings thin; 1.25 read as paddles)
REFS = {
    # the waterline is the panel's ground; afloat, the model sinks by WATERLINE.
    # The mask is the `fit` cut less the water's blue (shots/faceted/goose/mkmask.py).
    "side": dict(image="refs/canada_goose_sheet.jpeg", crop=(1450, 100, 2540, 650),
                 mask="refs/canada_goose_side_mask.png", nose_px=116, rump_px=1030, ground_px=548,
                 nose_z=-0.45, length=0.90, build=dict(wings="folded", afloat=True)),
    # the afloat top view, at its own scale (breast to tail as the side view);
    # its head is turned aside, so only the body counts
    "ptop": dict(image="refs/canada_goose_sheet.jpeg", crop=(200, 560, 1260, 1420),
                 mask="refs/canada_goose_ptop_mask.png", nose_px=250, rump_px=1015, mid_px=596,
                 nose_z=-0.36, length=0.80, build=dict(wings="folded")),
    # the flying top view (bill already to the left), the model in a glide,
    # placed by the tail tip
    "top": dict(image="refs/canada_goose_flying_sheet.jpeg", crop=(380, 720, 1020, 1510),
                mask="refs/canada_goose_fly_top_mask.png", nose_px=23, rump_px=612, mid_px=392,
                nose_z=-0.567, length=1.007, build=dict(wings="flight")),
}

BLACK = rgb(30, 30, 30)
BLACK_SHEEN = rgb(56, 56, 56)
STRAP = rgb(232, 224, 208)
STRAP_SHADE = rgb(214, 204, 186)
CREAM = rgb(236, 228, 210)
CREAM_SHADE = rgb(214, 202, 182)
FLANK = rgb(160, 136, 108)
FLANK_DARK = rgb(132, 110, 86)
BAR = rgb(196, 176, 148)          # the pale feather edges barring the flank
BACK = rgb(124, 100, 78)
WING_BROWN = rgb(144, 122, 96)   # coverts
WING_DARK = rgb(112, 90, 70)
PRIMARY = rgb(70, 56, 44)
UNDERWING = rgb(150, 136, 118)
WHITE = rgb(236, 230, 218)
BELLY = rgb(222, 214, 198)
BILL = rgb(52, 54, 58)
BILL_DARK = rgb(38, 40, 44)
NAIL = rgb(26, 26, 28)
LEGS = rgb(36, 32, 30)
LID = rgb(64, 64, 66)
EYE = rgb(22, 14, 10)
ACCENTS = [EYE, LID]


# ---------------------------------------------------------------- body
# Sections square to the length, afloat: z, top, bottom, half-width. Above
# the waterline from the swimming side view; the widths from its top view
# (0.19 m at the middle; the front panel paints it as broad).
BODY = [
    (-0.362, 0.290, 0.130, 0.060),  # the breast's front, under the neck
    (-0.335, 0.322, 0.085, 0.105),
    (-0.280, 0.340, 0.058, 0.130),
    (-0.180, 0.348, 0.045, 0.162),
    (-0.040, 0.346, 0.042, 0.188),
    (0.090, 0.342, 0.046, 0.170),
    (0.170, 0.326, 0.056, 0.141),
    (0.240, 0.312, 0.085, 0.112),
    (0.300, 0.292, 0.140, 0.090),
    (0.355, 0.278, 0.196, 0.078),
]
BODY_END = (0.0, 0.250, 0.400)
FAR_BODY = (0, 2, 3, 5, 7, 9)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.52 * d),
           (0.86 * w, top - 0.80 * d), (0.48 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def breast_z(y):
    """z of the cream breast's back edge at height y, leaning back as it rises."""
    return -0.245 - max(0.0, y - 0.28) * 1.0


def body_colour(c, i, j):
    z, y, ax = c[2], c[1], abs(c[0])
    tone = hash3(c * 23.0)
    if z > 0.24 and y < 0.215 + (z - 0.24) * 0.4:  # the white undertail
        return mix(WHITE, CREAM_SHADE, 0.3 * tone)
    if z > 0.30 and y > 0.235:  # the white crescent over the black tail
        return mix(BLACK, BLACK_SHEEN, 0.3 * tone) if z > 0.345 else WHITE
    if z < breast_z(y):
        return mix(CREAM, CREAM_SHADE, 0.2 + 0.5 * tone)
    if y < WATERLINE - 0.03:  # the pale belly, under the water afloat
        return mix(BELLY, CREAM_SHADE, 0.4 * tone)
    if y > 0.315 and ax < 0.07:  # the back between the wings
        return mix(BACK, WING_DARK, 0.4 * tone)
    if y > 0.24:  # the scapulars and coverts the folded wing does not cover
        return mix(WING_BROWN, WING_DARK, 0.3 + 0.4 * tone)
    if int(math.floor((z + 0.4 * y) / 0.034)) % 3 == 0:  # pale bars down the flank
        return mix(BAR, FLANK, 0.4 * tone)
    return mix(FLANK, FLANK_DARK, 0.2 + 0.5 * tone)


# Afloat a goose is round (the sheet's body, BODY); in flight it is sleek. The
# mesh's own body is the flight one, SLEEK of the round width and depth, and
# the round one is its folded twin (build_folded), as on the heron. The flying
# top view's body is 0.6 of the afloat one's width.
SLEEK = (0.64, 0.86)  # half-width, depth


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=(0.0, 0.215, -0.372), end=BODY_END, jitter=0.004 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
NECK_ROWS = [  # z, y, half-width, front, back: up from inside the breast into the head
    # Feedback: the neck sat too far back. On the sheet its front runs straight
    # down into the breast's front, so the lower rows lean forward to it.
    (-0.280, 0.250, 0.075, 0.080, 0.060),
    (-0.272, 0.345, 0.048, 0.062, 0.048),
    (-0.250, 0.445, 0.040, 0.047, 0.046),
    (-0.226, 0.505, 0.036, 0.040, 0.036),  # into the head's underside; run further in, it poked out under the levelled head in flight
]


def neck_half(w, f, b, level=0):
    pts = [(0, f), (0.66 * w, 0.80 * f), (w, 0.05 * f), (0.70 * w, -0.74 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    if c[1] > 0.49 and strap(c):  # lower, the neck's long faces would carry the white down its front
        return mix(STRAP, STRAP_SHADE, 0.4 * hash3(c * 19.0))
    if c[1] < 0.285:  # the black stocking ends on the cream breast; higher, its long faces carried cream wedges up the front
        return mix(CREAM, CREAM_SHADE, 0.3 * hash3(c * 19.0))
    return mix(BLACK, BLACK_SHEEN, 0.45 * hash3(c * 19.0))


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    skin(m, rings, neck_colour, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.012,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.535, -0.195])
HEAD_NOSE = np.array([0.0, 0.522, -0.345])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.58 * w, 0.92 * a), (brow * w, 0.55 * a), (w, 0.05 * a), (0.92 * w, -0.40 * b),
           (0.62 * w, -0.80 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A long flat crown
    (0.00, (0.034, 0.032, 0.046, 0.90)),
    (0.22, (0.043, 0.066, 0.058, 0.93)),
    (0.52, (0.046, 0.080, 0.060, 0.96)),
    (0.82, (0.041, 0.075, 0.049, 0.99)),
    (1.00, (0.030, 0.052, 0.034, 1.00)),
]
FAR_HEAD = (0, 2, 4)
EYE_S = 0.75
EYE_UP = 0.040


def strap_front(y):
    """z of the chinstrap's front edge at height y: from under the eye down
    and forward to the chin."""
    return -0.335 + (y - 0.496) * 0.853


STRAP_TOP = 0.572
STRAP_BACK = -0.243


def strap(c):
    """The white chinstrap, by position on the head (the side panel's edges)."""
    z, y = c[2], c[1]
    return 0.455 < y < STRAP_TOP and strap_front(y) < z < STRAP_BACK


def face_colour(c):
    if strap(c):
        return mix(STRAP, STRAP_SHADE, 0.35 * hash3(c * 29.0))
    return mix(BLACK, BLACK_SHEEN, 0.15 + 0.45 * hash3(c * 29.0))


def _within(z0, z1, y0, y1):
    return lambda P: z0 < P[2] < z1 and y0 < P[1] < y1


# each edge of the chinstrap, and the stretch of head it is cut along
STRAP_EDGES = [
    (lambda P: P[2] - strap_front(P[1]), _within(-0.37, -0.25, 0.455, STRAP_TOP + 0.01)),
    (lambda P: P[2] - STRAP_BACK, _within(-0.27, -0.21, 0.455, STRAP_TOP + 0.01)),
    (lambda P: P[1] - STRAP_TOP, lambda P: strap_front(P[1]) - 0.01 < P[2] < STRAP_BACK + 0.01),
]


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: face_colour(c), start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0015 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    V, T, _ = tmp.arrays()
    # cut the faces along the strap's edges, so it has the sheet's shape
    # instead of whole facets'
    for f, where in STRAP_EDGES:
        V, T = split_at(V, T, f, 0.0, where)
    V, T = np.asarray(V), np.asarray(T)
    tone = 0.03 + 0.06 * 0.6 * ORGANIC
    m.add(V, T, [np.clip(face_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: near black in a dark grey lid, on the side of the head, a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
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
            ring.append((math.cos(ang) * 0.0105, math.sin(ang) * 0.0092))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0010, sink=0.0006)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.72
        skin(m, [outer, iris], lambda *_: LID, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0015)
    return t, u, v


# The bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, to the dark nail at the tip.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.335, 0.522, 0.024, 0.030),
    (-0.378, 0.510, 0.022, 0.022),
    (-0.420, 0.496, 0.019, 0.014),
    (-0.440, 0.490, 0.016, 0.010),
]
BILL_TIP = np.array([0.0, 0.484, -0.453])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.70 * w, 0.62 * d), (w, -0.10 * d), (0.62 * w, -0.80 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    n = len(rings)

    def col(c, i, j):
        if i >= n - 1:
            return NAIL
        return mix(BILL, BILL_DARK, 0.15 + 0.4 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# A short black fan under the white crescent, white coverts beneath.
TAIL = [  # z, y, half-width, half-thickness
    (0.330, 0.268, 0.058, 0.026),
    (0.385, 0.266, 0.074, 0.014),
    (0.428, 0.262, 0.076, 0.007),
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
    rings.append(np.array([p + fr[-1][0] * (0.022 * (1.0 - abs(p[0]) / 0.09)) for p in last]))
    k = len(rings[0])
    low = (k // 2 - 1, k // 2, k // 2 + 1)

    def col(c, i, j):
        if i == 0 and j in low:  # the white undertail coverts under its root
            return WHITE
        return mix(BLACK, BLACK_SHEEN, 0.4 * hash3(c * 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.03, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- wings
# The planform from the flying top view, its span stretched by SPAN_K: for each
# station its distance out from the midline (x, before SPAN_K), the leading
# and trailing edges (z) and the thickness. Built level in the wing's own
# frame (z back from the shoulder), then tilted head-up by FLY_TIP about the
# shoulder.
SHOULDER = np.array([0.070, 0.280, -0.100])  # the right wing's joint, inside the body
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness
    (0.100, -0.110, 0.200, 0.032),
    (0.170, -0.077, 0.190, 0.024),
    (0.248, -0.092, 0.170, 0.017),
    (0.285, -0.099, 0.158, 0.014),
    (0.350, -0.080, 0.143, 0.011),
    (0.427, -0.061, 0.150, 0.009),
    (0.530, -0.022, 0.120, 0.006),
    (0.600, 0.008, 0.072, 0.004),
]
WING = [(SHOULDER[0] + (x - 0.100) * SPAN_K, lead - SHOULDER[2], lead + (trail - lead) * CHORD_K - SHOULDER[2], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_X = WING[3][0]
WRIST_LEAD = WING[3][1]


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
    rows = WING if level == 0 else [WING[i] for i in (0, 1, 3, 5, 7)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.1:
            trail += 0.012  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return mix(UNDERWING, WING_DARK, 0.25 * hash3(c * 13.0))
        f = (j + 0.5) / (top_n - 1)  # 0 leading edge, 1 trailing edge
        if x > WRIST_X - 0.01:  # the hand's primaries
            return mix(PRIMARY, WING_DARK, 0.3 * hash3(c * 13.0))
        if f > 0.7:  # the dark secondaries
            return mix(PRIMARY, WING_DARK, 0.5 + 0.3 * hash3(c * 13.0))
        return mix(WING_BROWN, WING_DARK, 0.2 + 0.3 * hash3(c * 13.0) + 0.3 * f)

    skin(m, rings, col, start="flat", end=wing_point(side, WING[-1][0] + 0.03, 0.0, WING[-1][1] + 0.03),
         organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the floating goose shows of its wings: a thin shell over the upper
# flank, from behind the breast back to the dark primaries crossed over the
# tail, as the swimming sheet paints it. Swapped in for the spread wing as the
# bird folds (heron.py).
FOLD_Z = [-0.170, -0.080, 0.040, 0.150, 0.260]
FOLD_TIP = np.array([0.030, 0.296, 0.420])
LIFT = 0.007
THICK = 0.006


def wing_low(z):
    """y of the folded wing's lower edge at z: the barred flank feathers cover
    the rest. Behind the coverts it rises to a band of primaries."""
    if z < 0.17:
        return 0.222
    return 0.222 + (z - 0.17) * 0.55


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.340 - (z + 0.175) * 1.6  # the wing's front edge rounds down behind the breast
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n and j != k - 1:  # the inner face, against the body
            return WING_DARK
        z = c[2]
        if z > 0.200:  # the primaries over the tail
            return mix(PRIMARY, WING_DARK, 0.4 * hash3(c * 11.0))
        if j == 0:
            return mix(BACK, WING_DARK, 0.3 * hash3(c * 11.0))
        if hash3(c * 17.0) > 0.55:  # pale feather edges
            return mix(BAR, WING_BROWN, 0.5)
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
HIP = np.array([0.060, 0.115, 0.060])
LEG = [  # y, x, z, radius: inside the belly, the short black shank
    (0.115, 0.060, 0.060, 0.024),
    (0.060, 0.064, 0.070, 0.013),
    (0.016, 0.066, 0.078, 0.009),
]


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    foot = path[-1]
    skin(m, rings, lambda c, *_: BELLY if c[1] > 0.08 else LEGS, start=path[0] + UP * 0.015,
         end=foot - UP * 0.010)
    # the webbed foot: three toes spread forward, the web between them, a flat lens
    spread = [-0.42, -0.20, 0.0, 0.20, 0.42] if level == 0 else [-0.42, 0.0, 0.42]
    spread = [-0.42, 0.0, 0.42]  # under the water: three toes are plenty
    outline = [np.array([foot[0] - 0.011 * side, 0.005, foot[2] + 0.008])]
    for q, a in enumerate(spread):
        ln = 0.075  # toes, the web straight between them
        outline.append(np.array([foot[0] + math.sin(a * side) * ln, 0.004, foot[2] - math.cos(a) * ln]))
    outline.append(np.array([foot[0] + 0.011 * side, 0.005, foot[2] + 0.008]))
    if side > 0:
        outline = outline[::-1]
    c0 = np.mean(outline, 0)
    skin(m, [np.array(outline)], lambda *_: LEGS, start=c0 + UP * 0.005, end=c0 - UP * 0.002)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library goose's rig. Bone, parent, joint, blend.
# At the breast's front where the black neck leaves it: a joint inside the
# body swung the neck flat into the breast in flight, the head on the chest.
NECK_JOINT = (0.0, 0.320, -0.310)
# At the throat under the chin. The neck is tagged `neck+head`, so the head's
# axis is the head skin's own (up and forward to its middle) and its plane
# leaves the whole upright neck below it. Tagged `body+neck+head` the head's
# axis ran up the neck: the bill stayed half on the neck, and in flight the
# upper neck stood upright on the levelled head and splintered.
HEAD_JOINT = (0.0, 0.470, -0.250)
BONES = [
    ("body", None, (0.0, 0.200, 0.020), 0.0),
    ("neck", "body", NECK_JOINT, 0.10),
    ("head", "neck", HEAD_JOINT, 0.06),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.04),
    ("wing_r", "body", tuple(SHOULDER), 0.03),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.04),
    ("tail", "body", (0.0, 0.268, 0.320), 0.03),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("leg_r", "body", tuple(HIP), 0.03),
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
    marks = [("body", "body", body, ()), ("neck", "neck+head", neck, ()),
             ("head", "head", head, ()), ("bill", "head", bill, ()),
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
        neckish = (tags == "neck+head") & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-fly_neck, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP * FLY_HEAD + fly_neck, 0.0, 0.0))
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

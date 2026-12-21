"""Wandering albatross, traced from refs/albatross_flying.jpg (the user's four-view
sheet of an albatross in flight: front, side, top and three-quarter).

From the gull (gull.py): a flight-only sheet, so the body is traced level from
the flying side view and `fly_tip` is the attitude rule's 0.12 past that level
(2026-12-17). The library albatross's rig has legs but no neck: body,
head, two-bone wings, tail and one-bone legs, so the tucked pink feet are the
legs' parts. Folded twins (`build_folded`) sit it on the water or a ridge with
its wings folded.

Traced at 1.20 m bill tip to tail tip (a wandering albatross is 1.1-1.35 m).
The sheet's top view spans 2.43 m at that length; a real one spans about 3 m,
so the wings are built at SPAN_K 1.2. The voxel albatross is 1.6x a real one
in length and 1.5x in span, so SCALE is about halfway (1.25).

The gannet (gannet.py) builds through this module with its own tables: every
part function looks its tables, colours and shapes up as globals, and the
derived numbers (`wing_rows`, `wrist`, `bones`) are worked out when called.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "albatross"
TITLE = "Wandering albatross"
GAME_CREATURE = "albatross"
HEAD_FOCUS = (0.0, 0.52, -0.42)
SCALE = 1.25
ORGANIC = 1.0
FLY_TIP = 0.12
FLY_HEAD = 0.1
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
SPAN_K = 1.2
CHORD_K = 1.1
REFS = {
    "side": dict(image="refs/albatross_flying.jpg", crop=(1520, 110, 2270, 570), nose_px=22, rump_px=727,
                 ground_px=624, nose_z=-0.63, length=1.20, bg="fit", build=dict(wings="spread", legs="tucked")),
    "top": dict(image="refs/albatross_flying.jpg", crop=(510, 670, 910, 1420), bg="fit", nose_px=19, rump_px=376,
                mid_px=376, nose_z=-0.63, length=1.20, build=dict(wings="spread", legs="tucked")),
}

WHITE = rgb(242, 238, 228)
WHITE_SHADE = rgb(222, 220, 212)
CREAM = rgb(238, 230, 212)        # the breast's warm cast
BACK = WHITE                      # the back between the wings
DARK = rgb(56, 52, 52)            # the upper wing's trailing half
DARK_2 = rgb(40, 38, 40)
PRIMARY = rgb(34, 32, 34)         # the hand
COVERT = rgb(222, 220, 214)       # the pale grey-white coverts along the leading edge
COVERT_2 = rgb(196, 192, 186)
UNDERWING = rgb(236, 236, 232)
UNDER_EDGE = rgb(62, 58, 58)      # the dark trailing margin under the wing
UNDER_TIP = rgb(44, 42, 44)
TAIL_COL = rgb(236, 234, 228)
TAIL_TIP = TAIL_COL               # the gannet's tail is white to the tip too
HEAD_COL = WHITE
HEAD_SHADE = WHITE_SHADE
BROW = rgb(150, 146, 142)         # the grey smudge before the eye
BILL = rgb(228, 178, 174)
BILL_DARK = rgb(208, 146, 150)
BILL_TIP_COL = rgb(222, 196, 158)  # the yellowish hook
LEGS = rgb(216, 162, 162)
EYE = rgb(16, 12, 12)
EYE_RING = EYE
ACCENTS = [EYE, BILL_TIP_COL]
HOOK = 0.034


# ---------------------------------------------------------------- body
# Sections square to the length: z, top, bottom, half-width. Top and bottom
# from the side view (the back under the raised wing drawn as a smooth line
# from the nape to the wing's root), widths from the top view.
BODY = [
    (-0.300, 0.488, 0.352, 0.060),  # the neck, inside the head's back
    (-0.230, 0.506, 0.296, 0.112),
    (-0.150, 0.500, 0.264, 0.131),
    (-0.060, 0.490, 0.250, 0.134),
    (0.030, 0.479, 0.244, 0.132),
    (0.120, 0.464, 0.246, 0.124),
    (0.230, 0.436, 0.270, 0.103),
    (0.320, 0.402, 0.294, 0.080),
]
BODY_START = (0.0, 0.420, -0.322)
BODY_END = (0.0, 0.352, 0.372)
FAR_BODY = (0, 2, 4, 6, 7)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.62 * w, top - 0.06 * d), (0.96 * w, top - 0.30 * d), (w, top - 0.55 * d),
           (0.80 * w, top - 0.86 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def body_colour(c, i, j):
    tone = hash3(c * 23.0)
    if c[2] < -0.05 and c[1] < 0.36:
        return mix(CREAM, WHITE_SHADE, 0.3 * tone)
    if c[1] > 0.44 and abs(c[0]) < 0.07:
        return mix(BACK, WHITE_SHADE, 0.2 + 0.4 * tone)
    return mix(WHITE, WHITE_SHADE, 0.2 + 0.4 * tone)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, level))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


def top_at(z):
    zs = [r[0] for r in BODY]
    return float(np.interp(z, zs, [r[1] for r in BODY]))


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.444, -0.250])
HEAD_NOSE = np.array([0.0, 0.400, -0.462])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.60 * w, 0.90 * a), (brow * w, 0.45 * a), (w, -0.10 * b), (0.66 * w, -0.72 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.070, 0.050, 0.085, 0.92)),
    (0.28, (0.080, 0.070, 0.085, 0.95)),
    (0.57, (0.074, 0.076, 0.066, 1.00)),
    (0.80, (0.060, 0.068, 0.058, 1.00)),
    (1.00, (0.036, 0.044, 0.044, 0.96)),
]
FAR_HEAD = (0, 1, 2, 4)
EYE_S = 0.71
EYE_UP = 0.036
EYE_R = 0.012
EYE_LOOK = 0.25  # forward share of the eye's facing
N_LID = 5


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    axis = head_at(s)
    if BROW is not None and 0.45 < s < 0.75 and abs(c[0]) > 0.035 and axis[1] + EYE_UP - 0.004 < c[1] < axis[1] + EYE_UP + 0.03:
        return mix(BROW, HEAD_COL, 0.55)
    return mix(HEAD_COL, HEAD_SHADE, 0.1 + 0.4 * hash3(c * 29.0))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.15), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond on the side of the head, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = N_LID if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * (1 - EYE_LOOK) + t * EYE_LOOK)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R * 1.15, math.sin(2 * math.pi * q / n_lid) * EYE_R)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0015, sink=0.001)
        mid = lid.mean(0)
        # the lid's band in EYE_RING (the gannet's black skin), the eye itself in EYE
        skin(m, [outer, lid], lambda cc, *_: EYE if np.linalg.norm(cc - mid) < 0.55 * EYE_R else EYE_RING,
             start="flat", end=mid + o * 0.002)
    return t, u, v


# The bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, the tip hooked down.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.452, 0.402, 0.030, 0.042),
    (-0.505, 0.380, 0.021, 0.034),
    (-0.560, 0.360, 0.018, 0.030),
    (-0.600, 0.352, 0.016, 0.031),
]
BILL_TIP = np.array([0.0, 0.352, -0.636])
BILL_HOOK_Z = -0.585   # the hook's colour from here forward
FAR_BILL = (0, 2, 3)


def bill_half(w, d, level=0):
    pts = [(0, d), (0.75 * w, 0.55 * d), (w, -0.15 * d), (0.60 * w, -0.80 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill_colour(c, i, j):
    if c[2] < BILL_HOOK_Z:
        return BILL_TIP_COL
    return mix(BILL, BILL_DARK, 0.15 + 0.3 * hash3(c * 31.0))


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in FAR_BILL]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    skin(m, rings, bill_colour, start="flat", end=BILL_TIP - UP * HOOK)


# ---------------------------------------------------------------- tail
# A rounded wedge, spread a little as the top view holds it.
TAIL = [  # z, y, half-width, half-thickness
    (0.270, 0.392, 0.070, 0.030),
    (0.380, 0.362, 0.098, 0.012),
    (0.470, 0.350, 0.118, 0.006),
]
FAR_TAIL = (0, 2)


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a rounded wedge."""
    return 0.035 + 0.065 * (1 - min(1.0, abs(p[0]) / w) ** 2)


def tail_colour(c, *_):
    if TAIL_TIP is not TAIL_COL and c[2] > TAIL[-1][0] - 0.02:
        return TAIL_TIP
    return mix(TAIL_COL, WHITE_SHADE, 0.3 * hash3(c * 29.0))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p, w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.03, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# The tables above are traced with the belly at the voxel albatross's floor.
# flight.rs stands a perched bird on its feet at that floor (the voxel
# model's lowest voxel) and tucks the legs back 1.4 rad in flight, so the
# legs are built hanging, feet flat on the floor, and the whole bird is lifted
# Y_SHIFT so they reach it. FLOOR is the voxel floor in traced metres.
FLOOR = 0.304 / SCALE
Y_SHIFT = 0.090
LEG = [(0.044, 0.330, 0.150), (0.050, 0.170)]  # the hip (before the lift); the toe tip's x and z
LEG_R = (0.016, 0.011, 0.030)  # the thigh inside the belly, the shank, the web's half-width
LEG_TOE = 0.080
LEG_TUCK = -1.4
# The web points forward and down at rest, standing on its tips: flight.rs
# turns the whole leg 1.4 rad back in flight, which carries a web laid flat
# forward to hang straight down under the tail. At 55 degrees it trails down
# and back in flight.
TOE_DOWN = math.radians(55.0)


def foot(m, level, side):
    hp = np.array(LEG[0]) * np.array([side, 1.0, 1.0])
    d = np.array([0.0, -math.sin(TOE_DOWN), -math.cos(TOE_DOWN)])
    n = np.array([0.0, math.cos(TOE_DOWN), -math.sin(TOE_DOWN)])
    toe = np.array([LEG[1][0] * side, FLOOR - Y_SHIFT + 0.003, LEG[1][1]])
    ankle = toe - d * LEG_TOE
    web = ankle + d * 0.35 * LEG_TOE
    path = [hp, ankle]
    fr = path_frames(path, flip_up=False)
    r0, r1, w = LEG_R
    rings = [place(p, u, v, poly(4, r, r, 0.3)) for p, (t, u, v), r in zip(path, fr, (r0, r1))]
    rings.append(np.array([web + X * px + n * py for px, py in ((-w, 0.0), (0.0, 0.005), (w, 0.0), (0.0, -0.005))]))
    skin(m, rings, lambda c, *_: LEGS, start=hp + UP * 0.02, end=toe)


def hip(side):
    return np.array(LEG[0]) * np.array([side, 1.0, 1.0]) + UP * Y_SHIFT


# ---------------------------------------------------------------- wings
# The planform from the top view (both halves agree): for each station its
# distance out from the midline (x, before SPAN_K), the leading and trailing
# edges (z) and the thickness. A long narrow wing, the wrist at 0.53 of the
# half span with the leading edge furthest forward, the hand swept back to a
# point.
SHOULDER = np.array([0.070, 0.452, -0.180])  # the right wing's joint, inside the body
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness
    (0.070, -0.205, 0.135, 0.034),
    (0.150, -0.195, 0.115, 0.029),
    (0.270, -0.175, 0.106, 0.024),
    (0.380, -0.164, 0.108, 0.020),
    (0.490, -0.181, 0.088, 0.017),
    (0.640, -0.217, 0.044, 0.013),
    (0.760, -0.192, 0.028, 0.011),
    (0.890, -0.156, 0.047, 0.009),
    (0.960, -0.128, 0.055, 0.008),
    (1.040, -0.096, 0.056, 0.007),
    (1.140, -0.038, 0.052, 0.005),
]
WING_TIP_SHEET = (1.215, 0.022)
WRIST_I = 5
FAR_WING = (0, 2, 4, 5, 7, 10)
BLACK_SHEET = 0.95     # the hand's black (upper side) begins here, on the sheet
UNDER_BLACK_SHEET = 1.0
COVERT_F = (0.55, 0.45)  # the pale coverts' share of the chord, at the root and at the wrist
TRAIL_NOTCH = 0.012


def sheet_x(x):
    return SHOULDER[0] + (x - WING_SHEET[0][0]) * SPAN_K


def wing_rows():
    out = []
    for x, lead, trail, t in WING_SHEET:
        out.append((sheet_x(x), lead - SHOULDER[2], lead + (trail - lead) * CHORD_K - SHOULDER[2], t))
    return out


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
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.72 * c, 0.32 * t),
           (trail, 0.03 * t), (lead + 0.40 * c, -0.25 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def covert_f(x):
    wx = wing_rows()[WRIST_I][0]
    return float(np.interp(x, [SHOULDER[0], wx, sheet_x(BLACK_SHEET)], [COVERT_F[0], COVERT_F[1], 0.3]))


def upper_colour(c, f):
    """The upper wing at |x|, f 0 at the leading edge to 1 at the trailing edge."""
    x = abs(c[0])
    tone = hash3(c * 13.0)
    if x > sheet_x(BLACK_SHEET):
        return mix(PRIMARY, DARK, 0.25 * tone)
    if f < covert_f(x):
        return mix(COVERT, COVERT_2, 0.2 + 0.6 * tone)
    return mix(DARK, DARK_2, 0.2 + 0.5 * tone)


def lower_colour(c, f):
    x = abs(c[0])
    if x > sheet_x(UNDER_BLACK_SHEET):
        return UNDER_TIP
    if f > 0.8:
        return UNDER_EDGE
    return mix(UNDERWING, WHITE_SHADE, 0.3 * hash3(c * 13.0))


def wing(m, level, side):
    allrows = wing_rows()
    rows = allrows if level == 0 else [allrows[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and k > 1:
            trail += TRAIL_NOTCH  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface
    k_n = len(rings[0])

    def col(c, i, j):
        if j >= top_n - 1:  # from the trailing edge under the wing back to the leading edge
            f = 1.0 - (j - (top_n - 1) + 0.5) / (k_n - top_n + 1)
            return lower_colour(c, f)
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    tx, tz = WING_TIP_SHEET
    tip = wing_point(side, sheet_x(tx), 0.0, tz - SHOULDER[2])
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the sitting bird shows of its wings: a dark shell over the upper flank
# and back, from behind the breast to the black primaries crossed over the
# tail. Swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.150, -0.060, 0.040, 0.140, 0.240, 0.330]
FOLD_TIP = np.array([0.030, 0.400, 0.560])
FOLD_TOP_DEG = 22.0
LIFT = 0.013
THICK = 0.009
FOLD_BLACK_Z = 0.240
FOLD_LOW = (0.330, 0.18)  # the folded wing's lower edge: y at z 0.1, and its rise per metre back


def wing_low(z):
    """y of the folded wing's lower edge at z: the white flank covers the rest."""
    return FOLD_LOW[0] + max(0.0, z - 0.10) * FOLD_LOW[1]


def folded_colour(c, outer, j, n):
    if not outer:
        return DARK_2
    if c[2] > FOLD_BLACK_Z:
        return mix(PRIMARY, DARK, 0.2 * hash3(c * 11.0))
    if j == 0 and c[2] < 0.05:  # the white shoulder at the leading edge
        return COVERT
    return mix(DARK, DARK_2, 0.2 + 0.5 * hash3(c * 11.0))


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 5)]
    z0 = FOLD_Z[0]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = top_at(z0) - 0.02 - (z - z0) * 1.2  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(min(z, BODY[-1][0]))
        c[2] = z
        lo_y = lower_y(z)
        a, b = math.radians(FOLD_TOP_DEG), math.radians(160.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(FOLD_TOP_DEG)
        bot = max(a, top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            if p is None:  # behind the body: over the tail, flat
                p, nrm = np.array([side * (0.03 + 0.04 * q / (n - 1)), top_at(BODY[-1][0]) - 0.015 * q / (n - 1), z]), UP
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n or j == k - 1, j, n), start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The folded wings in the rest frame, each tagged with its bone:
    (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    return (V + UP * Y_SHIFT) * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    r = wing_rows()[WRIST_I]
    return wing_point(side, r[0], 0.0, r[1])


def bones():
    """The library albatross's rig. Bone, parent, joint, blend (game metres)."""
    s = SCALE
    up = UP * Y_SHIFT
    out = [
        ("body", None, (0.0, spine_at(0.0)[1], 0.000), 0.0),
        ("head", "body", tuple(head_at(-0.05)), 0.04 * s),
        ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.03 * s),
        ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.04 * s),
        ("wing_r", "body", tuple(SHOULDER), 0.03 * s),
        ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.04 * s),
        ("tail", "body", (0.0, TAIL[0][1] - 0.01, TAIL[0][0] - 0.01), 0.03 * s),
    ]
    out = [(b, p, tuple(np.array(j) + up), bl) for b, p, j, bl in out]
    return out + [("leg_l", "body", tuple(hip(-1)), 0.0), ("leg_r", "body", tuple(hip(1)), 0.0)]


BONES = bones()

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
            ("tail", "tail", tail, ()), ("foot_l", "leg_l", foot, (-1,)), ("foot_r", "leg_r", foot, (1,)),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", legs="down"):
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    V = V + UP * Y_SHIFT
    TAGS[:] = m.tags
    if legs == "tucked":  # as flight.rs carries them in flight, for the overlays
        tg = np.array(TAGS)
        for sd, nm in ((-1, "leg_l"), (1, "leg_r")):
            _turn(V, tg == nm, hip(sd), euler_yxz(LEG_TUCK, 0.0, 0.0))
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        # as the game draws it afloat: the spread wings gone into the
        # shoulders, the folded ones on the flanks
        V = pose_wings(V, "none")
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
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird tipped into a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        _turn(V, np.ones(len(V), bool), J["body"], euler_yxz(-FLY_TIP, 0.0, 0.0))
        return V
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":
            V[inner | tip] = SHOULDER * np.array([sd, 1.0, 1.0]) + UP * Y_SHIFT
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

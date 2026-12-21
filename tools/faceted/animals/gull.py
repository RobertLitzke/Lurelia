"""Herring gull, traced from refs/gull_flying.jpg (the user's four-view sheet of a gull
in flight: front, side, top and three-quarter from below).

From the mallard (mallard.py): the same wings, tilt and folded twins, with a
gull's body. Its rig is the library gull's (library/creatures/gull.json):
body, head, two-bone wings and a tail, no neck and no legs, so the pink feet
tucked under the tail turn with the body. anim/flight.rs tips the body forward
by the rig's `fly_tip` (0.3) in flight, for the voxel gull drawn tipped up;
this one is drawn level as the sheet's side view flies, so its file sets
`fly_tip` 0 (FEED).

The rest pose keeps the voxel gull's heights (belly about 0.24 m off the
model's floor, body centred on 0.32 m) so it floats where the voxel one did.
Traced at 0.80 m bill tip to tail tip on the side view, near the voxel gull's
0.84 m. At that scale the top view spans 1.74 m, more than the voxel gull
(1.38 m) or a real herring gull (about 1.4 m), so the wings are built at
SPAN_K of the sheet's span.

The arctic tern (arctic_tern.py) is this bird recoloured and reshaped with
`_form.swapped`: the functions look the colours and shapes up as globals.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "gull"
TITLE = "Gull"
GAME_CREATURE = "gull"
HEAD_FOCUS = (0.0, 0.39, -0.26)
SCALE = 1.0
ORGANIC = 1.0
# The voxel gull is drawn tipped up and its rig's fly_tip (0.3) levels it in
# flight. This one is traced from the flying side view, level, so FEED sets
# its own fly_tip for this body alone (facets.rs). Feedback, 2026-12-17: bodies and
# heads flew too upright, so the body tips 0.12 past level (a little nose-down)
# and the head turns back up by only FLY_HEAD of that. The wings are built
# tilted head-up by FLY_TIP, level once the body tips.
FLY_TIP = 0.12
FLY_HEAD = 0.1
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
# The sheet's full span (0.825, the voxel gull's span, read as short wings) and
# the chord grown back from the leading edge (2026-12-17: wings thin, short).
SPAN_K = 1.0
CHORD_K = 1.2
REFS = {
    "side": dict(image="refs/gull_flying.jpg", crop=(1540, 140, 2360, 660), nose_px=30, rump_px=800,
                 ground_px=728, nose_z=-0.42, length=0.80, bg="fit", build=dict(wings="spread")),
    # the top view turned so the bill points left (gull_flying_top.png is the
    # sheet's panel turned a quarter left)
    "top": dict(image="refs/gull_flying_top.png", bg="fit", nose_px=36, rump_px=628, mid_px=659, nose_z=-0.42,
                length=0.80, build=dict(wings="spread")),
}

WHITE = rgb(240, 238, 232)
WHITE_SHADE = rgb(222, 220, 214)
CREAM = rgb(238, 230, 214)        # the breast's warm cast
MANTLE = rgb(164, 170, 184)       # the blue-grey back and upper wing
MANTLE_DARK = rgb(140, 146, 160)
TRAIL = rgb(236, 236, 238)        # the white trailing edge
PRIMARY = rgb(36, 32, 32)         # the black wing tips
MIRROR = rgb(244, 244, 244)       # the white spots in the black
UNDERWING = rgb(226, 226, 228)
UNDER_TIP = rgb(70, 66, 66)
CAP = WHITE                       # the tern's black cap; a gull's head is white
BILL = rgb(238, 192, 48)
BILL_DARK = rgb(214, 166, 36)
GONYS = rgb(206, 50, 40)          # the red spot on the lower bill
LEGS = rgb(226, 150, 140)
LID = rgb(214, 160, 70)           # the pale iris round the pupil
EYE = rgb(16, 12, 10)
ACCENTS = [EYE, LID, GONYS]
HOOK = 0.012                      # how far the bill's tip turns down


# ---------------------------------------------------------------- body
# Sections square to the length: z, top, bottom, half-width. Top and bottom
# from the side view (the back under the wings is hidden there, so it is
# drawn as a smooth line from the nape to the tail); widths from the front
# and top views.
BODY = [
    (-0.205, 0.428, 0.300, 0.046),  # the neck, rising into the nape
    (-0.160, 0.420, 0.274, 0.068),
    (-0.100, 0.410, 0.256, 0.084),
    (-0.040, 0.402, 0.247, 0.088),
    (0.030, 0.396, 0.243, 0.085),
    (0.090, 0.388, 0.246, 0.075),
    (0.140, 0.378, 0.256, 0.060),
    (0.190, 0.368, 0.272, 0.042),
]
BODY_END = (0.0, 0.330, 0.228)
FAR_BODY = (0, 2, 4, 6, 7)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.52 * d),
           (0.86 * w, top - 0.80 * d), (0.48 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    tone = hash3(c * 23.0)
    if c[1] > 0.392 and abs(c[0]) < 0.055 and -0.12 < c[2] < 0.17:  # the grey mantle between the wings
        return mix(MANTLE, MANTLE_DARK, 0.3 * tone)
    if c[2] < 0.0 and c[1] < 0.33:
        return mix(CREAM, WHITE_SHADE, 0.3 * tone)
    return mix(WHITE, WHITE_SHADE, 0.2 + 0.4 * tone)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, level))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=(0.0, 0.360, -0.222), end=BODY_END, jitter=0.003 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.384, -0.165])
HEAD_NOSE = np.array([0.0, 0.374, -0.332])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.58 * w, 0.92 * a), (brow * w, 0.55 * a), (w, 0.05 * a), (0.92 * w, -0.40 * b),
           (0.62 * w, -0.80 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A long sloping forehead
    (0.00, (0.044, 0.040, 0.058, 0.90)),
    (0.22, (0.050, 0.052, 0.062, 0.92)),
    (0.45, (0.049, 0.056, 0.056, 0.96)),
    (0.68, (0.042, 0.048, 0.046, 1.00)),
    (0.87, (0.032, 0.036, 0.034, 1.00)),
    (1.00, (0.022, 0.025, 0.024, 0.96)),
]
EYE_S = 0.66
EYE_UP = 0.018


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    if CAP is not WHITE and c[1] > head_at(s)[1] + EYE_UP - 0.006 and s < 1.05:  # the tern's cap, down to the bill
        return CAP
    return mix(WHITE, WHITE_SHADE, 0.1 + 0.4 * hash3(c * 29.0))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.15), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0015 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark pupil in a pale iris, on the side of the head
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
        ring = [(math.cos(2 * math.pi * q / n_lid) * 0.0085, math.sin(2 * math.pi * q / n_lid) * 0.0076)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.55
        skin(m, [outer, lid, iris], lambda *_: LID, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0012)
    return t, u, v


# The bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, deepest at the gonys, the tip hooked down.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.322, 0.374, 0.015, 0.019),
    (-0.348, 0.366, 0.011, 0.015),
    (-0.374, 0.358, 0.009, 0.013),
    (-0.398, 0.352, 0.008, 0.014),
]
BILL_TIP = np.array([0.0, 0.352, -0.425])
GONYS_RING = 3


def bill_half(w, d, level=0):
    pts = [(0, d), (0.70 * w, 0.62 * d), (w, -0.10 * d), (0.62 * w, -0.80 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    n = len(rings)
    k = len(rings[0])

    def col(c, i, j):
        if GONYS is not None and c[1] < 0.350 and -0.404 < c[2] < -0.384:  # the gonys, low on the bill
            return GONYS
        return mix(BILL, BILL_DARK, 0.15 + 0.3 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP - UP * HOOK)


# ---------------------------------------------------------------- tail
# A square white fan, spread a little as the sheet holds it.
TAIL = [  # z, y, half-width, half-thickness
    (0.160, 0.335, 0.045, 0.022),
    (0.240, 0.330, 0.070, 0.010),
    (0.320, 0.326, 0.090, 0.006),
    (0.385, 0.324, 0.096, 0.004),
]


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a square end."""
    return 0.016


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p, w_last) for p in rings[-1]]))
    skin(m, rings, lambda c, *_: mix(WHITE, WHITE_SHADE, 0.3 * hash3(c * 29.0)),
         start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- feet
# Tucked back under the tail in flight, as the sheet draws them: a short pink
# shank and a folded web.
FOOT = [(0.034, 0.268, 0.120), (0.038, 0.262, 0.200), (0.040, 0.264, 0.262)]


def foot(m, level, side):
    path = [np.array([x * side, y, z]) for x, y, z in FOOT]
    fr = path_frames(path, flip_up=False)
    r = 0.007
    rings = [place(p, u, v, poly(4, r * (1 - 0.25 * q), r * (1 - 0.25 * q), 0.3))
             for q, (p, (t, u, v)) in enumerate(zip(path, fr))]
    skin(m, rings, lambda c, *_: WHITE_SHADE if c[2] < 0.14 else LEGS, start=path[0] - fr[0][0] * 0.01,
         end=path[-1] + fr[-1][0] * 0.050)


# ---------------------------------------------------------------- wings
# The planform from the top view's clean side, its span cut to SPAN_K: for
# each station its distance out from the midline (x, before SPAN_K), the
# leading and trailing edges (z) and the thickness. A long narrow wing, the
# wrist well out and the hand swept back to a point.
SHOULDER = np.array([0.050, 0.378, -0.110])  # the right wing's joint, inside the body
WING_SHEET = [  # x on the sheet, lead z, trail z, thickness
    (0.050, -0.140, 0.140, 0.026),
    (0.120, -0.143, 0.138, 0.021),
    (0.200, -0.139, 0.140, 0.018),
    (0.280, -0.158, 0.126, 0.015),
    (0.351, -0.182, 0.115, 0.012),
    (0.405, -0.184, 0.094, 0.010),
    (0.486, -0.170, 0.079, 0.008),
    (0.568, -0.154, 0.084, 0.007),
    (0.649, -0.135, 0.075, 0.006),
    (0.730, -0.112, 0.040, 0.005),
    (0.811, -0.081, 0.004, 0.004),
]
WING_TIP_SHEET = (0.868, -0.048)
WING = [(SHOULDER[0] + (x - 0.050) * SPAN_K, lead - SHOULDER[2], lead + (trail - lead) * CHORD_K - SHOULDER[2], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_X = WING[5][0]
WRIST_LEAD = WING[5][1]
BLACK_X = SHOULDER[0] + (0.640 - 0.050) * SPAN_K  # the black begins here
MIRROR_X = SHOULDER[0] + (0.790 - 0.050) * SPAN_K
FAR_WING = (0, 2, 4, 5, 7, 9, 10)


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
    tone = hash3(c * 13.0)
    if x > BLACK_X:
        if x > MIRROR_X and 0.25 < f < 0.8:
            return MIRROR
        return mix(PRIMARY, MANTLE_DARK, 0.15 * tone)
    if f > 0.7:  # toward the white trailing edge
        return mix(MANTLE, TRAIL, 0.55)
    return mix(MANTLE, MANTLE_DARK, 0.2 + 0.3 * tone)


def lower_colour(c):
    if abs(c[0]) > BLACK_X + 0.04:
        return UNDER_TIP
    return mix(UNDERWING, WHITE_SHADE, 0.3 * hash3(c * 13.0))


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.3:
            trail += 0.010  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return lower_colour(c)
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    tx, tz = WING_TIP_SHEET
    tip = wing_point(side, SHOULDER[0] + (tx - 0.050) * SPAN_K, 0.0, tz - SHOULDER[2])
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the floating gull shows of its wings: a grey shell over the upper flank
# and back, from behind the breast to the black primaries crossed over the
# tail, the white tertial edge along its lower side. Swapped in for the spread
# wing as the bird folds (heron.py).
FOLD_Z = [-0.110, -0.060, 0.000, 0.060, 0.120, 0.180, 0.240]
FOLD_TIP = np.array([0.020, 0.350, 0.440])
LIFT = 0.006
THICK = 0.005
FOLD_BLACK_Z = 0.200


def wing_low(z):
    """y of the folded wing's lower edge at z: the white flank covers the rest."""
    return 0.330 + max(0.0, z - 0.10) * 0.15


def folded_colour(c, outer, j, n):
    if not outer:
        return MANTLE_DARK
    z = c[2]
    if z > FOLD_BLACK_Z:
        return MIRROR if (z > 0.32 and j == 1) else mix(PRIMARY, MANTLE_DARK, 0.15 * hash3(c * 11.0))
    if j == n - 1 or (z > 0.05 and j == n - 2):  # the white tertial and secondary edge
        return TRAIL
    return mix(MANTLE, MANTLE_DARK, 0.2 + 0.35 * hash3(c * 11.0))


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
        front = 0.400 - (z + 0.110) * 1.2  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(min(z, BODY[-1][0]))
        c[2] = z
        lo_y = lower_y(z)
        a, b = math.radians(20.0), math.radians(160.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(20.0)
        bot = max(a, top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            if p is None:  # behind the body: over the tail, flat
                p, nrm = np.array([side * (0.02 + 0.03 * q / (n - 1)), 0.352 - 0.012 * q / (n - 1), z]), UP
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.010])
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
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library gull's rig. Bone, parent, joint, blend.
BONES = [
    ("body", None, (0.0, 0.320, 0.000), 0.0),
    ("head", "body", (0.0, 0.372, -0.172), 0.03),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.03),
    ("wing_r", "body", tuple(SHOULDER), 0.02),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.03),
    ("tail", "body", (0.0, 0.338, 0.170), 0.02),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the mallard's:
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
            ("tail", "tail", tail, ()), ("foot_l", "body", foot, (-1,)), ("foot_r", "body", foot, (1,)),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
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

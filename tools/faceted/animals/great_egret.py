"""Great egret, traced from refs/snowy_egret_sheet.jpeg (the user's four-view sheet
of a standing white egret: front, side, top and three-quarter).

The heron's code (animals/heron.py, the template for birds) cut to the voxel
great egret's budget (552 triangles near): the heron's far-level ring tables
used at the near level, no slotted primaries, three-sided legs and toes, an
eye of one black cone. The rig is the library great_egret's own, the heron's
bones: body, neck, head, two-bone wings, tail and two one-bone legs.

- The rest pose is the standing bird with its wings spread; the mesh's own
  body is the sleek flight one and `build_folded` gives the round standing
  body and the folded wings on the flanks, which the game swaps in as the
  wings fold (as on the heron).
- In flight the body tips forward by FLY_TIP (the standing spine's own slope,
  so it flies level) and the neck leans out by FLY_NECK, the head turned back
  level: the S stays folded back over the chest, as a heron-type bird flies.
- The sheet has no flying views. The wings are the heron's planform scaled to
  the voxel egret's span (1.74 m in game), with a rounded tip.

The sheet is labelled a snowy egret but paints a great egret: yellow bill,
black legs and feet. Those are the library entry's colours too, and the game
names it a great egret, so the bill is yellow and the legs and feet black.
The breeding plumes over the tail are three thin blades.

Traced at 1.00 m to the crown (0.97 m bill tip to the folded wing tips) on the
side panel. The voxel great egret is 1.26 m to the crown; SCALE 1.2 puts it at
the library entry's 1.2 m, a little taller than the faceted heron (0.96 m).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "great_egret"
TITLE = "Great egret"
GAME_CREATURE = "great_egret"
HEAD_FOCUS = (0.0, 0.93, -0.27)
SCALE = 1.2
ORGANIC = 1.0
# The standing spine slopes 0.40 rad down to the tail (BODY), though the body
# flies level at about 0.30; 0.45 flies it a little nose-down (2026-12-17:
# bodies and heads flew too upright; 0.52 tipped it 14 degrees).
FLY_TIP = 0.45
# The head is drawn level standing, so it turns back up by most of FLY_TIP and
# the bill points a little down; the S leans out further than the heron's old
# 0.35, which left the head standing above the back, as on the heron.
FLY_HEAD = 0.7
FLY_NECK = 0.55
FEED = {"fly_neck": FLY_NECK, "fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
REFS = {
    # a white bird on a pale backdrop: the corner cut, holes filled above the
    # legs only, so the gap between the legs stays open (great_egret_side_mask.png)
    "side": dict(image="refs/snowy_egret_sheet.jpeg", crop=(1570, 70, 2360, 790), mask="refs/great_egret_side_mask.png",
                 nose_px=19, rump_px=701, ground_px=717, nose_z=-0.56, length=0.973, build=dict(wings="folded")),
    # the standing top view, its neck stretched out: only the body's widths
    # are meant to match. Scaled by the body (877 px a metre), placed by the
    # wing tips at z 0.40.
    "top": dict(image="refs/snowy_egret_sheet.jpeg", crop=(180, 960, 1230, 1350), bg="rows",
                nose_px=118, rump_px=960, mid_px=195, nose_z=-0.56, length=0.96, build=dict(wings="folded")),
}

WHITE = rgb(246, 244, 238)
WHITE_SHADE = rgb(222, 220, 214)
CREAM = rgb(238, 232, 214)       # the folded wing's coverts, warm
FEATHER = rgb(228, 226, 220)     # flight feathers, a cooler white
UNDERWING = rgb(214, 212, 206)
BILL = rgb(240, 190, 40)         # the library entry's yellow
BILL_DARK = rgb(214, 160, 34)
LORE = rgb(176, 178, 76)         # the bare yellow-green skin before the eye
LEG_COL = rgb(44, 38, 36)            # black legs and feet
CLAW = rgb(24, 20, 18)
EYE = rgb(14, 12, 11)
ACCENTS = [EYE, CLAW, LORE]
TAIL_COL = None


# ---------------------------------------------------------------- body
# The spine from the breast down to the folded wing tips, standing; at each
# point the outline's height above (up) and below (down) it, measured upright
# on the side view and turned square to the spine in body(). Half-widths are
# under the sheet's fluffed 0.155 m (front and top panels): the folded wing
# shells add the rest.
BODY = [  # z, y, up, down, half-width
    (-0.235, 0.585, 0.060, 0.080, 0.060),
    (-0.150, 0.605, 0.135, 0.140, 0.112),
    (-0.050, 0.592, 0.178, 0.190, 0.138),
    (0.050, 0.562, 0.180, 0.195, 0.141),
    (0.150, 0.522, 0.155, 0.172, 0.128),
    (0.240, 0.478, 0.122, 0.135, 0.103),
    (0.320, 0.428, 0.096, 0.112, 0.068),
    (0.375, 0.392, 0.060, 0.070, 0.032),
]


def with_mids(rows, after):
    """rows with a catmull midpoint slice after each index in `after` (the
    v2 export's hidden-face drop took the near level to 528, under the
    609 floor; mid slices round the breast, the S of the neck and the head)."""
    flat = [np.array([r[0], *r[1]], float) if isinstance(r[1], tuple) else np.array(r, float) for r in rows]
    P = [2 * flat[0] - flat[1]] + flat + [2 * flat[-1] - flat[-2]]
    out = []
    for i, r in enumerate(rows):
        out.append(r)
        if i in after:
            p0, p1, p2, p3 = P[i], P[i + 1], P[i + 2], P[i + 3]
            q = 0.5 * p1 + 0.5 * p2 + 0.125 * ((p1 - p0) - (p3 - p2))  # catmull at u = 0.5
            out.append((float(q[0]), tuple(float(v) for v in q[1:])) if isinstance(r[1], tuple) else tuple(float(v) for v in q))
    return out


BODY = with_mids(BODY, (1, 4))
BODY_FAR = (0, 1, 4, 7, 9)  # the old far rows in the table with mid rings


def body_half(up, down, w, level=0):
    if level == 0:
        return [(0, up), (0.86 * w, 0.64 * up), (w, 0.04 * up), (0.76 * w, -0.70 * down), (0, -down)]
    return [(0, up), (w, 0.0), (0, -down)]


def wing_front(y):
    """z of the folded wing's front edge at height y: the bend high on the
    breast, the edge dropping almost straight."""
    return -0.120 + (0.70 - y) * 0.10


def wing_low(z):
    """y of the folded wing's lower edge at z, sloping down to the tips."""
    return 0.445 - (z + 0.08) * 0.30


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < wing_front(y):  # the breast
        return mix(WHITE, WHITE_SHADE, 0.15 + 0.25 * hash3(c * 21.0))
    if y < wing_low(z):  # under the wing
        return mix(WHITE_SHADE, WHITE, 0.3 + 0.3 * hash3(c * 17.0))
    tone = 0.5 + 0.35 * math.sin(math.floor((z * 0.8 - y * 0.6) / 0.05) * 2.4) + 0.2 * hash3(c * 13.0)
    return mix(WHITE, CREAM, 0.6 * tone)


SLEEK = (0.80, 0.84)  # flight body against the standing one: half-width, depth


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
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.03,
         jitter=0.003 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- neck
# The S of the neck: slices square to its middle line, from inside the chest
# up into the head, each with its half-width (the front panel's 0.035-0.04)
# and its depth ahead of the line and behind it, from the side view.
NECK_ROWS = [  # z, y, half-width, front, back
    (-0.190, 0.575, 0.060, 0.075, 0.060),
    (-0.272, 0.650, 0.044, 0.054, 0.050),
    (-0.284, 0.712, 0.038, 0.049, 0.046),
    (-0.250, 0.775, 0.033, 0.040, 0.036),
    (-0.200, 0.822, 0.032, 0.044, 0.050),
    (-0.196, 0.870, 0.030, 0.040, 0.048),
    (-0.275, 0.935, 0.024, 0.026, 0.024),  # on into the head, which aims the head bone forward
]
NECK_ROWS = with_mids(NECK_ROWS, (1, 2, 3, 4))
NECK_FAR = (0, 3, 5, 7, 10)


def neck_half(w, f, b, level=0):
    if level == 0:  # five points a side: a round S, not a hexagonal tube
        return [(0, f), (0.70 * w, 0.76 * f), (w, 0.12 * f), (0.70 * w, -0.70 * b), (0, -b)]
    return [(0, f), (w, 0.0), (0, -b)]


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in NECK_FAR]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)  # v ahead of the line all the way up the S
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]

    def col(c, i, j):
        return mix(WHITE, WHITE_SHADE, 0.15 + 0.3 * hash3(c * 19.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.02,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.935, -0.170])
HEAD_NOSE = np.array([0.0, 0.920, -0.360])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, throat."""
    if level == 0:  # six points a side: a rounded crown and throat
        return [(0, a), (0.62 * w, 0.88 * a), (brow * w, 0.45 * a), (0.92 * w, -0.30 * b), (0.55 * w, -0.85 * b),
                (0, -b)]
    return [(0, a), (w, 0.0), (0, -b)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.024, 0.016, 0.030, 0.90)),
    (0.21, (0.036, 0.050, 0.042, 0.92)),
    (0.50, (0.040, 0.068, 0.040, 0.98)),
    (0.78, (0.032, 0.052, 0.034, 1.02)),
    (1.00, (0.021, 0.030, 0.026, 0.96)),
]
HEAD = with_mids(HEAD, (1, 2))
HEAD_FAR = (0, 3, 6)
EYE_S = 0.74
EYE_UP = 0.019


def head_colour(c, i, j):
    z, y = c[2], c[1]
    if z < -0.32 and abs(y - 0.938) < 0.016 and abs(c[0]) > 0.008:  # the bare lore before the eye
        return LORE
    return mix(WHITE, WHITE_SHADE, 0.15 + 0.3 * hash3(c * 23.0))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.10), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.001 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a black cone in a ring levelled on the face, turned a little
    # forward down the bill (a heron's prey's eye, set well forward)
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.35 + v * 0.05)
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
            ring.append((x * 0.0105, y * 0.0090))
        _, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0006)
        skin(m, [lid], lambda *_: EYE, end=lid.mean(0) + o * 0.0030)
    return t, u, v


# The dagger bill: a path along its middle from inside the face, each ring's
# half-width and half-depth, to a point.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.335, 0.925, 0.018, 0.025),
    (-0.370, 0.915, 0.015, 0.020),
    (-0.430, 0.893, 0.011, 0.012),
    (-0.500, 0.875, 0.007, 0.008),
]
BILL_TIP = np.array([0.0, 0.859, -0.558])


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    if level == 0:  # six points round: a ridge falling to the cutting edge, a rounder underside
        half = lambda w, d: [(0, d), (w, 0.10 * d), (0.68 * w, -0.70 * d), (0, -d)]  # noqa: E731
    else:
        half = lambda w, d: [(0, d), (w, 0.0), (0, -d)]  # noqa: E731
    rings = [place(p, u, v, full_ring(half(w, d))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        if j == 0 or (level == 0 and j == len(rings[0]) - 1):  # the ridge, both sides of it at the near level
            return BILL_DARK
        return mix(BILL, BILL_DARK, 0.15 + 0.2 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- plumes
# The breeding plumes from the back, trailing past the wing tips: thin
# three-sided blades, each a cone (4 triangles).
PLUMES = [  # root (x, y, z), tip (x, y, z)
    ((0.000, 0.500, 0.260), (0.000, 0.360, 0.470)),
    ((0.022, 0.470, 0.270), (0.045, 0.300, 0.450)),
    ((-0.022, 0.470, 0.270), (-0.045, 0.300, 0.450)),
]


def plumes(m, level):
    for root, tip in PLUMES if level == 0 else PLUMES[:1]:
        root, tip = np.array(root), np.array(tip)
        fr = path_frames([root, tip])
        t, u, v = fr[0]
        ring = place(root, u, v, poly(3, 0.010, 0.004, math.pi / 2))
        skin(m, [ring], lambda c, i, j: mix(WHITE, FEATHER, 0.5), start="flat", end=tip)


# ---------------------------------------------------------------- tail
# A short white fan under the folded wing tips.
TAIL = [  # z, y, half-width, half-thickness
    (0.230, 0.395, 0.040, 0.022),
    (0.310, 0.350, 0.058, 0.014),
    (0.370, 0.318, 0.068, 0.008),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring([(0, h), (w, 0.0), (0, -h)])) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: TAIL_COL if TAIL_COL is not None else mix(FEATHER, WHITE, 0.3 + 0.3 * hash3(c * 29.0)),
         start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.025, seed=5)


# ---------------------------------------------------------------- wings
# The heron's planform scaled by WING_K to the voxel egret's span, with a
# rounded tip in place of the slotted primaries. For each station its
# distance out from the midline (x), the leading and trailing edges (z, back
# from the root's leading edge) and the thickness. Built level in the wing's
# own frame, then tilted head-up by FLY_TIP about the shoulder.
WING_K = 0.80
# The voxel egret's span read as short wings, about 1.15 lengths in a glide;
# the wing past the shoulder and its chord grown (2026-12-17: thin, short).
SPAN_K = 1.2
CHORD_K = 1.25
SHOULDER = np.array([0.070, 0.655, -0.070])  # the right wing's joint, inside the body, rest frame
WRIST_X = 0.48 * WING_K
WING = [(x * WING_K, lead * WING_K, (lead + (trail - lead) * CHORD_K) * WING_K, t) for x, lead, trail, t in [  # x, lead, trail, thickness
    (0.080, 0.010, 0.270, 0.030),
    (0.220, 0.008, 0.330, 0.018),
    (0.420, -0.052, 0.290, 0.013),
    (0.560, -0.041, 0.262, 0.009),
    (0.730, -0.020, 0.240, 0.006),
    (0.840, 0.000, 0.205, 0.005),
    (0.910, 0.035, 0.140, 0.004),
]]
WING_FAR = (0, 1, 3, 5, 6)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t):
    c = trail - lead
    return [(lead, 0.0), (lead + 0.32 * c, 0.62 * t), (trail, 0.03 * t), (lead + 0.30 * c, -0.28 * t)]


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in WING_FAR]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t)]) for x, lead, trail, t in rows]
    if side < 0:
        rings = [r[::-1] for r in rings]

    def col(c, i, j):
        x = abs(c[0])
        wx = SHOULDER[0] + (WRIST_X - SHOULDER[0]) * SPAN_K
        hand = smooth(wx, wx + 0.25 * SPAN_K, x)
        return mix(mix(WHITE, FEATHER, 0.3 + 0.3 * hash3(c * 11.0)), UNDERWING, 0.35 * hand)

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the standing egret shows of its wings: a thin shell over each flank,
# from the bend high on the breast back to the tips over the tail, cast from
# the spine onto the round body and lifted off it by LIFT.
FOLD_Z = [-0.095, 0.030, 0.170, 0.300]
FOLD_FAR = (0, 2, 3)
FOLD_TIP = np.array([0.025, 0.300, 0.395])
LIFT = 0.011
THICK = 0.008


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY])), z])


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
        front = 0.70 - (z + 0.120) / 0.10  # above this the wing's front edge passes
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(24.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(24.0)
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
            return WHITE_SHADE
        z, y = c[2], c[1]
        if z > 0.20 + (y - 0.30) * 0.35:  # the flight feathers over the tail
            return mix(FEATHER, WHITE, 0.3 * hash3(c * 13.0) + 0.2)
        tone = 0.5 + 0.35 * math.sin(math.floor((z * 0.8 - y * 0.6) / 0.05) * 2.4) + 0.2 * hash3(c * 11.0)
        return mix(WHITE, CREAM, 0.7 * tone)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The folded wings alone, in the rest frame, each tagged with its wing
    bone, plus the round standing body: (V, T, C, tags), for export.py's
    `folded`."""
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
HIP = np.array([0.050, 0.420, 0.030])
LEG = [  # y, x, z, radius: feathered inside the belly, the black shank, the joint, the tarsus
    (0.420, 0.050, 0.030, 0.024),
    (0.330, 0.056, 0.032, 0.014),
    (0.200, 0.062, 0.036, 0.013),
    (0.020, 0.066, 0.028, 0.011),
]
TOES = [(-0.45, 0.100), (0.0, 0.118), (0.45, 0.095), (math.pi, 0.055)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in (0, 2, 3)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    if side < 0:
        rings = [r[::-1] for r in rings]

    def col(c, i, j):
        if c[1] > 0.37:
            return WHITE_SHADE
        return LEG_COL

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.02, end=foot - UP * 0.012)
    # toes: three long ones spread forward and one back, each a thin cone
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.008, foot[2]])
        tipp = base + d * ln - UP * 0.006
        t, u, v = path_frames([base, tipp], lateral=UP)[0]
        ring = place(base, u, v, poly(3, 0.006, 0.006, math.pi / 2))
        if side < 0:
            ring = ring[::-1]
        skin(m, [ring], lambda c, i, j: LEG_COL if np.linalg.norm(c - tipp) > 0.03 else CLAW, start="flat", end=tipp)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, -0.052 * WING_K)


# The library great_egret's rig (the heron's bones). The neck bone turns at
# the foot of the S inside the chest, the head bone at the throat under the
# chin. Bone, parent, joint, blend.
NECK_JOINT = (0.0, 0.620, -0.215)
HEAD_JOINT = (0.0, 0.872, -0.222)
BONES = [
    ("body", None, (0.0, 0.470, 0.050), 0.0),
    ("neck", "body", NECK_JOINT, 0.08),
    ("head", "neck", HEAD_JOINT, 0.05),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.05),
    ("wing_r", "body", tuple(SHOULDER), 0.04),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.05),
    ("tail", "body", (0.0, 0.390, 0.240), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("leg_r", "body", tuple(HIP), 0.04),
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


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    # the neck is one skin over three bones: inside the chest it stays with
    # the body, its top rides the head, so it bends along the S in flight
    marks = [("body", "body", body, ()), ("neck", "body+neck+head", neck, ()), ("plumes", "body", plumes, ()),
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
    """The spread wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        ax = unit(J["head"] - J["neck"])
        neckish = np.isin(tags, ["body+neck+head"]) & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "body+neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-FLY_NECK, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP * FLY_HEAD + FLY_NECK, 0.0, 0.0))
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            print("  ", k, int(((T >= a) & (T < b)).all(1).sum()))
        FV, FT, FC, _ = build_folded(lv)
        print("  folded twins", len(FT))

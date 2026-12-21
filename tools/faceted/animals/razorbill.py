"""Razorbill, the base of the diving auks: the snowy plover's code (snowy_plover.py)
with an upright auk's tables, after the library entry's notes and colours (no
sheet). Stands upright like a small penguin, legs far back, black above and
sharply white below, a deep blade of a black bill crossed by a white line, a
fine white line from the bill to the eye, short narrow pointed wings with a
white trailing edge, a short pointed tail, black webbed feet.

Built through `_form.swapped` on the plover: its body, head, eye, wing and twin
code is reused, with every table its own and these parts swapped for an auk's:
`folded_wing` (the plover's has its own front edge in its numbers), `leg`
(webbed feet), `bill` (banded by BILL_BANDS, which the puffin repaints),
`tail_colour`, `head_colour` and `upper_colour`. HARLEQUIN paints the whole
body (white front and belly, black back and flanks).

The body is an upright egg (PROFILE) whose middle line rises 0.70 rad toward the head;
the rig's `fly_tip` is 0.6, and FLY_TIP 0.82 (the body's 0.70 and the 0.12
nose-down margin of 2026-12-17) flies it level, the head turning back up by FLY_HEAD 0.85 of that so it
looks ahead rather than at the sea below. Puffin and murrelet are forms of
this module (puffin.py, marbled_murrelet.py), as their library entries are
`like: razorbill`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import snowy_plover as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import (rgb, mix, hash3, path_frames, place, poly, full_ring, skin, surface_hit, unit, UP)  # noqa: E402

NAME = "razorbill"
TITLE = "Razorbill"
GAME_CREATURE = "razorbill"
SCALE = 1.10  # traced 0.35 m bill to tail; the voxel razorbill is 0.41 m
FLY_TIP = 0.82
FLY_HEAD = 0.85
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
REFS = {}
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
HEAD_FOCUS = (0.0, 0.235 * SCALE, -0.09 * SCALE)

BLACK = rgb(24, 24, 28)
BLACK_SHEEN = rgb(44, 44, 50)
WHITE = rgb(238, 236, 230)
WHITE_SHADE = rgb(214, 212, 206)
LEGS = rgb(34, 34, 38)
EYE = rgb(14, 12, 12)
ACCENTS = [EYE]
# colour hooks a form sets
BACK_COL, BACK_SHADE = BLACK, BLACK_SHEEN
BELLY_COL, BELLY_SHADE = WHITE, WHITE_SHADE
MOTTLE = None  # a form's mottled back: colour fn(c) or None
FRONT_UP = 0.0  # how far the white front reaches up the breast (a share of the depth)


def black(c, seed=13.0):
    return mix(BACK_COL, BACK_SHADE, 0.6 * (hash3(c * seed) * 0.5 + 0.5))


def white(c, seed=17.0):
    return mix(BELLY_COL, BELLY_SHADE, 0.5 * (hash3(c * seed) * 0.5 + 0.5))


# ---------------------------------------------------------------- body
# An upright egg, cut in vertical slices: z, top, bottom, half-width. Its
# middle line rises about 0.70 rad toward the head.
PROFILE = [  # z, top, bottom, half-width
    (-0.095, 0.232, 0.190, 0.024),  # the throat, inside the head
    (-0.080, 0.242, 0.165, 0.040),
    (-0.060, 0.240, 0.130, 0.054),
    (-0.035, 0.228, 0.098, 0.062),
    (-0.010, 0.210, 0.072, 0.066),
    (0.015, 0.188, 0.052, 0.066),
    (0.040, 0.162, 0.040, 0.062),
    (0.065, 0.135, 0.036, 0.054),
    (0.090, 0.106, 0.040, 0.042),
    (0.110, 0.083, 0.050, 0.028),
    (0.125, 0.068, 0.058, 0.016),
]
PZ = [r[0] for r in PROFILE]
AXIS_SLOPE = 0.84


def axis_y(z):
    """The body's middle line, carried on straight past its ends."""
    mids = [(r[1] + r[2]) / 2 for r in PROFILE]
    if z > PZ[-1]:
        return mids[-1] - (z - PZ[-1]) * AXIS_SLOPE
    return float(np.interp(z, PZ, mids))


def depth(z):
    return float(np.interp(z, PZ, [(r[1] - r[2]) / 2 for r in PROFILE]))


def half_w(z):
    return float(np.interp(z, PZ, [r[3] for r in PROFILE]))


MIDS = (2, 3, 4, 5, 6)  # a ring between these and the next (near level): the planes of the breast, and the 609 floor


def _with_mids(rows):
    out = []
    for i, r in enumerate(rows):
        out.append(r)
        if i in MIDS:
            out.append(tuple((a + b) / 2 for a, b in zip(r, rows[i + 1])))
    return out


BODY = _with_mids(PROFILE)
FAR_BODY = tuple(BODY.index(PROFILE[i]) for i in (0, 2, 4, 6, 8, 10))
BODY_START = (0.0, 0.214, -0.102)
BODY_END = (0.0, axis_y(0.133), 0.133)


def wing_low(z):
    """y of the folded wing's lower edge at z: a little under the spine."""
    return axis_y(z) - 0.30 * depth(z)


def front_white(c):
    """On the white front and belly: under a line a little below the spine,
    rising onto the breast."""
    z, y = c[2], c[1]
    edge = axis_y(z) - (0.30 - FRONT_UP) * depth(z) * float(np.interp(z, [-0.095, -0.06, 0.0], [-1.6, 0.2, 1.0]))
    return y < edge


def harlequin(c):
    if front_white(c) and abs(c[0]) < half_w(c[2]) * 0.98 + 0.004:
        return white(c)
    if MOTTLE:
        return MOTTLE(c)
    return black(c)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.250, -0.050])
HEAD_NOSE = np.array([0.0, 0.246, -0.120])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD = [  # s: half-width, above the axis, below it, brow
    (0.00, (0.022, 0.020, 0.028, 0.90)),
    (0.22, (0.029, 0.029, 0.033, 0.94)),
    (0.46, (0.030, 0.031, 0.031, 0.97)),
    (0.70, (0.025, 0.027, 0.025, 1.00)),
    (0.92, (0.018, 0.020, 0.019, 1.00)),
]
FAR_HEAD = (0, 2, 4)
EYE_S = 0.56
EYE_UP = 0.009
EYE_R = 0.0058


def head_colour(c, i, j):
    return black(c, 29.0)


# the white line from the bill's base to the eye, along the upper face
FACE_LINE = base.blob((0.021, 0.2585, -0.104), (0.009, 0.0026, 0.017))
FACE_MARKS = [(FACE_LINE, lambda c: white(c))]

# ---------------------------------------------------------------- bill
BILL_PATH = [  # z, y, half-width, half-depth: a deep blade, hooked at the tip
    (-0.116, 0.2455, 0.0075, 0.0175),
    (-0.133, 0.2455, 0.0062, 0.0180),
    (-0.141, 0.2450, 0.0056, 0.0175),
    (-0.150, 0.2440, 0.0048, 0.0160),
    (-0.161, 0.2410, 0.0034, 0.0120),
]
BILL_TIP = np.array([0.0, 0.2340, -0.170])
# from the base toward the tip: each colour holds while z is above its limit
BILL_BANDS = [(-0.135, BLACK), (-0.140, WHITE), (-9.0, BLACK)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring([(0, d), (w, 0.0), (0, -d)])) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        k = next(k for lim, k in BILL_BANDS if c[2] > lim)
        return mix(k, k * 0.82, 0.3 * (hash3(np.asarray(c) * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
TAIL = [  # z, y, half-width, half-thickness: on along the spine's slope
    (0.104, axis_y(0.104) + 0.004, 0.022, 0.009),
    (0.126, axis_y(0.126) + 0.002, 0.024, 0.005),
    (0.146, axis_y(0.146) + 0.000, 0.018, 0.003),
]


def tail_end(p, w):
    """A pointed tail: the middle feathers longest."""
    return 0.004 + 0.016 * (1.0 - min(1.0, abs(p[0]) / max(w, 1e-6)))


def tail_colour(c, *_):
    return black(c, 29.0)


# ---------------------------------------------------------------- legs
HIP = np.array([0.024, 0.060, 0.048])
LEG = [  # y, x, z, radius
    (0.060, 0.024, 0.048, 0.011),
    (0.032, 0.026, 0.052, 0.0055),
    (0.010, 0.027, 0.044, 0.0048),
]
TOE_LEN = 0.044


def leg(m, level, side):
    """A short black leg far back, and a webbed foot: a flat lens over three toes."""
    path = [np.array([x * side, y, z]) for y, x, z, _ in LEG]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r, math.pi / 4)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, LEG)]
    foot = path[-1]
    skin(m, rings, lambda c, i, j: white(c) if c[1] > 0.050 else LEGS, start=path[0] + UP * 0.008,
         end=foot - UP * 0.006)
    outline = [np.array([foot[0] - 0.008 * side, 0.004, foot[2] + 0.006])]
    for a in (-0.40, 0.0, 0.40):
        outline.append(np.array([foot[0] + math.sin(a * side) * TOE_LEN, 0.003, foot[2] - math.cos(a) * TOE_LEN]))
    outline.append(np.array([foot[0] + 0.008 * side, 0.004, foot[2] + 0.006]))
    if side > 0:
        outline = outline[::-1]
    c0 = np.mean(outline, 0)
    skin(m, [np.array(outline)], lambda *_: LEGS, start=c0 + UP * 0.004, end=c0 - UP * 0.002)


# ---------------------------------------------------------------- wings
SHOULDER = np.array([0.040, 0.200, -0.042])
WING_PLAN = [  # out, lead, trail, thickness: short, narrow, pointed
    (0.000, -0.010, 0.066, 0.016),
    (0.050, -0.014, 0.064, 0.013),
    (0.100, -0.016, 0.056, 0.010),  # the wrist
    (0.155, -0.008, 0.044, 0.007),
    (0.205, 0.004, 0.036, 0.005),
    (0.238, 0.014, 0.032, 0.004),
]
WING_TIP_PLAN = (0.262, 0.030)
SPAN_K = 1.0
CHORD_K = 1.15
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * CHORD_K, t)
        for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X, WRIST_LEAD = WING[WRIST][0], WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.12


def upper_colour(c, j, level):
    """j 0 the coverts, 1 the middle (near level), then the trailing edge: white along
    the secondaries' tips."""
    band = j if level == 0 else (0 if j == 0 else 2)
    if band == 2 and abs(c[0]) < HAND_X:
        return white(c)
    return black(c, 13.0)


# ---------------------------------------------------------------- folded wings
FOLD_Z = [-0.052, -0.028, -0.004, 0.020, 0.044, 0.068, 0.092]
FOLD_TIP = np.array([0.012, axis_y(0.148) + 0.012, 0.148])
LIFT = 0.0025
THICK = 0.003


def folded_wing(m, level, side, body_mesh):
    """The plover's folded wing (cast from the spine onto the round body) with
    the front edge an auk's: rounding down behind the breast from the shoulder."""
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
        front = axis_y(z) + depth(z) * (0.9 - (z - FOLD_Z[0]) * 30.0)  # the front edge rounds down behind the shoulder
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = np.array([0.0, axis_y(z), z])
        lo_y = lower_y(z)
        a, b = math.radians(8.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(10.0)
        bot = max(a, top + 0.12)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, -0.004, 0.006])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if not (j < n or j == k - 1):
            return BACK_SHADE
        if MOTTLE:
            return MOTTLE(c)
        if j == n - 1 and -0.010 < c[2] < 0.075:  # the white tips of the secondaries along the folded wing
            return white(c)
        return black(c, 11.0)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


# ---------------------------------------------------------------- rig
HEAD_JOINT = (0.0, 0.222, -0.062)
FLOOR = 0.0


def names():
    """This module's tables and parts as the plover's names, read when called, so
    a form (puffin.py) that swaps them here builds through them."""
    return dict(
        SCALE=SCALE, FLY_TIP=FLY_TIP, FLOOR=FLOOR, HARLEQUIN=harlequin, BODY=BODY, FAR_BODY=FAR_BODY,
        BODY_START=BODY_START, BODY_END=BODY_END, wing_low=wing_low, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE,
        HEAD=HEAD, FAR_HEAD=FAR_HEAD, EYE_S=EYE_S, EYE_UP=EYE_UP, EYE_R=EYE_R, head_colour=head_colour,
        HEAD_MARKS=FACE_MARKS, BODY_MARKS=[], bill=bill, TAIL=TAIL, tail_end=tail_end, tail_colour=tail_colour,
        HIP=HIP, LEG=LEG, LEG_LEN=1.0, leg=leg, SHOULDER=SHOULDER, WING_PLAN=WING_PLAN,
        WING_TIP_PLAN=WING_TIP_PLAN, SPAN_K=SPAN_K, CHORD_K=CHORD_K, WING=WING, WRIST=WRIST, WRIST_X=WRIST_X,
        WRIST_LEAD=WRIST_LEAD, HAND_X=HAND_X, upper_colour=upper_colour, UNDERWING=UNDERWING, WHITE=WHITE,
        WHITE_SHADE=WHITE_SHADE, FOLD_Z=FOLD_Z, FOLD_TIP=FOLD_TIP, LIFT=LIFT, THICK=THICK,
        folded_wing=folded_wing, EYE=EYE, BONES=BONES, WING_FOLD=WING_FOLD,
    )


UNDERWING = rgb(200, 200, 198)


def bones():
    """The razorbill's rig (library/creatures/razorbill.json). Bone, parent,
    joint (traced metres), blend (game metres)."""
    S, k = SHOULDER, SCALE
    w = lambda sd: tuple(swapped(base, names(), base.wrist, sd))  # noqa: E731
    return [
        ("body", None, (0.0, 0.130, 0.010), 0.0),
        ("head", "body", HEAD_JOINT, 0.030 * k),
        ("wing_l", "body", tuple(S * np.array([-1.0, 1.0, 1.0])), 0.015 * k),
        ("wing_l_tip", "wing_l", w(-1), 0.020 * k),
        ("wing_r", "body", tuple(S), 0.015 * k),
        ("wing_r_tip", "wing_r", w(1), 0.020 * k),
        ("tail", "body", (0.0, TAIL[0][1], TAIL[0][0]), 0.015 * k),
        ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.015 * k),
        ("leg_r", "body", tuple(HIP), 0.015 * k),
    ]


BONES = []
WING_FOLD = []
BONES = bones()
WING_FOLD = swapped(base, names(), base.fold_angles)


def build(*a, **k):
    return swapped(base, names(), base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, names(), base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, names(), base.pose_wings, *a, **k)

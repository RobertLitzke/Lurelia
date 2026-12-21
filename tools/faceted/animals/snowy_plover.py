"""Snowy plover, traced from refs/plover_sheet.jpeg (the user's four-view sheet of a
standing plover: front, side, top and three-quarter; no flying views).

From the starling (starling.py): the same folded twins, `FLOOR` lift and
gull-style wings on the library plover's rig (library/creatures/snowy_plover.json:
body, head, two-bone wings, a tail and two one-bone legs, no neck), with the
heron's thin legs: a round body on stilts, a big head and a stub of a bill.
The dark ear patch, the forecrown bar and the partial breast-band patches are
painted by position on the head and the breast.

The rest pose is the bird standing, feet on y = 0, traced from the side view,
whose body leans head-up by about the rig's `fly_tip` (0.2), so the rig's
number is kept: flight tips the body forward by it and the bird flies level.
The wings are built level in their own frame and tilted head-up by FLY_TIP
about the shoulder, so they come level in a glide.

Traced at 0.186 m bill tip to tail tip, the voxel plover's length (a real one
is about 0.16 m). The sheet has no flying view, so the wing is a plover's long
pointed wing drawn to the real bird's proportions: 0.37 m across at this size
(the real bird spans about 2.1 lengths; the voxel one's 0.23 m stubs are 1.2).

The top view's lower half is lost in its cast shadow, so its mask
(refs/plover_top_mask.png) is the clean upper half mirrored.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "snowy_plover"
TITLE = "Snowy plover"
GAME_CREATURE = "snowy_plover"
HEAD_FOCUS = (0.0, 0.108, -0.055)
SCALE = 1.0
ORGANIC = 1.0
FLY_TIP = 0.32  # the plover rig's 0.2 and 0.12 more, so it flies a little nose-down
# In flight the head turns back up by only this share of FLY_TIP, so it leads
# with the body (2026-12-17: birds flew too upright).
FEED = {"fly_tip": FLY_TIP, "fly_head": 0.1}
# The game stands a perched bird on its rig's `floor` (the voxel model's
# lowest voxel, 2 up its grid at 0.006 m), so the mesh is lifted by that.
FLOOR = 2 * 0.006
REFS = {
    "side": dict(image="refs/plover_sheet.jpeg", crop=(1530, 110, 2500, 765), nose_px=30, rump_px=931,
                 ground_px=650, floor_cut=625, nose_z=-0.093, length=0.186,
                 build=dict(wings="folded", grounded=True)),
    # the top view, its clean upper half mirrored (the shadow joins the lower).
    # The midline is row 234, but overlay.py aims its top camera at y = 1 m
    # from 89.5 degrees, which on a bird 0.1 m tall puts the model 44 px off:
    # mid_px takes that back out.
    "top": dict(image="refs/plover_sheet.jpeg", crop=(180, 920, 1280, 1400), mask="refs/plover_top_mask.png",
                nose_px=36, rump_px=1061, mid_px=190, nose_z=-0.093, length=0.186,
                build=dict(wings="folded", grounded=True)),
}

# Sand above, white below
SAND = rgb(194, 174, 144)
SAND_DARK = rgb(168, 148, 120)
CROWN = rgb(186, 164, 132)
WHITE = rgb(242, 240, 232)
WHITE_SHADE = rgb(222, 220, 210)
PATCH = rgb(74, 60, 48)          # the ear patch, forecrown bar and breast patches
WING_COV = rgb(176, 156, 128)
WING_EDGE = rgb(208, 194, 168)   # the pale feather edges
WING_MID = rgb(140, 122, 100)
PRIMARY = rgb(82, 72, 60)
BAR = rgb(238, 234, 224)         # the thin white wing bar
UNDERWING = rgb(232, 230, 222)
TAIL_COL = rgb(96, 82, 68)
BILL = rgb(30, 28, 28)
LEGS = rgb(96, 88, 84)
EYE = rgb(12, 12, 14)
ACCENTS = [EYE]


def tone(col, c, seed, amount=0.10, dark=None):
    """A facet's tone: col mixed a little toward `dark` (or a darker col) by hash."""
    d = dark if dark is not None else np.asarray(col) * 0.82
    return mix(col, d, amount * (hash3(c * seed) * 0.5 + 0.5))


def blob(centre, radii, mirror=True):
    """A field below 0 inside an ellipsoid (one each side of the midline with
    `mirror`): a patch painted by position, its edge cut into the faces."""
    c, r = np.array(centre, float), np.array(radii, float)

    def f(p):
        q = np.array(p, float)
        if mirror:
            q[0] = abs(q[0])
        return float(np.sqrt((((q - c) / r) ** 2).sum()) - 1.0)  # near-linear, so split_at's cut lands on it
    return f


def slab(point, normal, half):
    """A field below 0 within `half` of a plane: a band, both edges in one cut."""
    o, n = np.array(point, float), unit(np.array(normal, float))
    return lambda p: abs(float((np.asarray(p, float) - o) @ n)) - half


def painted(m, rings, colour, marks, cut=True, **kw):
    """skin() with markings: each mark is (field, colour(c)); the faces are
    cut along every field's 0 line first (kit.split_at), so a patch has a
    clean edge however large the faces, and a face inside the first field
    below 0 takes that mark's colour."""
    tmp = Model()
    skin(tmp, rings, lambda *_: np.zeros(3), **kw)
    V, T = tmp.V[0], tmp.T[0]
    for f, _ in marks if cut else ():
        V, T = split_at(V, T, f, 0.0, lambda p: True)
    C = []
    for t in T:
        c = V[t].mean(0)
        C.append(next((col(c) for f, col in marks if f(c) < 0), None))
        if C[-1] is None:
            C[-1] = colour(c, 0, 0)
    m.add(V, T, C)


def patch(c):
    return tone(PATCH, c, 13.0, 0.25)


# The plover's marks, from the side and front panels. A form swaps these lists.
EAR_PATCH = blob((0.020, 0.1080, -0.0425), (0.011, 0.0078, 0.0120))
CROWN_BAR = blob((0.0, 0.1205, -0.0655), (0.021, 0.0042, 0.0055), mirror=False)
BREAST_PATCH = blob((0.028, 0.087, -0.047), (0.013, 0.0100, 0.0090))
HEAD_MARKS = [(EAR_PATCH, patch), (CROWN_BAR, patch)]
BODY_MARKS = [(BREAST_PATCH, patch)]
HARLEQUIN = None   # a form's back pattern on the body and folded wing: fn(c) -> colour or None


# ---------------------------------------------------------------- body
# Sections square to the length: z, top, bottom, half-width. From the side
# view's columns (the folded wing's lift taken off the back) and the top
# view's half-widths. This is the round standing body (the folded twin); in
# flight the body is SLEEK of it.
BODY = [
    (-0.064, 0.116, 0.071, 0.019),  # the throat, inside the head
    (-0.047, 0.118, 0.047, 0.028),  # through the breast patches, so each has a vertex inside
    (-0.036, 0.117, 0.041, 0.032),
    (-0.018, 0.108, 0.036, 0.035),
    (0.002, 0.101, 0.034, 0.035),
    (0.022, 0.092, 0.039, 0.030),
    (0.042, 0.079, 0.048, 0.021),
    (0.060, 0.070, 0.054, 0.012),
]
BODY_START = (0.0, 0.100, -0.072)
BODY_END = (0.0, 0.063, 0.070)
FAR_BODY = (0, 2, 4, 6, 7)
SLEEK = (0.84, 0.86)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.70 * w, top - 0.10 * d), (w, top - 0.42 * d), (0.965 * w, top - 0.59 * d),
           (0.86 * w, top - 0.74 * d), (0.45 * w, top - 0.97 * d), (0, bot)]  # the fourth rounds the breast (near only)
    return pts if level == 0 else [pts[i] for i in (0, 2, 5, 6)]


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.040, -0.020, 0.036, 0.058, 0.085], [0.084, 0.061, 0.062, 0.066, 0.068]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if HARLEQUIN:
        h = HARLEQUIN(c)
        if h is not None:
            return h
    if y < wing_low(z) - 0.004 or (z < -0.040 and y < 0.100):  # the white underparts and breast
        return tone(WHITE, c, 17.0, 0.12, WHITE_SHADE)
    if -0.040 < z < -0.022 and y > 0.092:  # the pale hind collar
        return tone(WHITE, c, 17.0, 0.25, WHITE_SHADE)
    return tone(SAND, c, 19.0, 0.6, SAND_DARK)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    painted(m, rings, body_colour, BODY_MARKS, cut=level == 0, start=BODY_START, end=BODY_END,
            jitter=0.0006 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.108, -0.030])
HEAD_NOSE = np.array([0.0, 0.103, -0.076])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.62 * w, 0.93 * a), (brow * w, 0.55 * a), (w, 0.02 * a), (0.82 * w, -0.45 * b),
           (0.48 * w, -0.86 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A round head, a steep forehead
    (0.00, (0.016, 0.012, 0.014, 0.90)),
    (0.24, (0.020, 0.019, 0.018, 0.94)),
    (0.38, (0.0210, 0.0206, 0.0190, 0.96)),  # near only: the crown and cheek rounded between
    (0.52, (0.021, 0.021, 0.019, 0.98)),
    (0.76, (0.018, 0.017, 0.016, 1.00)),
    (0.92, (0.013, 0.012, 0.012, 1.00)),
]
FAR_HEAD = (0, 3, 4, 5)
EYE_S = 0.59
EYE_UP = 0.0065
EYE_R = 0.0048


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    ry = c[1] - head_at(s)[1]
    x = abs(c[0])
    if ry < EYE_UP - 0.004 or (s > 0.66 and ry < 0.016) or (s > 0.40 and ry < EYE_UP + 0.007 and x > 0.008):
        return tone(WHITE, c, 29.0, 0.12, WHITE_SHADE)  # the face, forehead and the white over the eye
    return tone(CROWN, c, 29.0, 0.5, SAND_DARK)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    painted(m, rings, head_colour, HEAD_MARKS, cut=level == 0, start=head_at(-0.15), end=head_at(1.0) + fr[-1][0] * 0.001,
            jitter=0.0003 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a low black dome, turned a little forward (prey: a small share)
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.9 + t * 0.30 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid + 0.3) * EYE_R, math.sin(2 * math.pi * q / n_lid + 0.3) * EYE_R)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0004, sink=0.0004)
        skin(m, [outer], lambda *_: EYE, start="flat", end=lid.mean(0) + o * 0.0008)
    return t, u, v


# The bill: a short black stub, a little drooped at the tip.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.073, 0.1025, 0.0045, 0.0038),
    (-0.082, 0.0995, 0.0029, 0.0026),
    (-0.089, 0.0970, 0.0017, 0.0016),
]
BILL_TIP = np.array([0.0, 0.0948, -0.0935])


def bill_half(w, d, level=0):
    return [(0, d), (w, 0.0), (0, -d)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: tone(BILL, c, 31.0, 0.3, rgb(58, 52, 50)), start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Short, from under the primaries, the outer feathers white.
TAIL = [  # z, y, half-width, half-thickness
    (0.046, 0.066, 0.012, 0.006),
    (0.068, 0.063, 0.013, 0.004),
    (0.084, 0.0605, 0.011, 0.0025),
]


def tail_half(w, h, level=0):
    return [(0, h), (w, 0.0), (0, -h)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a rounded end."""
    return 0.008 - 0.004 * min(1.0, abs(p[0]) / max(w, 1e-6))


def tail_colour(c, *_):
    if abs(c[0]) > 0.009:  # the white outer feathers
        return tone(WHITE, c, 29.0, 0.2, WHITE_SHADE)
    if c[1] < 0.060:  # the undertail coverts
        return tone(WHITE, c, 29.0, 0.2, WHITE_SHADE)
    return tone(TAIL_COL, c, 29.0, 0.4, PRIMARY)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.008, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, a short bare tibia to the heel, then the
# tarsus forward and down to the foot: three toes forward, no hind toe.
HIP = np.array([0.0125, 0.048, -0.002])
LEG = [  # y, x, z, radius
    (0.048, 0.0125, -0.002, 0.0060),
    (0.030, 0.0130, 0.003, 0.0023),
    (0.004, 0.0134, -0.011, 0.0018),
]
LEG_LEN = 1.0  # a form's longer or shorter legs: everything below LEG_AT stretches by this, the rest rides up
LEG_AT = 0.040


def legs_stretched(V):
    if LEG_LEN == 1.0:
        return V
    V = np.array(V, float)
    y = V[..., 1]
    V[..., 1] = np.where(y < LEG_AT, y * LEG_LEN, y + LEG_AT * (LEG_LEN - 1.0))
    return V
TOES = [(-0.55, 0.013), (0.0, 0.017), (0.55, 0.013)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r, math.pi / 4)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return tone(WHITE, c, 41.0, 0.2, WHITE_SHADE) if c[1] > 0.040 else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.006, end=foot - UP * 0.003)
    for ang, ln in TOES if level == 0 else TOES[1:2]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.0018, foot[2]])
        tipp = base + d * ln - UP * 0.0015
        fr2 = path_frames([base, tipp], lateral=UP)
        r = 0.0016
        ring = place(base + d * 0.001, fr2[0][1], fr2[0][2], poly(3, r, r, math.pi / 2))
        skin(m, [ring], lambda c, i, j: LEGS, start=base - d * 0.002, end=tipp)


# ---------------------------------------------------------------- wings
# No flying view on the sheet: a plover's long, pointed wing at the real
# bird's proportions. For each station its distance out from the shoulder,
# the leading and trailing edges (z from the shoulder's) and the thickness.
SHOULDER = np.array([0.016, 0.100, -0.030])  # the right wing's joint, inside the body
WING_PLAN = [  # out, lead, trail, thickness
    (0.000, -0.006, 0.040, 0.0070),
    (0.028, -0.010, 0.042, 0.0060),
    (0.056, -0.012, 0.038, 0.0050),  # the wrist
    (0.094, -0.008, 0.029, 0.0038),
    (0.132, 0.002, 0.026, 0.0028),
    (0.160, 0.012, 0.027, 0.0020),
]
WING_TIP_PLAN = (0.176, 0.026)
# The wing read thin and short in flight (2026-12-17): longer, and the
# chord grown back from the leading edge.
SPAN_K = 1.15
CHORD_K = 1.5
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * CHORD_K, t) for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X = WING[WRIST][0]
WRIST_LEAD = WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.080 * SPAN_K  # the coverts end, the dark primaries begin
BAR_X = SHOULDER[0] + 0.150 * SPAN_K  # the white bar runs out to here
FAR_WING = (0, 2, 4, 5)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z - SHOULDER[2]]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.30 * c, 0.60 * t), (lead + 0.52 * c, 0.50 * t), (trail, 0.03 * t),
           (lead + 0.72 * c, -0.16 * t), (lead + 0.40 * c, -0.30 * t)]  # the fifth curves the underside (near only)
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 5)]


def upper_colour(c, j, level):
    """Upper wing faces: j 0 the coverts, 1 the bar (near level), then the flight feathers."""
    x = abs(c[0])
    band = j if level == 0 else (0 if j == 0 else 2)
    if band == 0:
        return tone(WING_COV, c, 13.0, 0.4, WING_MID) if x < HAND_X else tone(PRIMARY, c, 13.0, 0.3)
    if band == 1 and x < BAR_X:
        return BAR
    if x < HAND_X:
        return tone(WING_MID, c, 13.0, 0.5, PRIMARY)
    return tone(PRIMARY, c, 13.0, 0.3)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)])
             for x, lead, trail, t in rows]
    top_n = 3 if level == 0 else 2  # faces j < top_n are the upper surface

    def col(c, i, j):
        if j >= top_n:
            return tone(UNDERWING, c, 13.0, 0.2, WHITE_SHADE)
        return upper_colour(c, j, level)

    tx, tz = WING_TIP_PLAN
    tip = wing_point(side, SHOULDER[0] + tx * SPAN_K, 0.0, SHOULDER[2] + tz)
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the standing plover shows of its wings: a big shell over the flank and
# back, sandy coverts with pale edges, the darker tertials, and the dark
# primaries crossed over the tail. Swapped in for the spread wing as the bird
# folds (heron.py).
FOLD_Z = [-0.040, -0.022, -0.002, 0.018, 0.038, 0.056]
FOLD_TIP = np.array([0.008, 0.067, 0.084])
LIFT = 0.0015
THICK = 0.002
PRIMARY_Z = 0.030  # the primaries show behind here, along the wing's lower edge


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_MID
    z, y = c[2], c[1]
    if HARLEQUIN:
        h = HARLEQUIN(c)
        if h is not None:
            return h
    if z > PRIMARY_Z and (j >= n - 2 or z > 0.050):  # the dark primaries over the tail
        return tone(PRIMARY, c, 11.0, 0.3)
    if j == n - 1 and z > -0.010:  # the pale edges of the tertials and coverts
        return tone(WING_EDGE, c, 11.0, 0.3, WING_COV)
    return tone(WING_COV, c, 11.0, 0.6, WING_MID)


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 5)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.110 - (z + 0.040) * 1.6  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(8.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(8.0)  # the two shells all but meet over the spine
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.004])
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
    V = legs_stretched(V)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library plover's rig. Bone, parent, joint, blend (game metres).
HEAD_JOINT = (0.0, 0.100, -0.036)
BONES = [
    ("body", None, (0.0, 0.075, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.012),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.007),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.010),
    ("wing_r", "body", tuple(SHOULDER), 0.007),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.010),
    ("tail", "body", (0.0, 0.066, 0.050), 0.007),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.007),
    ("leg_r", "body", tuple(HIP), 0.007),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the
# starling's: with folded twins it only steers the spread wing while it shrinks.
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
    JOINTS.clear()
    JOINTS.update({b: legs_stretched(np.array(j)) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        # as the game draws it standing: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
        V = legs_stretched(pose_wings(V, "none"))
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level, grounded=True)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = legs_stretched(pose_wings(V, wings))
    else:
        V = legs_stretched(V)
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
        Vf, Tf, _ = build(lv, wings="folded")
        print(f"  folded twins: {len(FT)} tris; perched bird {len(Tf)} tris")
        Vf, _, _ = build(lv, wings="flight")
        print(f"  flight: bill tip z {Vf[:, 2].min():.3f}")
